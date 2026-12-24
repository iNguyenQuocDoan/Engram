//! Core of trailnote: per-project Markdown memory kept in `<project>/.memory/`.
//!
//! The Markdown files are the only source of truth. Nothing here keeps a
//! database: every call reads the folder, so a GUI or an MCP server can sit
//! on top of [`Workspace`] without a sync step.

pub mod agents;
pub mod claude;
pub mod frontmatter;
pub mod registry;
pub mod secrets;
mod workspace;

pub use workspace::{
    AGENTS_FILE, Doc, INDEX_FILE, ImportOptions, ImportOutcome, MEMORY_DIR, MetaChange,
    SearchResult, Workspace,
};
