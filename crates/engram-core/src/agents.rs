//! The section engram keeps in the project's AGENTS.md, between two markers.
//! Text outside the markers belongs to the user and is never changed.

use anyhow::{Result, bail};

pub const START: &str = "<!-- engram:start -->";
pub const END: &str = "<!-- engram:end -->";

const BODY: &str = "\
## Project memory

This project keeps long-term notes as Markdown files in `.memory/`.

- Before a task, read `.memory/INDEX.md`. It lists every note, grouped by category.
- Open only the notes that relate to the task. Do not load the whole folder.
- If the `engram` MCP server is connected, use its tools (`list_notes`, `search_notes`, `read_note`, `create_note`). Otherwise run `engram search <words>` or search `.memory/` directly.
- Do not edit, rename or delete files in `.memory/` unless the user asks. To save something new, add a new file instead of changing an old one.
";

pub fn block() -> String {
    format!("{START}\n{BODY}{END}")
}

/// Returns AGENTS.md with the engram section added or refreshed.
pub fn upsert(existing: Option<&str>) -> Result<String> {
    let block = block();
    let Some(text) = existing.filter(|t| !t.trim().is_empty()) else {
        return Ok(format!("{block}\n"));
    };
    match text.find(START) {
        Some(start) => {
            let Some(len) = text[start..].find(END) else {
                bail!("AGENTS.md has `{START}` but no `{END}`; fix it by hand, then retry");
            };
            let end = start + len + END.len();
            Ok(format!("{}{block}{}", &text[..start], &text[end..]))
        }
        None => Ok(format!("{}\n\n{block}\n", text.trim_end())),
    }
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
    fn refuses_a_broken_block() {
        assert!(upsert(Some(&format!("{START}\nno end"))).is_err());
    }
}
