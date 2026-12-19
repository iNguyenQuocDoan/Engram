//! Global list of workspaces (name and project folder), kept as a small
//! tab-separated file in the user's config folder.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::{MEMORY_DIR, Workspace};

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

/// `ENGRAM_HOME`, otherwise the platform config folder plus `engram`.
pub fn default_home() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("ENGRAM_HOME") {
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
    base.map(|b| b.join("engram"))
}

/// Workspace name that opens the shared template instead of a project.
pub const TEMPLATE: &str = "@template";

/// Notes put in the template the first time it is used.
const STARTER_NOTES: &[(&str, &str)] = &[
    (
        "quy-uoc.md",
        "---\ncategory: quy ước\n---\n# Quy ước của dự án\n\n<!-- Cách đặt tên, cấu trúc thư mục, thư viện được dùng và không được dùng. -->\n",
    ),
    (
        "kien-truc.md",
        "---\ncategory: kiến trúc\n---\n# Kiến trúc\n\n<!-- Các phần chính của hệ thống, chúng gọi nhau thế nào, dữ liệu nằm ở đâu. -->\n",
    ),
    (
        "quyet-dinh.md",
        "---\ncategory: quyết định\n---\n# Các quyết định\n\n<!-- Mỗi quyết định một mục: đã chọn gì, vì sao, đã cân nhắc phương án nào khác. -->\n",
    ),
    (
        "loi-da-gap.md",
        "---\ncategory: lỗi đã gặp\n---\n# Lỗi đã gặp\n\n<!-- Lỗi khó, nguyên nhân thật và cách sửa, để lần sau không phải dò lại. -->\n",
    ),
];

/// The shared template: its notes are copied into every new project.
/// Created with starter notes the first time it is opened.
pub fn template(home: &Path) -> Result<Workspace> {
    let root = home.join("template");
    let mem = root.join(MEMORY_DIR);
    if !mem.exists() {
        fs::create_dir_all(&mem).with_context(|| format!("cannot create {}", mem.display()))?;
        for (name, text) in STARTER_NOTES {
            fs::write(mem.join(name), text)?;
        }
    }
    Workspace::open(&root)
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
    let copied = if fresh { ws.copy_notes_from(&template(home)?)? } else { 0 };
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
        assert_eq!(copied, STARTER_NOTES.len() + 1);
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
}
