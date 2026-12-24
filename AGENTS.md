<!-- trailnote:start -->
## Project memory

This project keeps long-term notes as Markdown files in `.memory/`.

- Before a task, read `.memory/INDEX.md`. It lists every note, grouped by category.
- Open only the notes that relate to the task. Do not load the whole folder.
- If the `trailnote` MCP server is connected, use its tools (`list_notes`, `search_notes`, `read_note`, `create_note`). Otherwise run `trailnote search <words>` or search `.memory/` directly.
- Update without asking, within the work the user approved: `STATUS.md` when a task starts, finishes or changes state, and `KNOWN_ISSUES.md` when you find a bug or learn a lesson. The same goes for a note that serves the same purpose under another name. Write only what you have verified.
- Ask before changing `REQUIREMENTS.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `RULES.md`, `AGENTS.md` or any other existing note: propose the change and wait for approval. The same goes for renaming or deleting a note.
- You may add a new note for verified knowledge that no note covers. It must not change a requirement, the architecture or a decision.
- Never edit `INDEX.md`. Trailnote generates it.
<!-- trailnote:end -->
