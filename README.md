# Engram

English | [Tiếng Việt](README.vi.md)

Local, Markdown-based long-term memory for AI coding agents such as Claude Code, Codex and Cursor. Written in Rust, with a desktop app, a CLI and an MCP server.

Each project keeps its memory as plain Markdown files in a `.memory/` folder, next to the code. Engram has no database and no cloud service. The files are the only source of truth, so you can read them, edit them, review them in pull requests and commit them like any other file.

![Engram desktop app with a note open](docs/images/ghi-chu.png)

## What it does

- **One memory per project.** `engram init` creates `.memory/` and an `INDEX.md` that lists every note by category.
- **Tells your agent how to use it.** Engram adds a short section to `AGENTS.md` that tells the agent to read the index first, then open only the notes it needs.
- **Imports your existing notes** from single `.md` files or whole folders, and never overwrites a note. Identical content is reported as a duplicate. A different note under the same name is reported as a conflict, and you can keep both.
- **Categories and tags** live in the note's own YAML frontmatter, so other Markdown tools can read them too.
- **Search** finds the notes that contain every word you type, case-insensitive.
- **MCP server** (`engram mcp`) lets agents list, search, read and create notes directly. There is no tool to edit or delete, so an agent cannot rewrite old memory through it. A note that looks like it holds a credential (an API key, a GitHub or AWS token, a private key, a password inside a URL) is refused, so it does not end up in a committed file.
- **Project template**: notes you put in the template are copied into every new project. It starts with ARCHITECTURE, CONVENTIONS, DECISIONS, KNOWN_ISSUES, REQUIREMENTS, STATUS and TESTING skeletons.
- **One copy of your own rules.** The template's `RULES.md` holds how you like to work. It is never copied into a project; `engram connect claude --global` makes every Claude Code session read it.
- **Says who may change what.** Agents may update `STATUS.md` and `KNOWN_ISSUES.md` by themselves. They must ask before changing any other existing note. This is an instruction to the agent, not a lock on the files.
- **Watches the files.** The app refreshes the list and the index when an agent or another editor changes `.memory/`.

## Install

You need Rust 1.85 or newer.

```sh
git clone https://github.com/iNguyenQuocDoan/Engram.git
cd Engram
cargo install --path crates/engram-cli      # the `engram` command, includes the MCP server
cargo build --release -p engram-app         # the desktop app: target/release/engram-app(.exe)
```

To build the desktop app you need WebView2 on Windows (it ships with Windows 10 and 11), the Xcode Command Line Tools on macOS, or `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` and `librsvg2-dev` on Debian or Ubuntu. Engram is written for Windows, macOS and Linux, but so far it has only been tested on Windows 11.

## Quick start

```sh
cd my-project
engram init                                   # .memory/, INDEX.md and the AGENTS.md section
engram import ~/notes/backend --category api  # bring in existing notes
engram search token expiry
```

After `init` the project contains:

```
my-project/
  AGENTS.md        a "Project memory" section between <!-- engram:start --> and <!-- engram:end -->
  .memory/
    INDEX.md       every note, grouped by category (rewritten by Engram)
    backend/auth.md
```

Engram changes nothing in `AGENTS.md` outside its own markers.

## Connect an agent over MCP

All of these run the `engram` command, so install it first and make sure it is on your `PATH`.

### Claude Code plugin

The plugin connects the MCP server in every project and adds a skill that tells Claude when to read the notes and what is worth saving:

```
/plugin marketplace add iNguyenQuocDoan/Engram
/plugin install engram@inguyenquocdoan
```

### MCP only

Claude Code, from the project folder:

```sh
claude mcp add engram -- engram mcp
```

To share the setup with your team, add a `.mcp.json` file at the project root. Cursor reads the same format from `.cursor/mcp.json`:

```json
{
  "mcpServers": {
    "engram": { "command": "engram", "args": ["mcp"] }
  }
}
```

For Codex, add this to `~/.codex/config.toml`:

```toml
[mcp_servers.engram]
command = "engram"
args = ["mcp"]
```

The server finds the project from the folder the agent starts it in. If the agent starts it somewhere else, pass `engram mcp --root /path/to/project`.

Claude Code does not read `AGENTS.md` when the project has a `CLAUDE.md`, and versions before 2.1.277 never do. Run `engram connect claude` in the project to add the line `@AGENTS.md` to its `CLAUDE.md`. The rest of the file stays as it is.

## Commands

| Command | What it does |
|---------|--------------|
| `engram init [PATH] [--name N]` | Set up `.memory/`, the index and the `AGENTS.md` section, register the project, and copy in the template for a new project |
| `engram import PATH... [--category C] [--tag T]... [--keep-both]` | Import `.md` files or folders without overwriting anything |
| `engram list [--category C] [--tag T]` | List notes |
| `engram show NOTE` / `engram edit NOTE` | Print a note, or open it in `$VISUAL` or `$EDITOR` |
| `engram search WORD... [--category C]` | Find notes that contain every word |
| `engram tag NOTE [--category C \| --clear-category] [--add T]... [--remove T]...` | Change a note's category and tags |
| `engram dupes` | List notes with identical content |
| `engram sync` | Rebuild `INDEX.md` and the `AGENTS.md` section after editing files by hand |
| `engram connect claude [--global]` | Add `@AGENTS.md` to the project's `CLAUDE.md`. With `--global`, add the template's `RULES.md` to your own `CLAUDE.md` instead |
| `engram mcp [--root PATH]` | Run the MCP server over stdio |
| `engram workspace list` / `remove N` | List registered projects, or forget one (its files stay where they are) |

Use `-w NAME` to work on a registered project from anywhere, or `-w @template` to edit the template.

## How it is built

```
crates/
  engram-core/   library: workspace, import, search, frontmatter, registry, AGENTS.md section, Claude Code connection
  engram-cli/    the `engram` binary, including the MCP server (src/mcp.rs, plain JSON-RPC, no SDK)
  engram-app/    Tauri 2 desktop app; the UI is plain HTML, CSS and JS with no build step
plugins/engram/  Claude Code plugin: the MCP server and the project-memory skill
```

All the logic lives in `engram-core`. The CLI, the MCP server and the app are thin layers over it. Every call reads the folder again, so nothing goes stale when files change outside Engram.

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
