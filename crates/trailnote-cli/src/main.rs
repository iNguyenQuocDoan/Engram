use std::path::{Path, PathBuf};
use std::process::Command;

use trailnote_core::claude;
use trailnote_core::registry::{self, Registry};
use trailnote_core::{Doc, ImportOptions, ImportOutcome, MEMORY_DIR, MetaChange, Workspace};
use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

mod mcp;

/// Markdown memory for AI agents, kept in each project's .memory/ folder.
#[derive(Parser)]
#[command(name = "trailnote", version)]
struct Cli {
    /// Workspace name from `trailnote workspace list`, or @template for the notes
    /// new projects start with (default: the project around the current folder)
    #[arg(short, long, global = true)]
    workspace: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Set up .memory/ and the AGENTS.md section in a project, and register it
    Init {
        /// Project folder (default: current folder)
        path: Option<PathBuf>,
        /// Workspace name (default: folder name)
        #[arg(long)]
        name: Option<String>,
    },
    /// List or forget registered workspaces
    Workspace {
        #[command(subcommand)]
        cmd: WorkspaceCmd,
    },
    /// Copy .md files or whole folders into .memory/ without overwriting anything
    Import {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        #[arg(long)]
        category: Option<String>,
        /// Tag to add (repeatable)
        #[arg(long = "tag")]
        tags: Vec<String>,
        /// Import a file whose name is taken as name-2.md instead of skipping it
        #[arg(long)]
        keep_both: bool,
    },
    /// List notes
    List {
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        tag: Option<String>,
    },
    /// Print a note
    Show { note: String },
    /// Open a note in $VISUAL or $EDITOR (notepad on Windows, vi elsewhere)
    Edit { note: String },
    /// Find notes containing every word
    Search {
        #[arg(required = true)]
        words: Vec<String>,
        #[arg(long)]
        category: Option<String>,
    },
    /// Set a note's category and tags
    Tag {
        note: String,
        #[arg(long)]
        category: Option<String>,
        #[arg(long, conflicts_with = "category")]
        clear_category: bool,
        /// Tag to add (repeatable)
        #[arg(long)]
        add: Vec<String>,
        /// Tag to remove (repeatable)
        #[arg(long)]
        remove: Vec<String>,
    },
    /// Show notes in .memory/ that have the same content
    Dupes,
    /// Rebuild .memory/INDEX.md and the AGENTS.md section
    Sync,
    /// Make an agent read trailnote's instructions without setting it up by hand
    Connect {
        #[command(subcommand)]
        cmd: ConnectCmd,
    },
    /// Serve the project's memory to AI agents over MCP (stdio)
    Mcp {
        /// Project folder (default: the folder the agent starts the server in)
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum ConnectCmd {
    /// Add `@AGENTS.md` and `@.memory/INDEX.md` to the project's CLAUDE.md
    Claude {
        /// Instead, add the template's RULES.md to your own CLAUDE.md, for every project
        #[arg(long)]
        global: bool,
    },
}

#[derive(Subcommand)]
enum WorkspaceCmd {
    List,
    /// Forget a workspace; its files are not touched
    Remove { name: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Init { path, name } => init(path, name),
        Cmd::Workspace { cmd } => workspace(cmd),
        Cmd::Mcp { root } => mcp::serve(root.map_or_else(std::env::current_dir, Ok)?),
        Cmd::Connect { cmd: ConnectCmd::Claude { global } } => connect_claude(global, cli.workspace.as_deref()),
        cmd => run(cmd, open(cli.workspace.as_deref())?),
    }
}

fn home() -> Result<PathBuf> {
    registry::default_home().context("cannot find a config folder; set TRAILNOTE_HOME")
}

fn registry() -> Result<Registry> {
    Registry::load(&home()?)
}

fn open(name: Option<&str>) -> Result<Workspace> {
    match name {
        Some(name) => registry::open_workspace(&home()?, name)
            .context("see `trailnote workspace list` for the registered names"),
        None => Workspace::discover(&std::env::current_dir()?),
    }
}

fn init(path: Option<PathBuf>, name: Option<String>) -> Result<()> {
    let root = match path {
        Some(p) => p,
        None => std::env::current_dir()?,
    };
    let (name, ws, copied) = registry::init_project(&home()?, &root, name)?;
    println!("workspace {name:?} ready at {}", ws.memory_dir().display());
    if copied > 0 {
        println!("added {copied} notes from the template (edit it with `trailnote -w @template ...`)");
    }
    Ok(())
}

fn connect_claude(global: bool, workspace: Option<&str>) -> Result<()> {
    let done = if global {
        let user_home = std::env::home_dir().context("cannot find your home folder")?;
        claude::connect_rules(&home()?, &user_home, &claude::config_dir(&user_home))?
    } else {
        claude::connect_project(&home()?, &open(workspace)?)?
    };
    let what = if done.added { "connected" } else { "already connected" };
    println!("{what}: {}", done.file.display());
    Ok(())
}

fn workspace(cmd: WorkspaceCmd) -> Result<()> {
    let mut reg = registry()?;
    match cmd {
        WorkspaceCmd::List => {
            if reg.entries().is_empty() {
                println!("no workspaces yet; run `trailnote init` in a project");
            }
            for e in reg.entries() {
                let missing = if e.path.join(MEMORY_DIR).is_dir() { "" } else { "  (missing)" };
                println!("{}\t{}{missing}", e.name, e.path.display());
            }
        }
        WorkspaceCmd::Remove { name } => {
            let e = reg.remove(&name)?;
            reg.save()?;
            println!("forgot {:?}; files in {} were not touched", e.name, e.path.display());
        }
    }
    Ok(())
}

fn run(cmd: Cmd, ws: Workspace) -> Result<()> {
    match cmd {
        Cmd::Import { paths, category, tags, keep_both } => {
            let outcomes = ws.import(&paths, &ImportOptions { category, tags, keep_both })?;
            let (mut imported, mut duplicate, mut conflict) = (0, 0, 0);
            for outcome in &outcomes {
                match outcome {
                    ImportOutcome::Imported { source, id } => {
                        imported += 1;
                        println!("imported   {id}  from {}", source.display());
                    }
                    ImportOutcome::Duplicate { source, existing } => {
                        duplicate += 1;
                        println!("duplicate  {}  same content as {existing}, skipped", source.display());
                    }
                    ImportOutcome::Conflict { source, existing } => {
                        conflict += 1;
                        println!(
                            "conflict   {}  {existing} already exists with other content, skipped",
                            source.display()
                        );
                    }
                }
            }
            println!("{imported} imported, {duplicate} duplicate, {conflict} conflict");
            if conflict > 0 {
                println!("run again with --keep-both to import conflicting files under a new name");
            }
        }
        Cmd::List { category, tag } => {
            let docs = ws.docs()?;
            let shown: Vec<_> = docs
                .iter()
                .filter(|d| category.is_none() || d.category == category)
                .filter(|d| tag.as_ref().is_none_or(|t| d.tags.contains(t)))
                .collect();
            if shown.is_empty() {
                println!("no notes");
            }
            shown.into_iter().for_each(print_doc);
        }
        Cmd::Show { note } => print!("{}", ws.read(&note)?),
        Cmd::Edit { note } => {
            let path = ws.path_of(&note)?;
            if !path.is_file() {
                bail!("no note {note:?}; see `trailnote list`");
            }
            open_editor(&path)?;
            ws.write_index()?;
        }
        Cmd::Search { words, category } => {
            let results = ws.search(&words.join(" "))?;
            let results: Vec<_> = results
                .into_iter()
                .filter(|r| category.is_none() || r.doc.category == category)
                .collect();
            if results.is_empty() {
                println!("nothing found");
            }
            for r in results {
                print_doc(&r.doc);
                for (line, text) in r.lines.iter().take(5) {
                    println!("    {line}: {text}");
                }
                if r.lines.len() > 5 {
                    println!("    ... {} more lines", r.lines.len() - 5);
                }
            }
        }
        Cmd::Tag { note, category, clear_category, add, remove } => {
            if category.is_none() && !clear_category && add.is_empty() && remove.is_empty() {
                bail!("nothing to change; pass --category, --clear-category, --add or --remove");
            }
            let change = MetaChange { category, clear_category, add_tags: add, remove_tags: remove };
            print_doc(&ws.classify(&note, &change)?);
        }
        Cmd::Dupes => {
            let groups = ws.duplicates()?;
            if groups.is_empty() {
                println!("no duplicates");
            }
            for group in groups {
                println!("same content: {}", group.join(", "));
            }
        }
        Cmd::Sync => {
            let changed = registry::sync(&home()?, &ws)?;
            if changed.is_empty() {
                println!("{} is up to date", ws.root().display());
            } else {
                println!("updated {} in {}", changed.join(" and "), ws.root().display());
            }
        }
        Cmd::Init { .. } | Cmd::Workspace { .. } | Cmd::Connect { .. } | Cmd::Mcp { .. } => unreachable!("handled in main"),
    }
    Ok(())
}

fn print_doc(doc: &Doc) {
    let mut meta = Vec::new();
    if let Some(category) = &doc.category {
        meta.push(format!("category: {category}"));
    }
    if !doc.tags.is_empty() {
        meta.push(format!("tags: {}", doc.tags.join(", ")));
    }
    let meta = if meta.is_empty() { String::new() } else { format!("  ({})", meta.join("; ")) };
    println!("{}  {}{meta}", doc.id, doc.title);
}

fn open_editor(path: &Path) -> Result<()> {
    let editor = ["VISUAL", "EDITOR"]
        .iter()
        .filter_map(|var| std::env::var(var).ok())
        .find(|v| !v.trim().is_empty())
        .unwrap_or_else(|| if cfg!(windows) { "notepad".into() } else { "vi".into() });
    let mut parts = editor.split_whitespace();
    let program = parts.next().context("editor command is empty")?;
    let status = Command::new(program)
        .args(parts)
        .arg(path)
        .status()
        .with_context(|| format!("cannot start editor {program:?}"))?;
    if !status.success() {
        bail!("editor exited with {status}");
    }
    Ok(())
}
