// Release builds open without a console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use engram_core::registry::{self, Registry};
use engram_core::{Doc, ImportOptions, ImportOutcome, MEMORY_DIR, MetaChange, SearchResult, Workspace};
use anyhow::Context;
use serde::Serialize;

/// Commands return errors as text the window can show as-is.
type Reply<T> = Result<T, String>;

fn reply<T>(f: impl FnOnce() -> anyhow::Result<T>) -> Reply<T> {
    f().map_err(|e| format!("{e:#}"))
}

fn home() -> anyhow::Result<PathBuf> {
    registry::default_home().context("cannot find a config folder; set ENGRAM_HOME")
}

fn open(project: &str) -> anyhow::Result<Workspace> {
    let reg = Registry::load(&home()?)?;
    let path = reg.find(project).with_context(|| format!("no project named {project:?}"))?;
    Workspace::open(path)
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

#[tauri::command]
async fn add_project(path: PathBuf) -> Reply<String> {
    reply(|| Ok(registry::init_project(&home()?, &path, None)?.0))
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
    reply(|| open(&project)?.sync())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            projects,
            add_project,
            forget_project,
            notes,
            read_note,
            create_note,
            save_note,
            classify,
            search,
            import,
            duplicates,
            sync
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Engram");
}
