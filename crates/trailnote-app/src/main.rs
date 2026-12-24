// Release builds open without a console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc;
use std::time::Duration;

use anyhow::Context;
use trailnote_core::claude::{self, Connected};
use trailnote_core::registry::{self, Registry};
use trailnote_core::{
    Doc, INDEX_FILE, ImportOptions, ImportOutcome, MEMORY_DIR, MetaChange, SearchResult, Workspace,
};
use notify::{EventKind, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::Emitter;

/// Watches the open project's `.memory/`; replacing it stops the old one.
struct MemoryWatch(Mutex<Option<notify::RecommendedWatcher>>);

/// Commands return errors as text the window can show as-is.
type Reply<T> = Result<T, String>;

fn reply<T>(f: impl FnOnce() -> anyhow::Result<T>) -> Reply<T> {
    f().map_err(|e| format!("{e:#}"))
}

fn home() -> anyhow::Result<PathBuf> {
    registry::default_home().context("cannot find a config folder; set TRAILNOTE_HOME")
}

fn open(project: &str) -> anyhow::Result<Workspace> {
    registry::open_workspace(&home()?, project)
}

#[derive(Serialize)]
struct Project {
    name: String,
    path: PathBuf,
    exists: bool,
}

#[tauri::command]
async fn projects() -> Reply<Vec<Project>> {
    reply(|| {
        let reg = Registry::load(&home()?)?;
        Ok(reg
            .entries()
            .iter()
            .map(|e| Project {
                name: e.name.clone(),
                path: e.path.clone(),
                exists: e.path.join(MEMORY_DIR).is_dir(),
            })
            .collect())
    })
}

#[derive(Serialize)]
struct Added {
    name: String,
    /// Notes copied from the template.
    copied: usize,
}

#[tauri::command]
async fn add_project(path: PathBuf) -> Reply<Added> {
    reply(|| {
        let (name, _, copied) = registry::init_project(&home()?, &path, None)?;
        Ok(Added { name, copied })
    })
}

/// Folder holding the template, created with starter notes if missing.
#[tauri::command]
async fn template_path() -> Reply<PathBuf> {
    reply(|| Ok(registry::template(&home()?)?.root().to_path_buf()))
}

/// Starts watching a project's notes. On any change made outside the app
/// (an agent, another editor), INDEX.md is rebuilt and the window is told
/// with a `memory-changed` event.
#[tauri::command]
async fn watch(app: tauri::AppHandle, state: tauri::State<'_, MemoryWatch>, project: String) -> Reply<()> {
    reply(|| {
        let ws = open(&project)?;
        let (tx, rx) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(event) = res else { return };
            let changes = matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_));
            // Skip our own INDEX.md rewrites, or each one would trigger the next.
            if changes && event.paths.iter().any(|p| !p.ends_with(INDEX_FILE)) {
                let _ = tx.send(());
            }
        })?;
        watcher.watch(&ws.memory_dir(), RecursiveMode::Recursive)?;
        // Ends when the watcher is replaced: dropping it drops `tx`.
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                // Act once per burst of changes, not once per file event.
                while rx.recv_timeout(Duration::from_millis(300)).is_ok() {}
                let _ = ws.write_index();
                let _ = app.emit("memory-changed", ());
            }
        });
        *state.0.lock().map_err(|_| anyhow::anyhow!("watcher lock poisoned"))? = Some(watcher);
        Ok(())
    })
}

#[tauri::command]
async fn forget_project(name: String) -> Reply<()> {
    reply(|| {
        let mut reg = Registry::load(&home()?)?;
        reg.remove(&name)?;
        reg.save()
    })
}

#[tauri::command]
async fn notes(project: String) -> Reply<Vec<Doc>> {
    reply(|| open(&project)?.docs())
}

#[tauri::command]
async fn read_note(project: String, id: String) -> Reply<String> {
    reply(|| open(&project)?.read(&id))
}

#[tauri::command]
async fn create_note(project: String, id: String, content: String) -> Reply<Doc> {
    reply(|| open(&project)?.create(&id, &content))
}

#[tauri::command]
async fn save_note(project: String, id: String, expected: String, content: String) -> Reply<Doc> {
    reply(|| open(&project)?.save(&id, &expected, &content))
}

#[tauri::command]
async fn classify(project: String, id: String, change: MetaChange) -> Reply<Doc> {
    reply(|| open(&project)?.classify(&id, &change))
}

#[tauri::command]
async fn search(project: String, query: String) -> Reply<Vec<SearchResult>> {
    reply(|| open(&project)?.search(&query))
}

#[tauri::command]
async fn import(project: String, paths: Vec<PathBuf>, options: ImportOptions) -> Reply<Vec<ImportOutcome>> {
    reply(|| open(&project)?.import(&paths, &options))
}

#[tauri::command]
async fn duplicates(project: String) -> Reply<Vec<Vec<String>>> {
    reply(|| open(&project)?.duplicates())
}

#[tauri::command]
async fn sync(project: String) -> Reply<()> {
    reply(|| registry::sync(&home()?, &open(&project)?).map(drop))
}

#[tauri::command]
async fn connect_claude(project: String) -> Reply<Connected> {
    reply(|| claude::connect_project(&home()?, &open(&project)?))
}

#[tauri::command]
async fn connect_claude_rules() -> Reply<Connected> {
    reply(|| {
        let user_home = std::env::home_dir().context("cannot find your home folder")?;
        claude::connect_rules(&home()?, &user_home, &claude::config_dir(&user_home))
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(MemoryWatch(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            projects,
            add_project,
            template_path,
            watch,
            forget_project,
            notes,
            read_note,
            create_note,
            save_note,
            classify,
            search,
            import,
            duplicates,
            sync,
            connect_claude,
            connect_claude_rules
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Trailnote");
}
