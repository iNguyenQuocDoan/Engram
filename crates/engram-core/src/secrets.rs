//! Spots credentials in text an agent wants to save. Notes are plain files
//! that often get committed, so a token written into one is a leak.
//!
//! Only shapes that are almost never anything else are matched: known token
//! prefixes, PEM private keys and passwords inside URLs. A word like
//! "password" on its own is fine, so notes can still talk about secrets.

/// A credential found in the text. The value itself is not kept, so it
/// cannot end up in an error message or a log.
#[derive(Debug, PartialEq, Eq)]
pub struct Secret {
    /// 1-based line number.
    pub line: usize,
    pub kind: &'static str,
}

pub fn find_secret(text: &str) -> Option<Secret> {
    text.lines().enumerate().find_map(|(i, line)| line_secret(line).map(|kind| Secret { line: i + 1, kind }))
}

fn line_secret(line: &str) -> Option<&'static str> {
    if line.contains("-----BEGIN") && line.contains("PRIVATE KEY-----") {
        return Some("private key");
    }
    let word_chars = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    if let Some(kind) = line.split(|c: char| !word_chars(c)).find_map(token_kind) {
        return Some(kind);
    }
    if line.split(|c: char| c.is_whitespace() || "\"'`<>()[]".contains(c)).any(is_jwt) {
        return Some("JSON web token");
    }
    if url_password(line) {
        return Some("password in a URL");
    }
    None
}

fn token_kind(word: &str) -> Option<&'static str> {
    let len = word.len();
    // Random keys mix letters and digits; long kebab-case names do not.
    let random = word.chars().any(|c| c.is_ascii_digit()) && word.chars().any(|c| c.is_ascii_alphabetic());
    let starts = |prefixes: &[&str]| prefixes.iter().any(|p| word.starts_with(p));
    if len == 20 && starts(&["AKIA", "ASIA"]) && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
        Some("AWS access key")
    } else if len >= 40 && starts(&["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"]) {
        Some("GitHub token")
    } else if len >= 26 && starts(&["glpat-"]) {
        Some("GitLab token")
    } else if len >= 20 && random && starts(&["xoxb-", "xoxp-", "xoxa-", "xoxr-", "xoxs-"]) {
        Some("Slack token")
    } else if len >= 40 && random && starts(&["sk-ant-"]) {
        Some("Anthropic API key")
    } else if len >= 40 && random && starts(&["sk-"]) {
        Some("API key")
    } else if len >= 24 && starts(&["sk_live_", "rk_live_"]) {
        Some("Stripe live key")
    } else if len == 39 && starts(&["AIza"]) {
        Some("Google API key")
    } else {
        None
    }
}

fn is_jwt(word: &str) -> bool {
    let parts: Vec<&str> = word.split('.').collect();
    parts.len() == 3
        && parts[0].starts_with("eyJ")
        && parts[1].starts_with("eyJ")
        && parts.iter().all(|p| p.len() >= 10 && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
}

/// `scheme://user:password@host` with a real password, not a placeholder.
fn url_password(line: &str) -> bool {
    line.match_indices("://").any(|(i, _)| {
        let rest = &line[i + 3..];
        let authority = rest.split(|c: char| c == '/' || c.is_whitespace()).next().unwrap_or("");
        let Some((userinfo, _host)) = authority.rsplit_once('@') else { return false };
        let Some((_user, password)) = userinfo.split_once(':') else { return false };
        !is_placeholder(password)
    })
}

fn is_placeholder(password: &str) -> bool {
    let lower = password.to_ascii_lowercase();
    password.is_empty()
        || password.starts_with(['<', '$', '{', '*', '%', '['])
        || password.chars().all(|c| c == 'x' || c == 'X' || c == '*' || c == '.')
        || ["password", "pass", "passwd", "pwd", "secret", "changeme"].contains(&lower.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(text: &str) -> Option<&'static str> {
        find_secret(text).map(|s| s.kind)
    }

    /// Made-up values, joined at run time so secret scanners do not flag this file.
    fn fake(parts: &[&str]) -> String {
        parts.concat()
    }

    #[test]
    fn finds_known_tokens() {
        assert_eq!(kind(&fake(&["key ", "AKIA", "IOSFODNN7EXAMPLE", " here"])), Some("AWS access key"));
        assert_eq!(kind(&fake(&["GH_TOKEN=", "ghp_", "16C7e42F292c6912E7710c838347Ae178B4a"])), Some("GitHub token"));
        assert_eq!(kind(&fake(&["github_pat_", "11ABCDEFG0123456789_abcdefghijklmnopqrstuvwxyz"])), Some("GitHub token"));
        assert_eq!(kind("glpat-abc123"), None, "too short");
        assert_eq!(kind(&fake(&["glpat-", "abcdefghij0123456789"])), Some("GitLab token"));
        assert_eq!(kind(&fake(&["xoxb-", "123456789012-abcdefABCDEF"])), Some("Slack token"));
        assert_eq!(kind(&fake(&["\"sk-ant-", "api03-AbCdEf0123456789AbCdEf0123456789xyz\""])), Some("Anthropic API key"));
        assert_eq!(kind(&fake(&["OPENAI_API_KEY=sk-", "proj-AbCdEf0123456789AbCdEf0123456789xyzw"])), Some("API key"));
        assert_eq!(kind(&fake(&["sk_", "live_", "4eC39HqLyjWDarjtT1zdp7dc"])), Some("Stripe live key"));
        assert_eq!(kind(&fake(&["AIza", "SyDaGmWKa4JsXZ-HjGw7ISLn_3namBGewQe"])), Some("Google API key"));
    }

    #[test]
    fn finds_keys_jwts_and_url_passwords() {
        assert_eq!(kind("-----BEGIN OPENSSH PRIVATE KEY-----"), Some("private key"));
        let jwt = fake(&["Authorization: Bearer ", "eyJhbGciOiJIUzI1NiJ9", ".eyJzdWIiOiIxMjM0NTY3ODkwIn0", ".dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U"]);
        assert_eq!(kind(&jwt), Some("JSON web token"));
        assert_eq!(kind(&fake(&["DATABASE_URL=postgres://app:", "Xk29fj3", "@db.example.com/main"])), Some("password in a URL"));
    }

    #[test]
    fn reports_the_line() {
        let text = fake(&["# Deploy\n\nok\n", "AKIA", "IOSFODNN7EXAMPLE\n"]);
        assert_eq!(find_secret(&text), Some(Secret { line: 4, kind: "AWS access key" }));
    }

    #[test]
    fn leaves_ordinary_notes_alone() {
        for text in [
            "Rotate the password every 90 days. The token lives in GH_TOKEN.",
            "Connect with postgres://user:password@localhost:5432/app",
            "Use postgres://app:${DB_PASSWORD}@db/main or redis://:<password>@cache",
            "https://user@example.com/path and https://example.com:8080/x",
            "sk-learn-is-a-python-library-for-machine-learning-models",
            "Branch ghp_ prefix explained; AKIA keys are 20 characters.",
            "version 1.2.3 and file.name.md",
        ] {
            assert_eq!(find_secret(text), None, "{text}");
        }
    }
}
