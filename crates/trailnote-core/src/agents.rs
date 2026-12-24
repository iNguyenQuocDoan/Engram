//! The section trailnote keeps in the project's AGENTS.md, between two markers.
//! Text outside the markers belongs to the user and is never changed.

use anyhow::{Result, bail};

pub const START: &str = "<!-- trailnote:start -->";
pub const END: &str = "<!-- trailnote:end -->";
/// Markers written while the project was called Engram; the section is moved to the new ones.
const OLD_MARKERS: (&str, &str) = ("<!-- engram:start -->", "<!-- engram:end -->");

const BODY: &str = "\
## Project memory

This project keeps long-term notes as Markdown files in `.memory/`.

- Before a task, read `.memory/INDEX.md`. It lists every note, grouped by category.
- Open only the notes that relate to the task. Do not load the whole folder.
- If the `trailnote` MCP server is connected, use its tools (`list_notes`, `search_notes`, `read_note`, `create_note`). Otherwise run `trailnote search <words>` or search `.memory/` directly.
- Update without asking, within the work the user approved: `STATUS.md` when a task starts, finishes or changes state, and `KNOWN_ISSUES.md` when you find a bug or learn a lesson. The same goes for a note that serves the same purpose under another name. Write only what you have verified.
- Ask before changing `REQUIREMENTS.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `RULES.md`, `AGENTS.md` or any other existing note: propose the change and wait for approval. The same goes for renaming or deleting a note.
- You may add a new note for verified knowledge that no note covers. It must not change a requirement, the architecture or a decision.
- Never edit `INDEX.md`. Trailnote generates it.
";

pub fn block() -> String {
    format!("{START}\n{BODY}{END}")
}

/// Returns AGENTS.md with the trailnote section added or refreshed.
pub fn upsert(existing: Option<&str>) -> Result<String> {
    let block = block();
    let Some(text) = existing.filter(|t| !t.trim().is_empty()) else {
        return Ok(format!("{block}\n"));
    };
    for (start_marker, end_marker) in [(START, END), OLD_MARKERS] {
        if let Some(start) = text.find(start_marker) {
            let Some(len) = text[start..].find(end_marker) else {
                bail!("AGENTS.md has `{start_marker}` but no `{end_marker}`; fix it by hand, then retry");
            };
            let end = start + len + end_marker.len();
            return Ok(format!("{}{block}{}", &text[..start], &text[end..]));
        }
    }
    Ok(format!("{}\n\n{block}\n", text.trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_when_missing() {
        assert_eq!(upsert(None).unwrap(), format!("{}\n", block()));
    }

    #[test]
    fn appends_after_user_text() {
        let out = upsert(Some("# Rules\nBe nice.\n")).unwrap();
        assert_eq!(out, format!("# Rules\nBe nice.\n\n{}\n", block()));
    }

    #[test]
    fn replaces_only_between_markers() {
        let old = format!("top\n{START}\nold text\n{END}\nbottom\n");
        assert_eq!(upsert(Some(&old)).unwrap(), format!("top\n{}\nbottom\n", block()));
        let again = upsert(Some(&upsert(Some(&old)).unwrap())).unwrap();
        assert_eq!(again.matches(START).count(), 1);
    }

    #[test]
    fn moves_a_section_written_by_engram() {
        let (start, end) = OLD_MARKERS;
        let old = format!("top\n{start}\nold text\n{end}\nbottom\n");
        let out = upsert(Some(&old)).unwrap();
        assert_eq!(out, format!("top\n{}\nbottom\n", block()));
        assert!(!out.contains(start));
    }

    #[test]
    fn refuses_a_broken_block() {
        assert!(upsert(Some(&format!("{START}\nno end"))).is_err());
    }

    #[test]
    fn says_which_notes_need_approval() {
        let line = |start: &str| BODY.lines().find(|l| l.starts_with(start)).unwrap();
        let free = line("- Update without asking");
        let controlled = line("- Ask before changing");
        for note in ["STATUS.md", "KNOWN_ISSUES.md"] {
            assert!(free.contains(note) && !controlled.contains(note), "{note}");
        }
        // Projects set up before the starter notes use their own file names.
        assert!(free.contains("same purpose"));
        for note in ["REQUIREMENTS.md", "ARCHITECTURE.md", "DECISIONS.md", "RULES.md", "AGENTS.md"] {
            assert!(controlled.contains(note) && !free.contains(note), "{note}");
        }
    }
}
