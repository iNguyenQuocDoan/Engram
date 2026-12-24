//! Connects Claude Code to trailnote by adding `@path` imports to its CLAUDE.md files.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::registry::{self, RULES_FILE};
use crate::{AGENTS_FILE, INDEX_FILE, MEMORY_DIR, Workspace};

const CLAUDE_FILE: &str = "CLAUDE.md";

/// Which CLAUDE.md was looked at, and whether a line had to be added to it.
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Connected {
    pub file: PathBuf,
    pub added: bool,
}

/// Makes Claude Code read the project's AGENTS.md and the index of its notes. Older versions
/// never read AGENTS.md by themselves, and newer ones skip it when the project has a CLAUDE.md.
/// The index goes in too: told only to read it first, small models often answer without looking.
pub fn connect_project(home: &Path, ws: &Workspace) -> Result<Connected> {
    if registry::is_template(home, ws)? {
        bail!("the template is not a project; connect a project instead");
    }
    ws.sync()?;
    let file = ws.root().join(CLAUDE_FILE);
    let agents = ws.root().join(AGENTS_FILE);
    // Some projects make one file a link to the other; an import would then include itself.
    if file.exists() && fs::canonicalize(&file)? == fs::canonicalize(&agents)? {
        return Ok(Connected { file, added: false });
    }
    add_imports(file, &[&format!("@{AGENTS_FILE}"), &format!("@{MEMORY_DIR}/{INDEX_FILE}")])
}

/// Claude Code's own folder: `CLAUDE_CONFIG_DIR`, otherwise `~/.claude`.
pub fn config_dir(user_home: &Path) -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR").filter(|dir| !dir.is_empty()).map_or_else(|| user_home.join(".claude"), PathBuf::from)
}

/// Makes every Claude Code session read the user's rules from the template,
/// by adding an import to the CLAUDE.md in `config_dir`.
pub fn connect_rules(home: &Path, user_home: &Path, config_dir: &Path) -> Result<Connected> {
    let rules = registry::template(home)?.memory_dir().join(RULES_FILE);
    if !rules.is_file() {
        bail!("the template has no {RULES_FILE}; write your rules in {} first", rules.display());
    }
    let path = match rules.strip_prefix(user_home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => rules.display().to_string(),
    };
    // Claude Code wants forward slashes on Windows, and `\` before each space.
    let path = if cfg!(windows) { path.replace('\\', "/") } else { path };
    fs::create_dir_all(config_dir).with_context(|| format!("cannot create {}", config_dir.display()))?;
    add_imports(config_dir.join(CLAUDE_FILE), &[&format!("@{}", path.replace(' ', "\\ "))])
}

/// Appends the imports the file does not have yet, as one block.
fn add_imports(file: PathBuf, imports: &[&str]) -> Result<Connected> {
    let mut text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", file.display())),
    };
    let missing: Vec<&str> = imports.iter().copied().filter(|import| !has_import(&text, import)).collect();
    if missing.is_empty() {
        return Ok(Connected { file, added: false });
    }
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    if !text.is_empty() {
        if !text.ends_with('\n') {
            text.push_str(eol);
        }
        text.push_str(eol);
    }
    for import in missing {
        text.push_str(import);
        text.push_str(eol);
    }
    fs::write(&file, text).with_context(|| format!("cannot write {}", file.display()))?;
    Ok(Connected { file, added: true })
}

/// Whether Claude Code would follow `import`: a separate word, outside code and comments.
/// Lines with a backtick are never counted: a second import does no harm, a missing one does.
fn has_import(text: &str, import: &str) -> bool {
    let (mut in_code, mut in_comment) = (false, false);
    text.lines().any(|line| {
        if ["```", "~~~"].iter().any(|fence| line.trim_start().starts_with(fence)) {
            in_code = !in_code;
        }
        let comment = in_comment || line.contains("<!--");
        in_comment = comment && !line.contains("-->");
        !in_code
            && !comment
            && !line.contains('`')
            && line.match_indices(import).any(|(at, _)| {
                let ends_word = |c: Option<char>| c.is_none_or(char::is_whitespace);
                ends_word(line[..at].chars().next_back()) && ends_word(line[at + import.len()..].chars().next())
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{init_project, template};

    fn project() -> (tempfile::TempDir, Workspace) {
        let home = tempfile::tempdir().unwrap();
        let (_, ws, _) = init_project(home.path(), &home.path().join("app"), None).unwrap();
        (home, ws)
    }

    /// Connects twice with `before` as CLAUDE.md and returns the text after each run.
    fn connect_twice(before: &str) -> (String, String) {
        let (home, ws) = project();
        let file = ws.root().join("CLAUDE.md");
        fs::write(&file, before).unwrap();
        connect_project(home.path(), &ws).unwrap();
        let first = fs::read_to_string(&file).unwrap();
        connect_project(home.path(), &ws).unwrap();
        (first, fs::read_to_string(&file).unwrap())
    }

    #[test]
    fn creates_a_missing_claude_md() {
        let (home, ws) = project();
        let done = connect_project(home.path(), &ws).unwrap();
        assert_eq!(done, Connected { file: ws.root().join("CLAUDE.md"), added: true });
        assert_eq!(fs::read_to_string(done.file).unwrap(), "@AGENTS.md\n@.memory/INDEX.md\n");
        assert!(!connect_project(home.path(), &ws).unwrap().added);
    }

    #[test]
    fn adds_the_imports_and_keeps_the_users_text() {
        for (before, after) in [
            ("# Rules\nBe nice.\n", "# Rules\nBe nice.\n\n@AGENTS.md\n@.memory/INDEX.md\n"),
            ("no newline at end", "no newline at end\n\n@AGENTS.md\n@.memory/INDEX.md\n"),
            ("# Rules  \r\nBe nice.\r\n", "# Rules  \r\nBe nice.\r\n\r\n@AGENTS.md\r\n@.memory/INDEX.md\r\n"),
        ] {
            assert_eq!(connect_twice(before), (after.to_string(), after.to_string()));
        }
    }

    #[test]
    fn a_project_connected_before_gets_only_the_index() {
        let after = "# Rules\n\n@AGENTS.md\n\n@.memory/INDEX.md\n";
        assert_eq!(connect_twice("# Rules\n\n@AGENTS.md\n"), (after.to_string(), after.to_string()));
    }

    #[test]
    fn leaves_existing_imports_alone() {
        for text in [
            "@AGENTS.md\n@.memory/INDEX.md\n\nMore.\n",
            "See @AGENTS.md and @.memory/INDEX.md for the rules.\n",
            "- @.memory/INDEX.md\n- @AGENTS.md",
        ] {
            assert_eq!(connect_twice(text).0, text);
        }
    }

    #[test]
    fn text_that_claude_does_not_import_does_not_count() {
        for text in [
            "Use `@AGENTS.md` here.\n",
            "Run `cat @AGENTS.md now`.\n",
            "```\n@AGENTS.md\n```\n",
            "~~~\n@AGENTS.md\n~~~\n",
            "<!-- @AGENTS.md -->\n",
            "<!--\n@AGENTS.md\n-->\n",
            "@AGENTS.md.bak\n",
            "me@AGENTS.md\n",
        ] {
            assert_eq!(connect_twice(text).1, format!("{text}\n@AGENTS.md\n@.memory/INDEX.md\n"));
        }
    }

    #[test]
    fn restores_a_missing_agents_md_so_the_import_works() {
        let (home, ws) = project();
        fs::remove_file(ws.root().join("AGENTS.md")).unwrap();
        connect_project(home.path(), &ws).unwrap();
        assert!(ws.root().join("AGENTS.md").is_file());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_agents_md_is_already_connected() {
        let (home, ws) = project();
        std::os::unix::fs::symlink("AGENTS.md", ws.root().join("CLAUDE.md")).unwrap();
        let before = fs::read_to_string(ws.root().join("AGENTS.md")).unwrap();
        assert!(!connect_project(home.path(), &ws).unwrap().added);
        assert_eq!(fs::read_to_string(ws.root().join("AGENTS.md")).unwrap(), before);
    }

    #[test]
    fn the_template_is_not_a_project() {
        let home = tempfile::tempdir().unwrap();
        let ws = template(home.path()).unwrap();
        assert!(connect_project(home.path(), &ws).is_err());
        assert!(!ws.root().join("CLAUDE.md").exists());
    }

    #[test]
    fn rules_are_imported_by_a_path_claude_can_read() {
        let user = tempfile::tempdir().unwrap();
        let home = user.path().join("Application Support").join("trailnote");
        let config = user.path().join(".claude");

        let done = connect_rules(&home, user.path(), &config).unwrap();

        assert_eq!(done, Connected { file: config.join("CLAUDE.md"), added: true });
        let line = "@~/Application\\ Support/trailnote/template/.memory/RULES.md\n";
        assert_eq!(fs::read_to_string(&done.file).unwrap(), line);
        assert!(!connect_rules(&home, user.path(), &config).unwrap().added);
        assert_eq!(fs::read_to_string(&done.file).unwrap(), line);
    }

    #[test]
    fn rules_outside_the_user_folder_get_a_full_path() {
        let user = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let done = connect_rules(home.path(), user.path(), &user.path().join(".claude")).unwrap();
        let text = fs::read_to_string(done.file).unwrap();
        let full = template(home.path()).unwrap().memory_dir().join(RULES_FILE);
        let full = full.display().to_string().replace('\\', "/").replace(' ', "\\ ");
        assert_eq!(text, format!("@{full}\n"));
    }

    #[test]
    fn a_template_without_rules_is_reported_and_nothing_is_written() {
        let user = tempfile::tempdir().unwrap();
        let home = user.path().join("trailnote");
        fs::create_dir_all(home.join("template/.memory")).unwrap();
        let err = connect_rules(&home, user.path(), &user.path().join(".claude")).unwrap_err();
        assert!(err.to_string().contains(RULES_FILE));
        assert!(!user.path().join(".claude").exists());
    }
}
