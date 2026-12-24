# Trailnote

[![CI](https://github.com/iNguyenQuocDoan/Trailnote/actions/workflows/ci.yml/badge.svg)](https://github.com/iNguyenQuocDoan/Trailnote/actions/workflows/ci.yml) [![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

English | [Tiếng Việt](README.vi.md)

Local, Markdown-based long-term memory for AI coding agents such as Claude Code, Codex and Cursor. Written in Rust, with a desktop app, a CLI and an MCP server. No account, nothing leaves your machine.

Trailnote was called Engram until December 2026. It is not related to the hosted service of that name.

Each project keeps its memory as plain Markdown files in a `.memory/` folder, next to the code. Trailnote has no database and no cloud service. The files are the only source of truth, so you can read them, edit them, review them in pull requests and commit them like any other file.

![Trailnote desktop app with a note open](docs/images/ghi-chu.png)

## What it does

- **One memory per project.** `trailnote init` creates `.memory/` and an `INDEX.md` that lists every note by category.
- **Tells your agent how to use it.** Trailnote adds a short section to `AGENTS.md` that tells the agent to read the index first, then open only the notes it needs.
- **Imports your existing notes** from single `.md` files or whole folders, and never overwrites a note. Identical content is reported as a duplicate. A different note under the same name is reported as a conflict, and you can keep both.
- **Categories and tags** live in the note's own YAML frontmatter, so other Markdown tools can read them too.
- **Search** finds the notes that contain every word you type, case-insensitive.
- **MCP server** (`trailnote mcp`) lets agents list, search, read and create notes directly. There is no tool to edit or delete, so an agent cannot rewrite old memory through it. A note that looks like it holds a credential (an API key, a GitHub or AWS token, a private key, a password inside a URL) is refused, so it does not end up in a committed file.
- **Project template**: notes you put in the template are copied into every new project. It starts with ARCHITECTURE, CONVENTIONS, DECISIONS, KNOWN_ISSUES, REQUIREMENTS, STATUS and TESTING skeletons.
- **One copy of your own rules.** The template's `RULES.md` holds how you like to work. It is never copied into a project; `trailnote connect claude --global` makes every Claude Code session read it.
- **Says who may change what.** Agents may update `STATUS.md` and `KNOWN_ISSUES.md` by themselves. They must ask before changing any other existing note. This is an instruction to the agent, not a lock on the files.
- **Watches the files.** The app refreshes the list and the index when an agent or another editor changes `.memory/`.

## Why not just CLAUDE.md?

You can keep using CLAUDE.md. Trailnote covers what it does not:

- **CLAUDE.md is loaded whole into every session.** It works for a page of standing rules. Months of decisions, bug causes and status updates do not fit there. Trailnote keeps one file per note and an index, so the agent opens only the notes the task needs.
- **Claude Code's auto memory stays on your machine, outside the repository.** Teammates and CI never see it. `.memory/` is committed with the code, so the whole team reads the same notes and reviews changes to them in pull requests.
- **CLAUDE.md is for Claude Code only.** `.memory/` is plain Markdown with a section in `AGENTS.md`, so Codex, Cursor and other agents read the same notes.

[basic-memory](https://github.com/basicmachines-co/basic-memory) also keeps memory as Markdown on your disk. It builds one knowledge base, in `~/basic-memory` by default, with semantic search and a knowledge graph, and shares it with a team through its paid cloud. Trailnote keeps a separate memory inside each repository and shares it through git. Its search matches words, not meaning. It is a single Rust executable, with no Python to install.

## Install

On Windows, download `trailnote-0.1.0-windows-x64.zip` from the [latest release](https://github.com/iNguyenQuocDoan/Trailnote/releases/latest). It holds `trailnote.exe` (the command and the MCP server) and `trailnote-app.exe` (the desktop app). Put `trailnote.exe` in a folder on your `PATH`.

To build from source you need Rust 1.85 or newer.

```sh
git clone https://github.com/iNguyenQuocDoan/Trailnote.git
cd Trailnote
cargo install --path crates/trailnote-cli      # the `trailnote` command, includes the MCP server
cargo build --release -p trailnote-app         # the desktop app: target/release/trailnote-app(.exe)
```

To build the desktop app you need WebView2 on Windows (it ships with Windows 10 and 11), the Xcode Command Line Tools on macOS, or `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` and `librsvg2-dev` on Debian or Ubuntu. Trailnote is written for Windows, macOS and Linux, but so far it has only been tested on Windows 11.

## Quick start

```sh
cd my-project
trailnote init                                   # .memory/, INDEX.md and the AGENTS.md section
trailnote import ~/notes/backend --category api  # bring in existing notes
trailnote search token expiry
```

After `init` the project contains:

```
my-project/
  AGENTS.md        a "Project memory" section between <!-- trailnote:start --> and <!-- trailnote:end -->
  .memory/
    INDEX.md       every note, grouped by category (rewritten by Trailnote)
    backend/auth.md
```

Trailnote changes nothing in `AGENTS.md` outside its own markers.

## Connect an agent over MCP

All of these run the `trailnote` command, so install it first and make sure it is on your `PATH`.

### Claude Code plugin

The plugin connects the MCP server in every project and adds a skill that tells Claude when to read the notes and what is worth saving:

```
/plugin marketplace add iNguyenQuocDoan/Trailnote
/plugin install trailnote@inguyenquocdoan
```

Then run `trailnote connect claude` once in each project, so every session starts with the index of notes (see below).

### Claude Desktop

On Windows, download `trailnote-0.1.0-windows-x64.mcpb` from the [latest release](https://github.com/iNguyenQuocDoan/Trailnote/releases/latest) and open it with Claude Desktop. It asks for the project folder whose notes Claude should use. The extension carries its own `trailnote.exe`, so nothing else needs installing.

### MCP only

Claude Code, from the project folder:

```sh
claude mcp add trailnote -- trailnote mcp
```

To share the setup with your team, add a `.mcp.json` file at the project root. Cursor reads the same format from `.cursor/mcp.json`:

```json
{
  "mcpServers": {
    "trailnote": { "command": "trailnote", "args": ["mcp"] }
  }
}
```

For Codex, add this to `~/.codex/config.toml`:

```toml
[mcp_servers.trailnote]
command = "trailnote"
args = ["mcp"]
```

The server finds the project from the folder the agent starts it in. If the agent starts it somewhere else, pass `trailnote mcp --root /path/to/project`.

Claude Code does not read `AGENTS.md` when the project has a `CLAUDE.md`, and versions before 2.1.277 never do. Run `trailnote connect claude` in the project to add the lines `@AGENTS.md` and `@.memory/INDEX.md` to its `CLAUDE.md`. The rest of the file stays as it is. The index is imported as well because an agent told only to read it first often answers without looking. The plugin and the MCP server do not do this for you.

## Commands

| Command | What it does |
|---------|--------------|
| `trailnote init [PATH] [--name N]` | Set up `.memory/`, the index and the `AGENTS.md` section, register the project, and copy in the template for a new project |
| `trailnote import PATH... [--category C] [--tag T]... [--keep-both]` | Import `.md` files or folders without overwriting anything |
| `trailnote list [--category C] [--tag T]` | List notes |
| `trailnote show NOTE` / `trailnote edit NOTE` | Print a note, or open it in `$VISUAL` or `$EDITOR` |
| `trailnote search WORD... [--category C]` | Find notes that contain every word |
| `trailnote tag NOTE [--category C \| --clear-category] [--add T]... [--remove T]...` | Change a note's category and tags |
| `trailnote dupes` | List notes with identical content |
| `trailnote sync` | Rebuild `INDEX.md` and the `AGENTS.md` section after editing files by hand |
| `trailnote connect claude [--global]` | Add `@AGENTS.md` and `@.memory/INDEX.md` to the project's `CLAUDE.md`. With `--global`, add the template's `RULES.md` to your own `CLAUDE.md` instead |
| `trailnote mcp [--root PATH]` | Run the MCP server over stdio |
| `trailnote workspace list` / `remove N` | List registered projects, or forget one (its files stay where they are) |

Use `-w NAME` to work on a registered project from anywhere, or `-w @template` to edit the template.

## How it is built

```
crates/
  trailnote-core/   library: workspace, import, search, frontmatter, registry, AGENTS.md section, Claude Code connection
  trailnote-cli/    the `trailnote` binary, including the MCP server (src/mcp.rs, plain JSON-RPC, no SDK)
  trailnote-app/    Tauri 2 desktop app; the UI is plain HTML, CSS and JS with no build step
plugins/trailnote/  Claude Code plugin: the MCP server and the project-memory skill
mcpb/            Claude Desktop extension manifest; server.json lists it in the MCP Registry
```

All the logic lives in `trailnote-core`. The CLI, the MCP server and the app are thin layers over it. Every call reads the folder again, so nothing goes stale when files change outside Trailnote.

```sh
cargo test
```

## Limits

- Every command reads the whole `.memory/` folder. This stays fast up to a few thousand notes.
- Search matches substrings and does not rank results.
- The app's interface is in Vietnamese.

## Documentation

- [User guide, in Vietnamese](docs/huong-dan.md)
- [README in Vietnamese](README.vi.md)

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
