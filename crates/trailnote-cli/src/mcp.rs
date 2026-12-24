//! Minimal MCP server over stdio: newline-delimited JSON-RPC 2.0, tools only.
//! Agents start it with `trailnote mcp`; it serves the project found from `root`.

use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use trailnote_core::{Doc, MetaChange, Workspace, secrets};
use serde_json::{Value, json};

/// Protocol versions this server can speak; tools work the same in all of them.
const PROTOCOLS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub fn serve(root: PathBuf) -> Result<()> {
    let server = Server { root };
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(message) => server.handle(&message),
            Err(e) => Some(error(Value::Null, -32700, format!("parse error: {e}"))),
        };
        if let Some(reply) = reply {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

struct Server {
    root: PathBuf,
}

impl Server {
    /// Answers one message. Notifications (no `id`) get no answer.
    fn handle(&self, message: &Value) -> Option<Value> {
        let id = message.get("id")?.clone();
        let params = message.get("params").cloned().unwrap_or_else(|| json!({}));
        let result = match message.get("method").and_then(Value::as_str).unwrap_or("") {
            "initialize" => {
                let asked = params["protocolVersion"].as_str().unwrap_or("");
                let version = PROTOCOLS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOLS[0]);
                json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "trailnote", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": "Long-term notes for this project. Call list_notes or search_notes first, then read_note only for notes that matter to the task. Save new knowledge with create_note; existing notes cannot be changed here.",
                })
            }
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tools() }),
            "tools/call" => self.call(&params),
            method => return Some(error(id, -32601, format!("method not found: {method}"))),
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    /// Tool failures are reported inside the result, so the agent can read them.
    fn call(&self, params: &Value) -> Value {
        let name = params["name"].as_str().unwrap_or("");
        match self.run(name, &params["arguments"]) {
            Ok(text) => json!({ "content": [{ "type": "text", "text": text }] }),
            Err(e) => json!({ "content": [{ "type": "text", "text": format!("{e:#}") }], "isError": true }),
        }
    }

    fn run(&self, tool: &str, args: &Value) -> Result<String> {
        // Looked up on every call, so notes added meanwhile are always seen.
        let ws = Workspace::discover(&self.root)?;
        let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
        let required = |key: &str| text(key).with_context(|| format!("missing argument `{key}`"));
        match tool {
            "list_notes" => {
                let docs: Vec<Doc> = ws
                    .docs()?
                    .into_iter()
                    .filter(|d| text("category").is_none_or(|c| d.category.as_deref() == Some(c)))
                    .filter(|d| text("tag").is_none_or(|t| d.tags.iter().any(|x| x == t)))
                    .collect();
                if docs.is_empty() {
                    return Ok("No notes.".into());
                }
                Ok(docs.iter().map(describe).collect::<Vec<_>>().join("\n"))
            }
            "search_notes" => {
                let results = ws.search(required("query")?)?;
                if results.is_empty() {
                    return Ok("No note contains all of those words.".into());
                }
                let blocks: Vec<String> = results
                    .iter()
                    .map(|r| {
                        let lines: Vec<String> =
                            r.lines.iter().take(5).map(|(n, l)| format!("  line {n}: {l}")).collect();
                        format!("{}\n{}", describe(&r.doc), lines.join("\n"))
                    })
                    .collect();
                Ok(blocks.join("\n"))
            }
            "read_note" => ws.read(required("id")?),
            "create_note" => {
                let id = required("id")?;
                let content = args["content"].as_str().context("missing argument `content`")?;
                if let Some(secret) = secrets::find_secret(content) {
                    bail!(
                        "not saved: line {} looks like a {}. Notes are plain files that often get committed. \
                         Write a placeholder or the name of the environment variable instead.",
                        secret.line,
                        secret.kind
                    );
                }
                let doc = ws.create(id, content)?;
                let tags: Vec<String> = match &args["tags"] {
                    Value::Array(items) => items.iter().filter_map(Value::as_str).map(String::from).collect(),
                    Value::Null => Vec::new(),
                    _ => bail!("`tags` must be a list of strings"),
                };
                let doc = if text("category").is_some() || !tags.is_empty() {
                    let change = MetaChange {
                        category: text("category").map(String::from),
                        add_tags: tags,
                        ..Default::default()
                    };
                    ws.classify(&doc.id, &change)?
                } else {
                    doc
                };
                Ok(format!("Created {}", describe(&doc)))
            }
            _ => bail!("unknown tool {tool:?}"),
        }
    }
}

fn describe(doc: &Doc) -> String {
    let mut meta = Vec::new();
    if let Some(category) = &doc.category {
        meta.push(format!("category: {category}"));
    }
    if !doc.tags.is_empty() {
        meta.push(format!("tags: {}", doc.tags.join(", ")));
    }
    let meta = if meta.is_empty() { String::new() } else { format!(" ({})", meta.join("; ")) };
    format!("{}: {}{meta}", doc.id, doc.title)
}

fn error(id: Value, code: i64, message: String) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn tools() -> Value {
    let string = |description: &str| json!({ "type": "string", "description": description });
    let read_only = json!({ "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false });
    json!([
        {
            "name": "list_notes",
            "description": "List the project's notes: id, title, category and tags. Filter by category or tag.",
            "inputSchema": {
                "type": "object",
                "properties": { "category": string("Only this category"), "tag": string("Only notes with this tag") },
            },
            "annotations": read_only,
        },
        {
            "name": "search_notes",
            "description": "Find notes that contain every word of the query (case-insensitive). Returns matching lines.",
            "inputSchema": {
                "type": "object",
                "properties": { "query": string("Words to look for") },
                "required": ["query"],
            },
            "annotations": read_only,
        },
        {
            "name": "read_note",
            "description": "Read the full text of one note.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": string("Note id from list_notes or search_notes, e.g. backend/auth.md") },
                "required": ["id"],
            },
            "annotations": read_only,
        },
        {
            "name": "create_note",
            "description": "Save a new note. Fails if the id is taken: existing notes are never overwritten.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": string("File name inside .memory/, folders with /, e.g. decisions/cache"),
                    "content": string("Markdown text; start with a # heading"),
                    "category": string("Optional category"),
                    "tags": { "type": "array", "items": { "type": "string" }, "description": "Optional tags" },
                },
                "required": ["id", "content"],
            },
            // Never overwrites, so a repeated call changes nothing.
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> (tempfile::TempDir, Server) {
        let dir = tempfile::tempdir().unwrap();
        Workspace::init(dir.path()).unwrap();
        let root = dir.path().join("src");
        (dir, Server { root })
    }

    fn call(server: &Server, tool: &str, arguments: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments } });
        server.handle(&message).unwrap()["result"].clone()
    }

    fn text(result: &Value) -> &str {
        result["content"][0]["text"].as_str().unwrap()
    }

    #[test]
    fn handshake_and_tool_list() {
        let (_dir, server) = server();
        let init = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t" } } });
        let reply = server.handle(&init).unwrap();
        assert_eq!(reply["id"], 1);
        assert_eq!(reply["result"]["protocolVersion"], "2025-06-18");

        let unknown_version = json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize",
            "params": { "protocolVersion": "1999-01-01" } });
        assert_eq!(server.handle(&unknown_version).unwrap()["result"]["protocolVersion"], PROTOCOLS[0]);

        assert!(server.handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());

        let list = server.handle(&json!({ "jsonrpc": "2.0", "id": "a", "method": "tools/list" })).unwrap();
        let names: Vec<_> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].clone()).collect();
        assert_eq!(names, ["list_notes", "search_notes", "read_note", "create_note"]);
        for tool in list["result"]["tools"].as_array().unwrap() {
            let read_only = tool["name"] != "create_note";
            assert_eq!(tool["annotations"]["readOnlyHint"], read_only);
            for hint in ["destructiveHint", "idempotentHint", "openWorldHint"] {
                assert!(tool["annotations"][hint].is_boolean(), "{hint}");
            }
        }

        let missing = server.handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "nope" })).unwrap();
        assert_eq!(missing["error"]["code"], -32601);
    }

    #[test]
    fn create_list_search_read() {
        let (_dir, server) = server();
        let created = call(&server, "create_note", json!({
            "id": "decisions/cache", "content": "# Cache\nRedis, 5 minute expiry.\n",
            "category": "decisions", "tags": ["redis"] }));
        assert_eq!(text(&created), "Created decisions/cache.md: Cache (category: decisions; tags: redis)");

        let again = call(&server, "create_note", json!({ "id": "decisions/cache", "content": "other" }));
        assert_eq!(again["isError"], true);

        // Made up, and joined at run time so secret scanners do not flag it.
        let token = ["ghp_", "16C7e42F292c6912E7710c838347Ae178B4a"].concat();
        let leak = call(&server, "create_note", json!({ "id": "deploy", "content": format!("# Deploy\nGH_TOKEN={token}\n") }));
        assert_eq!(leak["isError"], true);
        assert!(text(&leak).starts_with("not saved: line 2 looks like a GitHub token."));
        assert!(!text(&leak).contains(&token));
        assert_eq!(call(&server, "read_note", json!({ "id": "deploy.md" }))["isError"], true);

        assert!(text(&call(&server, "list_notes", json!({ "tag": "redis" }))).starts_with("decisions/cache.md"));
        assert_eq!(text(&call(&server, "list_notes", json!({ "category": "other" }))), "No notes.");
        assert!(text(&call(&server, "search_notes", json!({ "query": "minute REDIS" }))).contains("line 6: Redis, 5 minute expiry."));
        assert!(text(&call(&server, "read_note", json!({ "id": "decisions/cache" }))).ends_with("# Cache\nRedis, 5 minute expiry.\n"));

        let bad = call(&server, "read_note", json!({ "id": "../secret" }));
        assert_eq!(bad["isError"], true);
        assert_eq!(call(&server, "search_notes", json!({}))["isError"], true);
    }
}
