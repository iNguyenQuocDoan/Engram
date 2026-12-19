//! Global list of workspaces (name and project folder), kept as a small
//! tab-separated file in the user's config folder.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::Workspace;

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

/// Sets up `.memory/` in `root` and registers it under `name`, or under the
/// name it already has, or under the folder name. Returns the name used.
pub fn init_project(home: &Path, root: &Path, name: Option<String>) -> Result<(String, Workspace)> {
    let root = std::path::absolute(root)?;
    let mut reg = Registry::load(home)?;
    let name = name
        .or_else(|| reg.entries().iter().find(|e| e.path == root).map(|e| e.name.clone()))
        .or_else(|| root.file_name().map(|n| n.to_string_lossy().into_owned()))
        .context("cannot pick a workspace name; pass one")?;
    reg.add(&name, &root)?;
    let ws = Workspace::init(&root)?;
    reg.save()?;
    Ok((name.trim().to_string(), ws))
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
        if name.is_empty() || name.contains(newline_or_tab) {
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
        let (name, ws) = init_project(home.path(), &root, None).unwrap();
        assert_eq!(name, "my-app");
        assert!(ws.memory_dir().is_dir());
        init_project(home.path(), &root, Some("renamed".into())).unwrap_err();
        let (again, _) = init_project(home.path(), &root, None).unwrap();
        assert_eq!(again, "my-app");
    }
}
