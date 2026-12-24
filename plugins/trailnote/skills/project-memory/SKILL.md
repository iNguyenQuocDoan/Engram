---
name: project-memory
description: Use at the start of any task in a project that has a .memory/ folder, before planning or editing code, and whenever you learn something the next session would otherwise have to rediscover (a decision and its reason, the real cause of a hard bug, a convention, where work stopped). Reads and saves the project's Trailnote notes through the trailnote MCP tools.
---

# Project memory

The project keeps long-term notes as Markdown files in `.memory/`. They are plain files in the repository, often committed and reviewed like code.

## At the start of a task

1. Call `list_notes`, or `search_notes` with the words of the task.
2. Call `read_note` only for notes that bear on the task. Do not read every note.
3. Read `STATUS.md` when the user asks where work stopped, or before you continue earlier work.

If the tools say there is no `.memory/` folder, tell the user once that `trailnote init` sets one up. Do not run it yourself.

## What to save

Save knowledge that is verified and that a later session would need:

- A decision and the reason for it, including options that were rejected.
- The real cause of a hard or recurring bug, and how it was fixed.
- A convention of this project that the code does not show.
- How to build, test or run something when it is not obvious.

Do not save what the code, the git history or an existing note already says, guesses, or a summary of the conversation.

## How to save

- New knowledge goes in a new note with `create_note`. Start the content with a `# ` heading. Use a folder in the id when it helps, such as `decisions/cache`.
- `create_note` never overwrites. Existing notes are changed by editing the file in `.memory/`, and only within these limits:
  - `STATUS.md` (where work stands) and `KNOWN_ISSUES.md` (bugs and lessons) may be updated without asking, for work the user approved.
  - Any other existing note: propose the change and wait for the user's approval. The same goes for renaming or deleting a note.
- Never edit `INDEX.md`. Trailnote generates it.
- Never write a secret into a note. Name the environment variable instead. `create_note` refuses content that looks like a token, a key or a password.
