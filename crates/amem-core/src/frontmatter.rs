//! YAML frontmatter, read just enough to manage `category` and `tags`.
//! Every other frontmatter line is kept as-is so imported files round-trip.

use anyhow::{Result, bail};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Meta {
    pub category: Option<String>,
    pub tags: Vec<String>,
    other: Vec<String>,
}

/// Splits a document into its metadata and its body.
/// Text without a closed `---` block has no metadata and is all body.
pub fn parse(text: &str) -> (Meta, &str) {
    // Windows tools often save UTF-8 with a byte order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return (Meta::default(), text);
    };
    let mut fm_len = 0;
    let mut body_start = None;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            body_start = Some(fm_len + line.len());
            break;
        }
        fm_len += line.len();
    }
    let Some(body_start) = body_start else {
        return (Meta::default(), text);
    };

    let mut meta = Meta::default();
    let mut lines = rest[..fm_len].lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(value) = key_value(line, "category") {
            meta.category = Some(unquote(value)).filter(|c| !c.is_empty());
        } else if let Some(value) = key_value(line, "tags") {
            if value.is_empty() {
                // Block list form: `tags:` followed by `- item` lines.
                while let Some(item) = lines
                    .peek()
                    .and_then(|l| l.trim_start().strip_prefix("- "))
                    .map(unquote)
                {
                    meta.tags.push(item);
                    lines.next();
                }
            } else {
                let value = value.trim_start_matches('[').trim_end_matches(']');
                meta.tags
                    .extend(value.split(',').map(unquote).filter(|t| !t.is_empty()));
            }
        } else {
            meta.other.push(line.to_string());
        }
    }
    (meta, &rest[body_start..])
}

impl Meta {
    pub fn add_tag(&mut self, tag: &str) {
        if !self.tags.iter().any(|t| t == tag) {
            self.tags.push(tag.to_string());
        }
    }

    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
    }

    /// Rebuilds the document: this metadata, then `body` untouched.
    pub fn render(&self, body: &str) -> String {
        let mut lines = self.other.clone();
        if let Some(category) = &self.category {
            lines.push(format!("category: {category}"));
        }
        if !self.tags.is_empty() {
            lines.push(format!("tags: [{}]", self.tags.join(", ")));
        }
        if lines.is_empty() {
            return body.to_string();
        }
        format!("---\n{}\n---\n{body}", lines.join("\n"))
    }
}

/// Checks a category or tag so that writing it back keeps the frontmatter valid YAML.
pub fn check_label(label: &str) -> Result<String> {
    let label = label.trim();
    let bad_char = |c: char| c.is_control() || ",[]{}:#\"'".contains(c);
    let bad_start = label.starts_with(['-', '&', '*', '!', '|', '>', '%', '@', '`', '?']);
    if label.is_empty() || bad_start || label.chars().any(bad_char) {
        bail!("invalid category or tag {label:?}: use letters, digits, spaces and - _ / .");
    }
    Ok(label.to_string())
}

fn key_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?.strip_prefix(':').map(str::trim)
}

fn unquote(value: &str) -> String {
    value.trim().trim_matches(['"', '\'']).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_frontmatter_is_all_body() {
        let (meta, body) = parse("# Title\ntext");
        assert_eq!(meta, Meta::default());
        assert_eq!(body, "# Title\ntext");
    }

    #[test]
    fn unclosed_frontmatter_is_all_body() {
        let text = "---\ncategory: x\n# no closing line";
        assert_eq!(parse(text).1, text);
    }

    #[test]
    fn reads_flow_and_block_tags_and_crlf() {
        let (meta, body) = parse("---\r\ncategory: \"api\"\r\ntags: [a, 'b']\r\n---\r\nbody");
        assert_eq!(meta.category.as_deref(), Some("api"));
        assert_eq!(meta.tags, ["a", "b"]);
        assert_eq!(body, "body");

        let (meta, _) = parse("---\ntags:\n  - x\n  - y\ntitle: T\n---\n");
        assert_eq!(meta.tags, ["x", "y"]);
        assert_eq!(meta.other, ["title: T"]);
    }

    #[test]
    fn byte_order_mark_is_ignored() {
        let (meta, body) = parse("\u{feff}---\ncategory: x\n---\n# T");
        assert_eq!(meta.category.as_deref(), Some("x"));
        assert_eq!(body, "# T");
        assert_eq!(parse("\u{feff}# T").1, "# T");
    }

    #[test]
    fn render_keeps_unknown_keys_and_body() {
        let text = "---\ntitle: Keep me\nnested:\n  a: 1\n---\nbody\n";
        let (mut meta, body) = parse(text);
        meta.category = Some("notes".into());
        meta.add_tag("t1");
        meta.add_tag("t1");
        assert_eq!(
            meta.render(body),
            "---\ntitle: Keep me\nnested:\n  a: 1\ncategory: notes\ntags: [t1]\n---\nbody\n"
        );
    }

    #[test]
    fn empty_meta_renders_body_only() {
        assert_eq!(Meta::default().render("body"), "body");
    }

    #[test]
    fn labels_that_would_break_yaml_are_rejected() {
        assert_eq!(check_label("  Kiến trúc/API ").unwrap(), "Kiến trúc/API");
        for bad in ["", "a,b", "a: b", "[x]", "#x", "*alias", "-x", "a\nb"] {
            assert!(check_label(bad).is_err(), "{bad:?}");
        }
    }
}
