//! Global list of workspaces (name and project folder), kept as a small
//! tab-separated file in the user's config folder.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::{INDEX_FILE, MEMORY_DIR, Workspace};

const FILE: &str = "workspaces.tsv";

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
}

pub struct Registry {
    file: PathBuf,
    entries: Vec<Entry>,
}

/// `TRAILNOTE_HOME`, otherwise the platform config folder plus `trailnote`.
/// The project was called Engram before, so its variable and folder still work.
pub fn default_home() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("TRAILNOTE_HOME").or_else(|| std::env::var_os("ENGRAM_HOME")) {
        return Some(home.into());
    }
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| home().map(|h| h.join(".config")))
    };
    base.map(|b| home_in(&b))
}

fn home_in(base: &Path) -> PathBuf {
    let home = base.join("trailnote");
    let old = base.join("engram");
    if !home.exists() && old.is_dir() { old } else { home }
}

/// Workspace name that opens the shared template instead of a project.
pub const TEMPLATE: &str = "@template";

/// The user's own working rules, for every project. The template holds the only
/// copy, so a change there never leaves an old version behind in a project.
pub const RULES_FILE: &str = "RULES.md";

/// Notes put in the template the first time it is used.
const STARTER_NOTES: &[(&str, &str)] = &[
    ("ARCHITECTURE.md", include_str!("../templates/ARCHITECTURE.md")),
    ("CONVENTIONS.md", include_str!("../templates/CONVENTIONS.md")),
    ("DECISIONS.md", include_str!("../templates/DECISIONS.md")),
    ("KNOWN_ISSUES.md", include_str!("../templates/KNOWN_ISSUES.md")),
    ("REQUIREMENTS.md", include_str!("../templates/REQUIREMENTS.md")),
    (RULES_FILE, include_str!("../templates/RULES.md")),
    ("STATUS.md", include_str!("../templates/STATUS.md")),
    ("TESTING.md", include_str!("../templates/TESTING.md")),
];

/// The shared template: its notes, except [`RULES_FILE`], are copied into every new project.
/// Created with starter notes the first time it is opened.
pub fn template(home: &Path) -> Result<Workspace> {
    let root = template_root(home)?;
    let mem = root.join(MEMORY_DIR);
    if !mem.exists() {
        fs::create_dir_all(&mem).with_context(|| format!("cannot create {}", mem.display()))?;
        for (name, text) in STARTER_NOTES {
            fs::write(mem.join(name), text)?;
        }
    }
    Workspace::open(&root)
}

fn template_root(home: &Path) -> Result<PathBuf> {
    Ok(std::path::absolute(home)?.join("template"))
}

pub fn is_template(home: &Path, ws: &Workspace) -> Result<bool> {
    Ok(ws.root() == template_root(home)?)
}

/// Rewrites the files trailnote generates for `ws`: those that changed, as for
/// [`Workspace::sync`]. The template is not a project that agents work in, so it gets an
/// index but no AGENTS.md.
pub fn sync(home: &Path, ws: &Workspace) -> Result<Vec<String>> {
    if !is_template(home, ws)? {
        return ws.sync();
    }
    Ok(if ws.write_index()? { vec![format!("{MEMORY_DIR}/{INDEX_FILE}")] } else { Vec::new() })
}

/// Opens a registered project by name, or the template for [`TEMPLATE`].
pub fn open_workspace(home: &Path, name: &str) -> Result<Workspace> {
    if name == TEMPLATE {
        return template(home);
    }
    let reg = Registry::load(home)?;
    let path = reg.find(name).with_context(|| format!("no workspace named {name:?}"))?;
    Workspace::open(path)
}

/// Sets up `.memory/` in `root` and registers it under `name`, or under the
/// name it already has, or under the folder name. A project without
/// `.memory/` yet also gets the template's notes.
/// Returns the name used and how many template notes were copied.
pub fn init_project(home: &Path, root: &Path, name: Option<String>) -> Result<(String, Workspace, usize)> {
    let root = std::path::absolute(root)?;
    let mut reg = Registry::load(home)?;
    let name = name
        .or_else(|| reg.entries().iter().find(|e| e.path == root).map(|e| e.name.clone()))
        .or_else(|| root.file_name().map(|n| n.to_string_lossy().into_owned()))
        .context("cannot pick a workspace name; pass one")?;
    reg.add(&name, &root)?;
    let fresh = !root.join(MEMORY_DIR).exists();
    let ws = Workspace::init(&root)?;
    let copied = if fresh { ws.copy_notes_from(&template(home)?, RULES_FILE)? } else { 0 };
    reg.save()?;
    Ok((name.trim().to_string(), ws, copied))
}

impl Registry {
    pub fn load(home: &Path) -> Result<Self> {
        let file = home.join(FILE);
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", file.display())),
        };
        let entries = text
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(name, path)| Entry { name: name.into(), path: path.into() })
            .collect();
        Ok(Self { file, entries })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn find(&self, name: &str) -> Option<&Path> {
        self.entries.iter().find(|e| e.name == name).map(|e| e.path.as_path())
    }

    /// Adds a workspace. Adding the same name and path again is a no-op.
    pub fn add(&mut self, name: &str, path: &Path) -> Result<()> {
        let name = name.trim();
        let newline_or_tab = ['\t', '\n', '\r'];
        if name.is_empty() || name.starts_with('@') || name.contains(newline_or_tab) {
            bail!("invalid workspace name {name:?}");
        }
        if path.to_string_lossy().contains(newline_or_tab) {
            bail!("cannot register a path that contains a tab or newline");
        }
        if let Some(e) = self.entries.iter().find(|e| e.name == name) {
            if e.path == path {
                return Ok(());
            }
            bail!("workspace {name:?} already points to {}", e.path.display());
        }
        if let Some(e) = self.entries.iter().find(|e| e.path == path) {
            bail!("{} is already registered as {:?}", path.display(), e.name);
        }
        self.entries.push(Entry { name: name.into(), path: path.into() });
        Ok(())
    }

    /// Forgets a workspace. Its files stay where they are.
    pub fn remove(&mut self, name: &str) -> Result<Entry> {
        let Some(i) = self.entries.iter().position(|e| e.name == name) else {
            bail!("no workspace named {name:?}");
        };
        Ok(self.entries.remove(i))
    }

    pub fn save(&self) -> Result<()> {
        if let Some(dir) = self.file.parent() {
            fs::create_dir_all(dir)?;
        }
        let text: String = self
            .entries
            .iter()
            .map(|e| format!("{}\t{}\n", e.name, e.path.display()))
            .collect();
        fs::write(&self.file, text).with_context(|| format!("cannot write {}", self.file.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_engram_folder_is_used_until_a_trailnote_folder_exists() {
        let base = tempfile::tempdir().unwrap();
        assert_eq!(home_in(base.path()), base.path().join("trailnote"));
        fs::create_dir(base.path().join("engram")).unwrap();
        assert_eq!(home_in(base.path()), base.path().join("engram"));
        fs::create_dir(base.path().join("trailnote")).unwrap();
        assert_eq!(home_in(base.path()), base.path().join("trailnote"));
    }

    #[test]
    fn starter_notes_are_well_formed() {
        for (name, text) in STARTER_NOTES {
            let (meta, body) = crate::frontmatter::parse(text);
            assert!(meta.category.is_some(), "{name} has no category");
            assert!(body.trim_start().starts_with("# "), "{name} does not start with a heading");
            // Every comment closes, so a sample entry never leaks out as a real one.
            assert_eq!(text.matches("<!--").count(), text.matches("-->").count(), "{name}");
        }
    }

    #[test]
    fn add_save_load_remove() {
        let home = tempfile::tempdir().unwrap();
        let mut reg = Registry::load(home.path()).unwrap();
        assert!(reg.entries().is_empty());

        let proj = home.path().join("my project");
        reg.add("proj", &proj).unwrap();
        reg.add("proj", &proj).unwrap();
        assert!(reg.add("proj", &home.path().join("other")).is_err());
        assert!(reg.add("alias", &proj).is_err());
        assert!(reg.add("bad\tname", &proj).is_err());
        assert!(reg.add(TEMPLATE, &home.path().join("t")).is_err());
        reg.save().unwrap();

        let mut reg = Registry::load(home.path()).unwrap();
        assert_eq!(reg.find("proj"), Some(proj.as_path()));
        assert_eq!(reg.remove("proj").unwrap().path, proj);
        assert!(reg.remove("proj").is_err());
    }

    #[test]
    fn init_project_keeps_the_registered_name() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("my-app");
        let (name, ws, _) = init_project(home.path(), &root, None).unwrap();
        assert_eq!(name, "my-app");
        assert!(ws.memory_dir().is_dir());
        init_project(home.path(), &root, Some("renamed".into())).unwrap_err();
        let (again, _, _) = init_project(home.path(), &root, None).unwrap();
        assert_eq!(again, "my-app");
    }

    #[test]
    fn template_goes_into_new_projects_only() {
        let home = tempfile::tempdir().unwrap();
        let template = open_workspace(home.path(), TEMPLATE).unwrap();
        assert_eq!(template.docs().unwrap().len(), STARTER_NOTES.len());
        template.create("chung/quy-tac", "# Quy tắc chung\n").unwrap();

        let (_, ws, copied) = init_project(home.path(), &home.path().join("new"), None).unwrap();
        // Every starter note except RULES.md, plus the one added above.
        assert_eq!(copied, STARTER_NOTES.len());
        assert_eq!(ws.read("chung/quy-tac").unwrap(), "# Quy tắc chung\n");
        assert!(!ws.docs().unwrap().iter().any(|d| d.id == crate::INDEX_FILE));

        // A project that already has .memory/ keeps exactly what it had.
        let old = home.path().join("old");
        fs::create_dir_all(old.join(MEMORY_DIR)).unwrap();
        fs::write(old.join(MEMORY_DIR).join("quy-uoc.md"), "mine").unwrap();
        let (_, ws, copied) = init_project(home.path(), &old, None).unwrap();
        assert_eq!(copied, 0);
        assert_eq!(ws.read("quy-uoc").unwrap(), "mine");
        assert_eq!(ws.docs().unwrap().len(), 1);
    }

    #[test]
    fn a_new_project_gets_the_core_notes_but_not_the_users_rules() {
        let home = tempfile::tempdir().unwrap();
        let (_, ws, _) = init_project(home.path(), &home.path().join("new"), None).unwrap();
        let ids: Vec<_> = ws.docs().unwrap().into_iter().map(|d| d.id).collect();
        assert_eq!(
            ids,
            [
                "ARCHITECTURE.md",
                "CONVENTIONS.md",
                "DECISIONS.md",
                "KNOWN_ISSUES.md",
                "REQUIREMENTS.md",
                "STATUS.md",
                "TESTING.md"
            ]
        );
        assert!(template(home.path()).unwrap().read("RULES").is_ok());
    }

    #[test]
    fn an_existing_template_is_left_alone() {
        let home = tempfile::tempdir().unwrap();
        let mem = home.path().join("template").join(MEMORY_DIR);
        fs::create_dir_all(&mem).unwrap();
        fs::write(mem.join("quy-uoc.md"), "mine\r\n").unwrap();

        init_project(home.path(), &home.path().join("new"), None).unwrap();

        assert_eq!(fs::read_dir(&mem).unwrap().count(), 1);
        assert_eq!(fs::read_to_string(mem.join("quy-uoc.md")).unwrap(), "mine\r\n");
    }

    #[test]
    fn a_projects_own_rules_file_is_kept() {
        let home = tempfile::tempdir().unwrap();
        let old = home.path().join("old");
        fs::create_dir_all(old.join(MEMORY_DIR)).unwrap();
        fs::write(old.join(MEMORY_DIR).join(RULES_FILE), "team rules").unwrap();
        let (_, ws, _) = init_project(home.path(), &old, None).unwrap();
        assert_eq!(ws.read(RULES_FILE).unwrap(), "team rules");
    }

    #[test]
    fn sync_writes_agents_md_for_projects_only() {
        let home = tempfile::tempdir().unwrap();
        let ws = template(home.path()).unwrap();
        sync(home.path(), &ws).unwrap();
        assert!(ws.memory_dir().join(crate::INDEX_FILE).is_file());
        assert!(!ws.root().join(crate::AGENTS_FILE).exists());

        let (_, ws, _) = init_project(home.path(), &home.path().join("app"), None).unwrap();
        fs::remove_file(ws.root().join(crate::AGENTS_FILE)).unwrap();
        sync(home.path(), &ws).unwrap();
        assert!(ws.root().join(crate::AGENTS_FILE).is_file());
    }
}
