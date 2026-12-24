// Show unexpected script errors in the status bar instead of failing silently.
window.addEventListener('error', (e) => showFatal(e.message));
window.addEventListener('unhandledrejection', (e) => showFatal(String(e.reason)));
function showFatal(text) {
  const status = document.getElementById('status');
  status.textContent = text;
  status.dataset.kind = 'error';
}

const { invoke } = window.__TAURI__.core;
const dialog = window.__TAURI__.dialog;

const UNCATEGORIZED = { kind: 'none' };
const TEMPLATE = '@template';

const state = {
  projects: [],
  project: null,
  notes: [],
  filter: null, // null = all, { kind: 'category' | 'tag', value } or UNCATEGORIZED
  query: '',
  results: null, // search results while a query is active
  note: null, // { id, original, doc } for the note open in the editor
};

const $ = (id) => document.getElementById(id);

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key.startsWith('on')) el.addEventListener(key.slice(2), value);
    else if (key === 'class') el.className = value;
    else if (key === 'value') el.value = value;
    else if (value === true) el.setAttribute(key, '');
    else if (value !== false && value != null) el.setAttribute(key, value);
  }
  for (const child of children.flat(Infinity)) {
    if (child != null && child !== false) el.append(child);
  }
  return el;
}

let statusTimer;
function say(text, kind = 'info') {
  const status = $('status');
  status.textContent = text;
  status.dataset.kind = kind;
  clearTimeout(statusTimer);
  if (kind !== 'error') statusTimer = setTimeout(() => { status.textContent = ''; }, 5000);
}
$('status').addEventListener('click', () => { $('status').textContent = ''; });

async function call(cmd, args = {}) {
  try {
    return await invoke(cmd, args);
  } catch (err) {
    say(String(err), 'error');
    throw err;
  }
}

function asList(picked) {
  if (picked == null) return [];
  return Array.isArray(picked) ? picked : [picked];
}

function splitTags(text) {
  return [...new Set(text.split(',').map((t) => t.trim()).filter(Boolean))];
}

// ---------- unsaved changes ----------

function isDirty() {
  const editor = $('editor');
  return Boolean(state.note && editor && editor.value !== state.note.original);
}

async function confirmLeave() {
  if (!isDirty()) return true;
  return dialog.ask('Ghi chú này có thay đổi chưa lưu. Bỏ các thay đổi đó?', {
    title: 'Trailnote',
    kind: 'warning',
    okLabel: 'Bỏ thay đổi',
    cancelLabel: 'Ở lại',
  });
}

// ---------- projects ----------

async function loadProjects(select) {
  state.projects = await call('projects');
  renderProjects();
  const remembered = localStorage.getItem('project');
  const usable = (name) => state.projects.some((p) => p.name === name && p.exists);
  const pick = [select, state.project, remembered].find(usable)
    ?? state.projects.find((p) => p.exists)?.name;
  if (pick) await openProject(pick, true);
  else showNoProject();
}

function renderProjects() {
  const list = $('projects');
  list.replaceChildren(...state.projects.map((p) => h('li', {},
    h('button', {
      'aria-current': String(p.name === state.project),
      disabled: !p.exists,
      title: p.exists ? p.path : `Không còn thư mục ${p.path}`,
      onclick: () => openProject(p.name),
    }, h('span', {}, p.name), !p.exists && h('span', { class: 'count' }, 'mất thư mục')),
  )));
  $('open-template').setAttribute('aria-current', String(state.project === TEMPLATE));
}

async function openProject(name, force = false) {
  if (!force && name === state.project) return;
  if (!(await confirmLeave())) return;
  const isTemplate = name === TEMPLATE;
  state.project = name;
  state.filter = null;
  state.query = '';
  state.results = null;
  state.note = null;
  if (!isTemplate) localStorage.setItem('project', name);
  $('search').value = '';
  for (const id of ['search', 'new-note', 'import-files', 'import-folder', 'find-dupes']) $(id).disabled = false;
  const path = isTemplate ? await call('template_path') : state.projects.find((p) => p.name === name)?.path;
  $('project-path').textContent = path ?? '';
  $('sync').hidden = isTemplate;
  $('connect-claude').hidden = isTemplate;
  $('forget').hidden = isTemplate;
  $('project-info').hidden = false;
  renderProjects();
  await loadNotes();
  showHome();
  await call('watch', { project: name });
}

// Fired by the app when files in the open project's .memory/ change on disk.
async function onMemoryChanged() {
  if (!state.project) return;
  await loadNotes();
  if (!state.note || isDirty() || !$('editor')) return;
  const { id } = state.note;
  try {
    const text = await invoke('read_note', { project: state.project, id });
    if (text === state.note.original) return;
    state.note = { id, original: text, doc: state.notes.find((d) => d.id === id) ?? state.note.doc };
    renderEditor();
    say(`${id} vừa được sửa ở nơi khác. Đang hiện bản mới.`);
  } catch {
    say(`${id} đã bị xoá hoặc đổi tên ở nơi khác.`, 'error');
    showHome();
  }
}

function showNoProject() {
  state.project = null;
  $('filters').hidden = true;
  $('project-info').hidden = true;
  $('notes').replaceChildren();
  for (const id of ['search', 'new-note', 'import-files', 'import-folder', 'find-dupes']) $(id).disabled = true;
  $('pane').replaceChildren(h('div', { class: 'view' },
    h('h1', {}, 'Thêm một dự án để bắt đầu'),
    h('p', {}, 'Chọn thư mục của dự án. Trailnote tạo thư mục .memory/ trong đó để giữ ghi chú, và thêm vào AGENTS.md một đoạn chỉ cho agent cách đọc chúng.'),
    h('button', { class: 'primary', onclick: addProject }, 'Chọn thư mục dự án…'),
  ));
}

async function addProject() {
  const folder = await dialog.open({ directory: true, title: 'Chọn thư mục dự án' });
  if (!folder) return;
  const { name, copied } = await call('add_project', { path: folder });
  await loadProjects(name);
  say(copied ? `Đã thêm dự án ${name}, kèm ${copied} ghi chú từ mẫu.` : `Đã thêm dự án ${name}.`, 'ok');
}

async function forgetProject() {
  const ok = await dialog.ask(
    `Bỏ ${state.project} khỏi danh sách? Thư mục .memory/ và các ghi chú vẫn giữ nguyên trên ổ đĩa.`,
    { title: 'Trailnote', kind: 'warning', okLabel: 'Bỏ khỏi danh sách', cancelLabel: 'Huỷ' },
  );
  if (!ok) return;
  await call('forget_project', { name: state.project });
  state.project = null;
  localStorage.removeItem('project');
  await loadProjects();
}

// ---------- notes list ----------

async function loadNotes() {
  state.notes = await call('notes', { project: state.project });
  state.results = state.query ? await call('search', { project: state.project, query: state.query }) : null;
  renderFilters();
  renderNotes();
}

function matchesFilter(doc) {
  const f = state.filter;
  if (!f) return true;
  if (f.kind === 'none') return !doc.category;
  if (f.kind === 'category') return doc.category === f.value;
  return doc.tags.includes(f.value);
}

function sameFilter(a, b) {
  return (a?.kind ?? null) === (b?.kind ?? null) && a?.value === b?.value;
}

function renderFilters() {
  const categories = new Map();
  const tags = new Map();
  let uncategorized = 0;
  for (const doc of state.notes) {
    if (doc.category) categories.set(doc.category, (categories.get(doc.category) ?? 0) + 1);
    else uncategorized += 1;
    for (const tag of doc.tags) tags.set(tag, (tags.get(tag) ?? 0) + 1);
  }
  const item = (label, count, filter) => h('li', {},
    h('button', {
      'aria-current': String(sameFilter(state.filter, filter)),
      onclick: () => { state.filter = filter; renderFilters(); renderNotes(); },
    }, h('span', {}, label), h('span', { class: 'count' }, String(count))),
  );
  const byName = (a, b) => a[0].localeCompare(b[0], 'vi');
  $('categories').replaceChildren(
    item('Tất cả', state.notes.length, null),
    ...[...categories].sort(byName).map(([name, n]) => item(name, n, { kind: 'category', value: name })),
    ...(uncategorized && categories.size ? [item('Chưa phân loại', uncategorized, UNCATEGORIZED)] : []),
  );
  $('tags').replaceChildren(...[...tags].sort(byName).map(([name, n]) => item(name, n, { kind: 'tag', value: name })));
  $('tags-heading').hidden = tags.size === 0;
  $('filters').hidden = false;
}

function renderNotes() {
  const source = state.results
    ? state.results.map((r) => ({ ...r.doc, lines: r.lines }))
    : state.notes;
  const shown = source.filter(matchesFilter);
  const list = $('notes');
  if (shown.length === 0) {
    const text = state.query
      ? `Không có ghi chú nào chứa “${state.query}”.`
      : state.notes.length
        ? 'Không có ghi chú nào trong mục này.'
        : 'Chưa có ghi chú. Nhập file .md hoặc tạo ghi chú mới.';
    list.replaceChildren(h('li', { class: 'empty' }, text));
    return;
  }
  list.replaceChildren(...shown.map((doc) => h('li', {},
    h('button', { 'aria-current': String(doc.id === state.note?.id), onclick: () => openNote(doc.id) },
      h('span', { class: 't' }, doc.title),
      h('span', { class: 'id' }, doc.id),
      doc.lines?.length ? h('span', { class: 'hit' }, `${doc.lines[0][0]}: ${doc.lines[0][1]}`) : null,
    ),
  )));
}

let searchTimer;
$('search').addEventListener('input', (e) => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(async () => {
    state.query = e.target.value.trim();
    state.results = state.query ? await call('search', { project: state.project, query: state.query }) : null;
    renderNotes();
  }, 200);
});

// ---------- editor ----------

async function openNote(id) {
  if (state.note?.id === id && $('editor')) return;
  if (!(await confirmLeave())) return;
  const text = await call('read_note', { project: state.project, id });
  const doc = state.notes.find((d) => d.id === id) ?? { id, title: id, category: null, tags: [] };
  state.note = { id, original: text, doc };
  renderNotes();
  renderEditor();
}

function renderEditor() {
  const { doc, original } = state.note;
  const category = h('input', { type: 'text', id: 'meta-category', value: doc.category ?? '' });
  const tags = h('input', { type: 'text', id: 'meta-tags', value: doc.tags.join(', '), placeholder: 'cách nhau bằng dấu phẩy' });
  const editor = h('textarea', { id: 'editor', spellcheck: 'false', 'aria-label': 'Nội dung ghi chú' });
  editor.value = original;
  const saveState = h('span', { class: 'save-state', id: 'save-state' });
  const saveButton = h('button', { class: 'primary', id: 'save', disabled: true, onclick: saveNote }, 'Lưu');
  editor.addEventListener('input', () => {
    const dirty = isDirty();
    saveButton.disabled = !dirty;
    saveState.className = 'save-state';
    saveState.textContent = dirty ? 'Có thay đổi chưa lưu' : '';
  });

  $('pane').replaceChildren(
    h('header', { class: 'note-head' },
      h('h1', { class: 'note-title' }, doc.title),
      h('p', { class: 'note-id' }, `.memory/${doc.id}`),
    ),
    h('form', { class: 'meta', onsubmit: (e) => { e.preventDefault(); applyMeta(); } },
      h('label', {}, 'Phân loại', category),
      h('label', { class: 'grow' }, 'Tag', tags),
      h('button', { type: 'submit' }, 'Đổi phân loại'),
    ),
    editor,
    h('div', { class: 'editor-bar' }, saveState, saveButton),
  );
}

async function saveNote() {
  if (!isDirty()) return;
  const content = $('editor').value;
  try {
    const doc = await invoke('save_note', {
      project: state.project, id: state.note.id, expected: state.note.original, content,
    });
    state.note = { id: doc.id, original: content, doc };
    // Update in place: re-rendering the textarea would move the caret.
    document.querySelector('.note-title').textContent = doc.title;
    $('save').disabled = !isDirty();
    $('save-state').className = 'save-state';
    $('save-state').textContent = isDirty() ? 'Có thay đổi chưa lưu' : '';
    await loadNotes();
    say('Đã lưu.', 'ok');
  } catch (err) {
    say(String(err), 'error');
    const saveState = $('save-state');
    saveState.className = 'save-state error';
    if (String(err).includes('changed outside')) {
      saveState.replaceChildren(
        'File đã bị sửa ở nơi khác. ',
        h('button', { class: 'quiet', onclick: reloadNote }, 'Mở bản trên ổ đĩa (bỏ thay đổi ở đây)'),
      );
    } else {
      saveState.textContent = 'Chưa lưu được. Xem lỗi ở thanh dưới cùng.';
    }
  }
}

async function reloadNote() {
  const id = state.note.id;
  const text = await call('read_note', { project: state.project, id });
  await loadNotes();
  const doc = state.notes.find((d) => d.id === id) ?? state.note.doc;
  state.note = { id, original: text, doc };
  renderEditor();
}

async function applyMeta() {
  if (isDirty()) {
    say('Lưu ghi chú trước khi đổi phân loại.', 'error');
    return;
  }
  const { doc } = state.note;
  const category = $('meta-category').value.trim();
  const tags = splitTags($('meta-tags').value);
  const change = {
    category: category && category !== doc.category ? category : null,
    clear_category: !category && Boolean(doc.category),
    add_tags: tags.filter((t) => !doc.tags.includes(t)),
    remove_tags: doc.tags.filter((t) => !tags.includes(t)),
  };
  if (!change.category && !change.clear_category && !change.add_tags.length && !change.remove_tags.length) return;
  await call('classify', { project: state.project, id: doc.id, change });
  await reloadNote();
  say('Đã đổi phân loại.', 'ok');
}

document.addEventListener('keydown', (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
    e.preventDefault();
    if ($('editor')) saveNote();
  }
});

// ---------- other views in the right pane ----------

function showHome() {
  state.note = null;
  renderNotes();
  const empty = state.notes.length === 0;
  if (state.project === TEMPLATE) {
    $('pane').replaceChildren(h('div', { class: 'view' },
      h('h1', {}, 'Mẫu cho dự án mới'),
      h('p', {}, 'Khi bạn thêm một dự án chưa có thư mục .memory/, các ghi chú ở đây được chép vào đó, trừ RULES.md. Dự án đã có .memory/ không bị ảnh hưởng. Sửa, thêm, xoá ghi chú mẫu như ghi chú thường.'),
      h('p', {}, 'RULES.md giữ quy tắc làm việc của riêng bạn và chỉ có một bản ở đây. Kết nối với Claude Code thì mọi phiên đều đọc file này.'),
      h('div', { class: 'row' },
        h('button', { onclick: showNewNote }, 'Ghi chú mới'),
        h('button', { onclick: () => pickImport(false) }, 'Nhập file'),
        h('button', { onclick: () => connectClaude('connect_claude_rules') }, 'Kết nối RULES.md với Claude Code'),
      ),
    ));
    return;
  }
  $('pane').replaceChildren(h('div', { class: 'view' },
    h('h1', {}, empty ? 'Dự án này chưa có ghi chú' : 'Chọn một ghi chú để xem và sửa'),
    h('p', {}, empty
      ? 'Nhập các file .md có sẵn, hoặc viết ghi chú đầu tiên. Ghi chú được lưu thành file trong .memory/ của dự án.'
      : `${state.notes.length} ghi chú trong .memory/. Agent đọc danh sách ở .memory/INDEX.md rồi mở ghi chú cần dùng.`),
    empty && h('div', { class: 'row' },
      h('button', { class: 'primary', onclick: () => pickImport(false) }, 'Nhập file'),
      h('button', { onclick: () => pickImport(true) }, 'Nhập thư mục'),
      h('button', { onclick: showNewNote }, 'Ghi chú mới'),
    ),
  ));
}

async function showNewNote() {
  if (!(await confirmLeave())) return;
  state.note = null;
  renderNotes();
  const name = h('input', { type: 'text', id: 'new-name', placeholder: 'quyet-dinh/chon-database', required: true });
  $('pane').replaceChildren(h('form', {
    class: 'view',
    onsubmit: async (e) => {
      e.preventDefault();
      const id = name.value.trim();
      const title = id.split(/[\\/]/).pop().replace(/\.md$/i, '');
      const doc = await call('create_note', { project: state.project, id, content: `# ${title}\n\n` });
      await loadNotes();
      await openNote(doc.id);
      $('editor').focus();
      say(`Đã tạo ${doc.id}.`, 'ok');
    },
  },
    h('h1', {}, 'Ghi chú mới'),
    h('p', {}, 'Đặt tên file trong .memory/. Dùng dấu / để đặt vào thư mục con. Tên đã có sẽ không bị ghi đè.'),
    h('label', { class: 'field' }, 'Tên file', name),
    h('button', { class: 'primary', type: 'submit' }, 'Tạo ghi chú'),
  ));
  name.focus();
}

async function pickImport(folder) {
  const picked = asList(await dialog.open(folder
    ? { directory: true, title: 'Chọn thư mục chứa file .md' }
    : { multiple: true, title: 'Chọn file .md', filters: [{ name: 'Markdown', extensions: ['md'] }] }));
  if (picked.length === 0) return;
  if (!(await confirmLeave())) return;
  showImportForm(picked, folder);
}

function showImportForm(paths, folder) {
  state.note = null;
  renderNotes();
  const category = h('input', { type: 'text', value: state.filter?.kind === 'category' ? state.filter.value : '' });
  const tags = h('input', { type: 'text', placeholder: 'cách nhau bằng dấu phẩy' });
  const keepBoth = h('input', { type: 'checkbox', id: 'keep-both' });
  const shown = paths.slice(0, 8);
  $('pane').replaceChildren(h('form', {
    class: 'view',
    onsubmit: async (e) => {
      e.preventDefault();
      await runImport(paths, {
        category: category.value.trim() || null,
        tags: splitTags(tags.value),
        keep_both: keepBoth.checked,
      });
    },
  },
    h('h1', {}, folder ? 'Nhập thư mục' : `Nhập ${paths.length} file`),
    h('p', {}, 'File trùng nội dung với ghi chú đã có sẽ được bỏ qua. Ghi chú cũ không bao giờ bị ghi đè.'),
    h('ul', { class: 'sources' },
      shown.map((p) => h('li', {}, p)),
      paths.length > shown.length && h('li', {}, `và ${paths.length - shown.length} mục khác`),
    ),
    h('label', { class: 'field' }, 'Phân loại cho các file này (không bắt buộc)', category),
    h('label', { class: 'field' }, 'Tag (không bắt buộc)', tags),
    h('label', { class: 'check' }, keepBoth, 'Nếu trùng tên với ghi chú khác, vẫn nhập dưới tên mới'),
    h('button', { class: 'primary', type: 'submit' }, 'Nhập'),
  ));
}

async function runImport(paths, options) {
  const outcomes = await call('import', { project: state.project, paths, options });
  await loadNotes();
  showImportReport(outcomes, options);
}

function showImportReport(outcomes, options) {
  const of = (kind) => outcomes.filter((o) => o.kind === kind);
  const imported = of('imported');
  const duplicates = of('duplicate');
  const conflicts = of('conflict');
  const noteLink = (id) => h('button', { class: 'quiet note-link', type: 'button', onclick: () => openNote(id) }, id);

  $('pane').replaceChildren(h('div', { class: 'view report' },
    h('h1', {}, imported.length ? `Đã nhập ${imported.length} ghi chú` : 'Không có ghi chú nào được nhập'),
    imported.length > 0 && [
      h('h2', { class: 'ok' }, `Đã nhập (${imported.length})`),
      h('ul', { class: 'sources' }, imported.map((o) => h('li', {}, noteLink(o.id)))),
    ],
    duplicates.length > 0 && [
      h('h2', { class: 'warn' }, `Bỏ qua vì trùng nội dung (${duplicates.length})`),
      h('ul', { class: 'sources' }, duplicates.map((o) => h('li', {},
        o.source, h('span', { class: 'detail' }, ' giống '), noteLink(o.existing)))),
    ],
    conflicts.length > 0 && [
      h('h2', { class: 'warn' }, `Bỏ qua vì trùng tên (${conflicts.length})`),
      h('p', {}, 'Đã có ghi chú cùng tên nhưng nội dung khác. Ghi chú cũ được giữ nguyên.'),
      h('ul', { class: 'sources' }, conflicts.map((o) => h('li', {},
        o.source, h('span', { class: 'detail' }, ' trùng tên '), noteLink(o.existing)))),
      h('button', {
        onclick: () => runImport(conflicts.map((o) => o.source), { ...options, keep_both: true }),
      }, 'Nhập các file này dưới tên mới'),
    ],
  ));
}

async function showDuplicates() {
  if (!(await confirmLeave())) return;
  state.note = null;
  renderNotes();
  const groups = await call('duplicates', { project: state.project });
  $('pane').replaceChildren(h('div', { class: 'view report' },
    h('h1', {}, groups.length ? `${groups.length} nhóm ghi chú trùng nội dung` : 'Không có ghi chú nào trùng nội dung'),
    groups.length > 0 && h('p', {}, 'Các ghi chú trong cùng nhóm có phần nội dung giống hệt nhau. Mở từng cái để quyết định giữ cái nào.'),
    groups.map((group, i) => [
      h('h2', {}, `Nhóm ${i + 1}`),
      h('ul', { class: 'sources' }, group.map((id) => h('li', {},
        h('button', { class: 'quiet note-link', onclick: () => openNote(id) }, id)))),
    ]),
  ));
}

async function syncProject() {
  await call('sync', { project: state.project });
  say('Đã cập nhật .memory/INDEX.md và AGENTS.md.', 'ok');
}

async function connectClaude(command, args) {
  const { file, added } = await call(command, args);
  say(added ? `Đã kết nối. Trailnote thêm một dòng vào ${file}.` : `Đã kết nối từ trước, ${file} không đổi.`, 'ok');
}

// ---------- wiring ----------

$('add-project').addEventListener('click', addProject);
$('forget').addEventListener('click', forgetProject);
$('sync').addEventListener('click', syncProject);
$('connect-claude').addEventListener('click', () => connectClaude('connect_claude', { project: state.project }));
$('new-note').addEventListener('click', showNewNote);
$('import-files').addEventListener('click', () => pickImport(false));
$('import-folder').addEventListener('click', () => pickImport(true));
$('find-dupes').addEventListener('click', showDuplicates);
$('open-template').addEventListener('click', () => openProject(TEMPLATE));
window.__TAURI__.event.listen('memory-changed', onMemoryChanged);

loadProjects();
