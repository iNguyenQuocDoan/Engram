use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::{agents, frontmatter};

pub const MEMORY_DIR: &str = ".memory";
/// Generated list of notes inside `.memory/`; reserved, not a note itself.
pub const INDEX_FILE: &str = "INDEX.md";
pub const AGENTS_FILE: &str = "AGENTS.md";

const SKIP_DIRS: &[&str] = &["node_modules", "target"];

/// One note. `id` is its path inside `.memory/`, with `/` separators.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Doc {
    pub id: String,
    pub title: String,
    pub category: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct ImportOptions {
    pub category: Option<String>,
    pub tags: Vec<String>,
    /// Import a file whose name is taken under a free `name-N.md` instead of skipping it.
    pub keep_both: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ImportOutcome {
    Imported { source: PathBuf, id: String },
    /// Same content as a note already in memory: skipped.
    Duplicate { source: PathBuf, existing: String },
    /// A note with that name exists with other content: skipped, the old note is kept.
    Conflict { source: PathBuf, existing: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub doc: Doc,
    /// Matching lines as (line number from 1, trimmed text).
    pub lines: Vec<(usize, String)>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct MetaChange {
    pub category: Option<String>,
    pub clear_category: bool,
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,
}

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    /// Creates `.memory/` in `root` if needed, then writes the index and the AGENTS.md section.
    pub fn init(root: &Path) -> Result<Self> {
        let ws = Self { root: std::path::absolute(root)? };
        let mem = ws.memory_dir();
        fs::create_dir_all(&mem).with_context(|| format!("cannot create {}", mem.display()))?;
        ws.sync()?;
        Ok(ws)
    }

    pub fn open(root: &Path) -> Result<Self> {
        let ws = Self { root: std::path::absolute(root)? };
        if !ws.memory_dir().is_dir() {
            bail!("{} has no {MEMORY_DIR}/ folder; run `trailnote init` there first", ws.root.display());
        }
        Ok(ws)
    }

    /// The nearest folder at or above `start` that has a `.memory/` folder.
    pub fn discover(start: &Path) -> Result<Self> {
        let start = std::path::absolute(start)?;
        match start.ancestors().find(|dir| dir.join(MEMORY_DIR).is_dir()) {
            Some(root) => Ok(Self { root: root.to_path_buf() }),
            None => bail!(
                "no {MEMORY_DIR}/ folder in {} or above it; run `trailnote init` or pass --workspace",
                start.display()
            ),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn memory_dir(&self) -> PathBuf {
        self.root.join(MEMORY_DIR)
    }

    /// File path of a note. Accepts `notes/a`, `notes/a.md` or `.memory/notes/a.md`,
    /// and refuses anything that would leave `.memory/`.
    pub fn path_of(&self, id: &str) -> Result<PathBuf> {
        let trimmed = id.trim();
        let trimmed = [".memory/", ".memory\\"]
            .iter()
            .find_map(|p| trimmed.strip_prefix(p))
            .unwrap_or(trimmed);
        let mut rel = PathBuf::new();
        for part in trimmed.split(['/', '\\']) {
            if part.is_empty() || part == "." || part == ".." || part.contains(':') {
                bail!("invalid note name {id:?}");
            }
            rel.push(part);
        }
        if !is_markdown(&rel) {
            rel.as_mut_os_string().push(".md");
        }
        Ok(self.memory_dir().join(rel))
    }

    pub fn read(&self, id: &str) -> Result<String> {
        let path = self.path_of(id)?;
        fs::read_to_string(&path).with_context(|| format!("cannot read note {id:?}"))
    }

    pub fn docs(&self) -> Result<Vec<Doc>> {
        Ok(self.load_all()?.iter().map(|(id, text)| doc_from(id, text)).collect())
    }

    /// Copies Markdown files, or every `.md` file under a folder, into `.memory/`.
    /// Never replaces an existing note: same content is a duplicate, same name is a conflict.
    pub fn import(&self, sources: &[PathBuf], opts: &ImportOptions) -> Result<Vec<ImportOutcome>> {
        let category = opts.category.as_deref().map(frontmatter::check_label).transpose()?;
        let tags = opts
            .tags
            .iter()
            .map(|t| frontmatter::check_label(t))
            .collect::<Result<Vec<_>>>()?;

        // Read every source first, so a bad one stops the import before anything is written.
        let mut plan = Vec::new();
        for src in sources {
            let src = std::path::absolute(src)?;
            if src.is_dir() {
                let mut files = Vec::new();
                markdown_files(&src, &mut files)?;
                for file in files {
                    let rel = file.strip_prefix(&src)?.to_path_buf();
                    plan.push((file, rel));
                }
            } else if src.is_file() && is_markdown(&src) {
                let name = PathBuf::from(src.file_name().unwrap_or_default());
                plan.push((src, name));
            } else {
                bail!("{} is not a Markdown file or a folder", src.display());
            }
        }
        let plan = plan
            .into_iter()
            .map(|(src, rel)| {
                let text = fs::read_to_string(&src)
                    .with_context(|| format!("cannot read {} as UTF-8 text", src.display()))?;
                Ok((src, rel, text))
            })
            .collect::<Result<Vec<_>>>()?;

        let mut known: HashMap<String, String> = self
            .load_all()?
            .into_iter()
            .map(|(id, text)| (body_key(&text), id))
            .filter(|(key, _)| !key.is_empty())
            .collect();

        let mem = self.memory_dir();
        let mut outcomes = Vec::new();
        for (source, rel, text) in plan {
            let key = body_key(&text);
            if let Some(existing) = known.get(&key).filter(|_| !key.is_empty()) {
                outcomes.push(ImportOutcome::Duplicate { source, existing: existing.clone() });
                continue;
            }
            let mut target = mem.join(&rel);
            if target.exists() {
                if !opts.keep_both {
                    outcomes.push(ImportOutcome::Conflict { source, existing: id_of(&rel) });
                    continue;
                }
                target = free_name(&target);
            }
            let content = if category.is_some() || !tags.is_empty() {
                let (mut meta, body) = frontmatter::parse(&text);
                if category.is_some() {
                    meta.category = category.clone();
                }
                for tag in &tags {
                    meta.add_tag(tag);
                }
                meta.render(body)
            } else {
                text
            };
            if let Some(dir) = target.parent() {
                fs::create_dir_all(dir)?;
            }
            // create_new: never replace a file, even one that appeared after the exists() check.
            fs::File::create_new(&target)
                .and_then(|mut f| f.write_all(content.as_bytes()))
                .with_context(|| format!("cannot write {}", target.display()))?;
            let id = id_of(target.strip_prefix(&mem)?);
            if !key.is_empty() {
                known.insert(key, id.clone());
            }
            outcomes.push(ImportOutcome::Imported { source, id });
        }

        if outcomes.iter().any(|o| matches!(o, ImportOutcome::Imported { .. })) {
            self.write_index()?;
        }
        Ok(outcomes)
    }

    /// Creates a new note. Fails if a note with that name exists.
    pub fn create(&self, id: &str, content: &str) -> Result<Doc> {
        let path = self.path_of(id)?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::File::create_new(&path)
            .and_then(|mut f| f.write_all(content.as_bytes()))
            .map_err(|e| match e.kind() {
                ErrorKind::AlreadyExists => anyhow::anyhow!("a note named {id:?} already exists"),
                _ => anyhow::Error::new(e).context(format!("cannot write {}", path.display())),
            })?;
        self.write_index()?;
        Ok(doc_from(&id_of(path.strip_prefix(self.memory_dir())?), content))
    }

    /// Copies every note of `other`, except `skip`, that this workspace does not have yet.
    /// Existing notes are never replaced. Returns how many were copied.
    pub fn copy_notes_from(&self, other: &Workspace, skip: &str) -> Result<usize> {
        let mut copied = 0;
        for (id, text) in other.load_all()? {
            let path = self.path_of(&id)?;
            if id == skip || path.exists() {
                continue;
            }
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::File::create_new(&path)
                .and_then(|mut f| f.write_all(text.as_bytes()))
                .with_context(|| format!("cannot write {}", path.display()))?;
            copied += 1;
        }
        if copied > 0 {
            self.write_index()?;
        }
        Ok(copied)
    }

    /// Replaces a note's text, but only if the file still holds `expected`,
    /// so a change made outside the editor is never lost.
    pub fn save(&self, id: &str, expected: &str, content: &str) -> Result<Doc> {
        let path = self.path_of(id)?;
        let current = fs::read_to_string(&path).with_context(|| format!("cannot read note {id:?}"))?;
        if current != expected {
            bail!("{id} was changed outside this editor since you opened it; reload it before saving");
        }
        fs::write(&path, content).with_context(|| format!("cannot write {}", path.display()))?;
        self.write_index()?;
        Ok(doc_from(&id_of(path.strip_prefix(self.memory_dir())?), content))
    }

    /// Changes a note's category and tags. The body is not touched.
    pub fn classify(&self, id: &str, change: &MetaChange) -> Result<Doc> {
        let path = self.path_of(id)?;
        let text = fs::read_to_string(&path).with_context(|| format!("cannot read note {id:?}"))?;
        let (mut meta, body) = frontmatter::parse(&text);
        if change.clear_category {
            meta.category = None;
        }
        if let Some(category) = &change.category {
            meta.category = Some(frontmatter::check_label(category)?);
        }
        for tag in &change.add_tags {
            meta.add_tag(&frontmatter::check_label(tag)?);
        }
        for tag in &change.remove_tags {
            meta.remove_tag(tag.trim());
        }
        let new_text = meta.render(body);
        if new_text != text {
            fs::write(&path, &new_text)?;
            self.write_index()?;
        }
        Ok(doc_from(&id_of(path.strip_prefix(self.memory_dir())?), &new_text))
    }

    /// Notes that contain every word of `query`, case-insensitive, with the lines that match.
    pub fn search(&self, query: &str) -> Result<Vec<SearchResult>> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            bail!("search query is empty");
        }
        let mut results = Vec::new();
        for (id, text) in self.load_all()? {
            let haystack = format!("{id}\n{text}").to_lowercase();
            if !words.iter().all(|w| haystack.contains(w.as_str())) {
                continue;
            }
            let lines = text
                .lines()
                .enumerate()
                .filter(|(_, line)| {
                    let line = line.to_lowercase();
                    words.iter().any(|w| line.contains(w.as_str()))
                })
                .map(|(i, line)| (i + 1, line.trim().to_string()))
                .collect();
            results.push(SearchResult { doc: doc_from(&id, &text), lines });
        }
        Ok(results)
    }

    /// Groups of notes whose bodies are identical (frontmatter and line endings ignored).
    pub fn duplicates(&self) -> Result<Vec<Vec<String>>> {
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for (id, text) in self.load_all()? {
            let key = body_key(&text);
            if !key.is_empty() {
                groups.entry(key).or_default().push(id);
            }
        }
        let mut groups: Vec<_> = groups.into_values().filter(|g| g.len() > 1).collect();
        groups.sort();
        Ok(groups)
    }

    /// Rewrites `.memory/INDEX.md` and the trailnote section of AGENTS.md: the files that
    /// changed, as paths from the project root.
    pub fn sync(&self) -> Result<Vec<String>> {
        let mut changed = Vec::new();
        if self.write_index()? {
            changed.push(format!("{MEMORY_DIR}/{INDEX_FILE}"));
        }
        let path = self.root.join(AGENTS_FILE);
        let old = match fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
        };
        let new = agents::upsert(old.as_deref())?;
        if old.as_deref() != Some(new.as_str()) {
            fs::write(&path, new).with_context(|| format!("cannot write {}", path.display()))?;
            changed.push(AGENTS_FILE.to_string());
        }
        Ok(changed)
    }

    /// Rewrites `.memory/INDEX.md`: false when it already said the same.
    pub fn write_index(&self) -> Result<bool> {
        let path = self.memory_dir().join(INDEX_FILE);
        let index = render_index(&self.docs()?);
        if fs::read_to_string(&path).is_ok_and(|old| old == index) {
            return Ok(false);
        }
        fs::write(&path, index).with_context(|| format!("cannot write {}", path.display()))?;
        Ok(true)
    }

    /// Every note as (id, text), sorted by id.
    // shortcut: reads the whole folder on each call; fine for thousands of notes, add a cached index if it gets slow.
    fn load_all(&self) -> Result<Vec<(String, String)>> {
        let mem = self.memory_dir();
        let mut files = Vec::new();
        markdown_files(&mem, &mut files)?;
        let mut notes = Vec::new();
        for path in files {
            let id = id_of(path.strip_prefix(&mem)?);
            if id == INDEX_FILE {
                continue;
            }
            let bytes = fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
            notes.push((id, String::from_utf8_lossy(&bytes).into_owned()));
        }
        notes.sort();
        Ok(notes)
    }
}

fn doc_from(id: &str, text: &str) -> Doc {
    let (meta, body) = frontmatter::parse(text);
    let title = body
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let stem = Path::new(id).file_stem().unwrap_or_default();
            stem.to_string_lossy().into_owned()
        });
    Doc { id: id.to_string(), title, category: meta.category, tags: meta.tags }
}

/// What two notes must share to count as duplicates.
fn body_key(text: &str) -> String {
    frontmatter::parse(text).1.replace("\r\n", "\n").trim().to_string()
}

fn id_of(rel: &Path) -> String {
    let parts: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect();
    parts.join("/")
}

fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

/// `.md` files under `dir`, skipping hidden folders (`.git`, `.memory`) and build output.
fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if entry.file_type()?.is_dir() {
            if !name.starts_with('.') && !SKIP_DIRS.contains(&name.as_ref()) {
                markdown_files(&path, out)?;
            }
        } else if is_markdown(&path) {
            out.push(path);
        }
    }
    Ok(())
}

fn free_name(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (2..)
        .map(|n| path.with_file_name(format!("{stem}-{n}{ext}")))
        .find(|p| !p.exists())
        .expect("some numbered name is free")
}

fn render_index(docs: &[Doc]) -> String {
    let mut out = String::from(
        "# Memory index\n\n<!-- Generated by trailnote from the notes in this folder. Edits here are overwritten. -->\n",
    );
    if docs.is_empty() {
        out.push_str("\nNo notes yet.\n");
        return out;
    }
    // Key (is_uncategorized, name) puts categories in order and "Uncategorized" last.
    let mut groups: BTreeMap<(bool, &str), Vec<&Doc>> = BTreeMap::new();
    for doc in docs {
        let key = (doc.category.is_none(), doc.category.as_deref().unwrap_or("Uncategorized"));
        groups.entry(key).or_default().push(doc);
    }
    for ((_, name), list) in groups {
        out.push_str(&format!("\n## {name}\n\n"));
        for doc in list {
            let title = doc.title.replace('[', "\\[").replace(']', "\\]");
            out.push_str(&format!("- [{title}](<{}>)", doc.id));
            if !doc.tags.is_empty() {
                out.push_str(&format!(" (tags: {})", doc.tags.join(", ")));
            }
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup() -> (TempDir, Workspace) {
        let dir = tempfile::tempdir().unwrap();
        let ws = Workspace::init(&dir.path().join("proj")).unwrap();
        (dir, ws)
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Writes a source file outside the workspace and returns its path.
    fn src(dir: &TempDir, rel: &str, text: &str) -> PathBuf {
        let path = dir.path().join("src").join(rel);
        write(&path, text);
        path
    }

    #[test]
    fn init_creates_memory_index_and_one_agents_section() {
        let (_dir, ws) = setup();
        assert!(ws.memory_dir().join(INDEX_FILE).is_file());
        Workspace::init(ws.root()).unwrap();
        let agents_md = fs::read_to_string(ws.root().join(AGENTS_FILE)).unwrap();
        assert_eq!(agents_md.matches(agents::START).count(), 1);
    }

    #[test]
    fn sync_names_only_the_files_it_changed() {
        let (_dir, ws) = setup();
        assert!(ws.sync().unwrap().is_empty(), "init wrote both already");
        ws.create("notes/a", "# A\n").unwrap();
        fs::write(ws.root().join(AGENTS_FILE), "# Mine\n").unwrap();
        // The note was indexed as it was created; the AGENTS.md section was taken out.
        assert_eq!(ws.sync().unwrap(), [AGENTS_FILE]);
        fs::remove_file(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert_eq!(ws.sync().unwrap(), [format!("{MEMORY_DIR}/{INDEX_FILE}")]);
        assert!(ws.sync().unwrap().is_empty());
    }

    #[test]
    fn open_and_discover() {
        let (dir, ws) = setup();
        let found = Workspace::discover(&ws.root().join("src").join("deep")).unwrap();
        assert_eq!(found.root(), ws.root());
        assert!(Workspace::open(dir.path()).is_err());
    }

    #[test]
    fn imports_files_and_folders_keeping_structure() {
        let (dir, ws) = setup();
        let one = src(&dir, "one.md", "# One\nbody one");
        src(&dir, "folder/a.md", "# A\nalpha");
        src(&dir, "folder/sub/b.MD", "beta");
        src(&dir, "folder/.git/c.md", "hidden");
        src(&dir, "folder/node_modules/d.md", "deps");
        src(&dir, "folder/note.txt", "not markdown");

        let out = ws.import(&[one, dir.path().join("src/folder")], &ImportOptions::default()).unwrap();
        assert_eq!(out.len(), 3);
        let ids: Vec<_> = ws.docs().unwrap().into_iter().map(|d| d.id).collect();
        assert_eq!(ids, ["a.md", "one.md", "sub/b.MD"]);

        let index = fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert!(index.contains("- [One](<one.md>)"));
        assert!(index.contains("- [b](<sub/b.MD>)"));
    }

    #[test]
    fn same_content_is_a_duplicate_even_with_other_frontmatter() {
        let (dir, ws) = setup();
        let a = src(&dir, "a.md", "same text\n");
        let b = src(&dir, "b.md", "---\ncategory: x\n---\nsame text\r\n");
        let out = ws.import(&[a, b.clone()], &ImportOptions::default()).unwrap();
        assert_eq!(out[1], ImportOutcome::Duplicate { source: b, existing: "a.md".into() });
        assert_eq!(ws.docs().unwrap().len(), 1);
    }

    #[test]
    fn same_name_with_other_content_never_overwrites() {
        let (dir, ws) = setup();
        ws.import(&[src(&dir, "x/note.md", "old")], &ImportOptions::default()).unwrap();
        let newer = src(&dir, "y/note.md", "new");

        let out = ws.import(std::slice::from_ref(&newer), &ImportOptions::default()).unwrap();
        assert!(matches!(&out[0], ImportOutcome::Conflict { existing, .. } if existing == "note.md"));
        assert_eq!(ws.read("note").unwrap(), "old");

        let keep_both = ImportOptions { keep_both: true, ..Default::default() };
        let out = ws.import(&[newer], &keep_both).unwrap();
        assert!(matches!(&out[0], ImportOutcome::Imported { id, .. } if id == "note-2.md"));
        assert_eq!(ws.read("note").unwrap(), "old");
        assert_eq!(ws.read("note-2").unwrap(), "new");
    }

    #[test]
    fn import_sets_category_and_tags_and_keeps_other_frontmatter() {
        let (dir, ws) = setup();
        let file = src(&dir, "n.md", "---\nauthor: me\ntags: [old]\n---\n# N\ntext");
        let opts = ImportOptions {
            category: Some("decisions".into()),
            tags: vec!["db".into()],
            keep_both: false,
        };
        ws.import(&[file], &opts).unwrap();
        assert_eq!(
            ws.read("n.md").unwrap(),
            "---\nauthor: me\ncategory: decisions\ntags: [old, db]\n---\n# N\ntext"
        );
        assert_eq!(ws.docs().unwrap()[0].category.as_deref(), Some("decisions"));
    }

    #[test]
    fn import_without_options_copies_bytes_unchanged() {
        let (dir, ws) = setup();
        let text = "---\nweird:   spacing\n---\r\n# T\r\nbody\r\n";
        ws.import(&[src(&dir, "t.md", text)], &ImportOptions::default()).unwrap();
        assert_eq!(ws.read("t").unwrap(), text);
    }

    #[test]
    fn a_bad_source_stops_the_import_before_writing() {
        let (dir, ws) = setup();
        let good = src(&dir, "good.md", "g");
        let bad = src(&dir, "bad.txt", "b");
        assert!(ws.import(&[good, bad], &ImportOptions::default()).is_err());
        assert!(ws.import(&[dir.path().join("missing.md")], &ImportOptions::default()).is_err());
        assert!(ws.docs().unwrap().is_empty());
    }

    #[test]
    fn classify_changes_only_frontmatter() {
        let (dir, ws) = setup();
        ws.import(&[src(&dir, "n.md", "# N\nbody\n")], &ImportOptions::default()).unwrap();

        let change = MetaChange {
            category: Some("api".into()),
            add_tags: vec!["auth".into(), "auth".into()],
            ..Default::default()
        };
        let doc = ws.classify("n", &change).unwrap();
        assert_eq!(doc.tags, ["auth"]);
        assert_eq!(ws.read("n").unwrap(), "---\ncategory: api\ntags: [auth]\n---\n# N\nbody\n");
        let index = fs::read_to_string(ws.memory_dir().join(INDEX_FILE)).unwrap();
        assert!(index.contains("## api\n\n- [N](<n.md>) (tags: auth)"));

        let undo = MetaChange { clear_category: true, remove_tags: vec!["auth".into()], ..Default::default() };
        assert_eq!(ws.classify("n", &undo).unwrap().category, None);
        assert_eq!(ws.read("n").unwrap(), "# N\nbody\n");

        let bad = MetaChange { category: Some("a: b".into()), ..Default::default() };
        assert!(ws.classify("n", &bad).is_err());
        assert!(ws.classify("missing", &change).is_err());
    }

    #[test]
    fn create_refuses_an_existing_name() {
        let (_dir, ws) = setup();
        let doc = ws.create("ideas/first", "# First idea\n").unwrap();
        assert_eq!((doc.id.as_str(), doc.title.as_str()), ("ideas/first.md", "First idea"));
        let err = ws.create("ideas/first.md", "other").unwrap_err().to_string();
        assert!(err.contains("already exists"), "{err}");
        assert_eq!(ws.read("ideas/first").unwrap(), "# First idea\n");
        assert!(ws.create("../escape", "x").is_err());
    }

    #[test]
    fn save_refuses_when_the_file_changed_on_disk() {
        let (_dir, ws) = setup();
        ws.create("n", "v1").unwrap();
        ws.save("n", "v1", "v2").unwrap();
        assert_eq!(ws.read("n").unwrap(), "v2");
        assert!(ws.save("n", "v1", "v3").is_err());
        assert_eq!(ws.read("n").unwrap(), "v2");
    }

    #[test]
    fn search_needs_every_word_and_reports_matching_lines() {
        let (dir, ws) = setup();
        ws.import(
            &[
                src(&dir, "a.md", "# Auth\nToken expires after 1h\nother line"),
                src(&dir, "b.md", "token only"),
            ],
            &ImportOptions::default(),
        )
        .unwrap();
        let results = ws.search("TOKEN expires").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].doc.id, "a.md");
        assert_eq!(results[0].lines, [(2, "Token expires after 1h".to_string())]);
        assert_eq!(ws.search("token").unwrap().len(), 2);
        assert!(ws.search("  ").is_err());
    }

    #[test]
    fn duplicates_lists_copies_already_in_memory() {
        let (_dir, ws) = setup();
        write(&ws.memory_dir().join("a.md"), "dup");
        write(&ws.memory_dir().join("sub/b.md"), "---\ntags: [x]\n---\ndup\n");
        write(&ws.memory_dir().join("c.md"), "unique");
        assert_eq!(ws.duplicates().unwrap(), [["a.md", "sub/b.md"]]);
    }

    #[test]
    fn note_names_cannot_leave_the_memory_folder() {
        let (_dir, ws) = setup();
        for bad in ["../secret", "a/../../b", "C:/x", "", "/abs", "a\\..\\..\\b"] {
            assert!(ws.path_of(bad).is_err(), "{bad:?}");
        }
        let expected = ws.memory_dir().join("notes").join("a.md");
        assert_eq!(ws.path_of(".memory/notes/a").unwrap(), expected);
        assert_eq!(ws.path_of("notes\\a.md").unwrap(), expected);
    }
}
