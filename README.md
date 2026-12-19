# amem

Công cụ quản lý bộ nhớ cho AI agent (Claude Code, Codex, Cursor...), viết bằng Rust.

Mỗi project giữ bộ nhớ của mình trong thư mục `.memory/` dưới dạng file Markdown thường. Không có database: file `.md` là nguồn dữ liệu duy nhất. Có thể đọc, sửa, commit bằng git hay xóa bộ nhớ mà không cần amem.

Chạy trên Windows, macOS và Linux.

Có hai cách dùng: ứng dụng desktop `amem-app` và dòng lệnh `amem`. Cả hai đọc ghi cùng các file, dùng chung danh sách dự án.

## Ứng dụng desktop

```sh
cargo build --release -p amem-app
```

File chạy nằm ở `target/release/amem-app.exe` (Windows) hoặc `target/release/amem-app` (macOS, Linux). Đây là một file duy nhất, có thể chép đi đâu cũng được.

Yêu cầu khi build:

- Windows: WebView2, có sẵn trên Windows 10/11.
- macOS: Xcode Command Line Tools.
- Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev` (tên gói trên Debian/Ubuntu).

Trong app:

- **Thêm dự án…** chọn thư mục dự án. amem tạo `.memory/` và thêm mục hướng dẫn vào `AGENTS.md`.
- **Nhập file** / **Nhập thư mục** chọn file `.md`, có thể gán phân loại và tag. Sau khi nhập, app báo rõ file nào đã nhập, file nào bị bỏ qua vì trùng nội dung hay trùng tên. File trùng tên có thể nhập lại dưới tên mới bằng một nút bấm.
- Bấm vào ghi chú để xem và sửa. `Ctrl+S` để lưu. Nếu file đã bị sửa ở nơi khác (bởi agent, editor khác) kể từ lúc mở, app không lưu đè mà cho mở bản trên ổ đĩa.
- Cột trái lọc theo phân loại và tag. Ô tìm kiếm tìm ghi chú chứa đủ mọi từ.
- **Tìm trùng lặp** liệt kê các ghi chú có nội dung giống nhau.

Muốn tạo bộ cài (`.msi`, `.dmg`, `.deb`...) thì cài Tauri CLI rồi build:

```sh
cargo install tauri-cli --version "^2"
cd crates/amem-app
cargo tauri build
```

## Dòng lệnh

Cần Rust 1.85 trở lên (edition 2024).

```sh
cargo install --path crates/amem-cli
```

Lệnh `amem` được cài vào `~/.cargo/bin`.

## Bắt đầu nhanh

```sh
cd my-project
amem init                                  # tạo .memory/, INDEX.md và thêm mục vào AGENTS.md
amem import ~/notes/auth.md                # nhập một file
amem import ~/notes/backend --category api # nhập cả thư mục, gán category
amem list
amem search token hết hạn
```

## Sau khi `init`, project có gì

```
my-project/
  AGENTS.md          mục "Project memory" nằm giữa <!-- amem:start --> và <!-- amem:end -->
  .memory/
    INDEX.md         danh sách mọi ghi chú, nhóm theo category (amem tự tạo lại)
    auth.md
    backend/db.md
```

`AGENTS.md` hướng dẫn agent đọc `INDEX.md` trước, rồi chỉ mở những ghi chú liên quan đến việc đang làm, không nạp cả thư mục. Phần nằm ngoài hai dấu đánh dấu là của bạn, amem không động vào. Nếu `AGENTS.md` chưa có thì amem tạo mới.

## Các lệnh

| Lệnh | Việc làm |
|------|----------|
| `amem init [PATH] [--name N]` | Tạo `.memory/`, ghi `INDEX.md`, thêm mục vào `AGENTS.md`, đăng ký workspace. Chạy lại không sao. |
| `amem workspace list` | Liệt kê các workspace đã đăng ký. `(missing)` nghĩa là thư mục không còn. |
| `amem workspace remove N` | Bỏ đăng ký. File trong project giữ nguyên. |
| `amem import PATH... [--category C] [--tag T]... [--keep-both]` | Nhập file `.md` hoặc mọi file `.md` trong thư mục. |
| `amem list [--category C] [--tag T]` | Liệt kê ghi chú. |
| `amem show NOTE` | In nội dung ghi chú. |
| `amem edit NOTE` | Mở ghi chú bằng `$VISUAL` hoặc `$EDITOR`. Nếu không đặt thì dùng `notepad` trên Windows, `vi` trên hệ khác. |
| `amem search WORD... [--category C]` | Tìm ghi chú chứa đủ mọi từ (không phân biệt hoa thường), in các dòng khớp. |
| `amem tag NOTE [--category C \| --clear-category] [--add T]... [--remove T]...` | Đổi category và tag. |
| `amem dupes` | Liệt kê các ghi chú trong `.memory/` có nội dung giống nhau. |
| `amem sync` | Tạo lại `INDEX.md` và mục trong `AGENTS.md`. Chạy sau khi sửa file bằng tay. |

`NOTE` là đường dẫn bên trong `.memory/`, có hoặc không có đuôi `.md`: `auth`, `backend/db.md`, `.memory/backend/db.md` đều được.

Mặc định amem tìm workspace từ thư mục hiện tại đi lên. Có thể dùng `-w NAME` để chọn workspace đã đăng ký từ bất kỳ đâu:

```sh
amem -w my-project search postgres
```

## Nhập file và chống ghi đè

`import` không bao giờ ghi đè một ghi chú đã có:

- **duplicate**: nội dung đã có trong bộ nhớ (so phần thân, bỏ qua frontmatter và khác biệt CRLF/LF). File bị bỏ qua.
- **conflict**: trùng tên với ghi chú đã có nhưng nội dung khác. File bị bỏ qua, ghi chú cũ giữ nguyên. Thêm `--keep-both` để nhập file đó dưới tên mới (`note-2.md`, `note-3.md`...).

Khi nhập thư mục, cấu trúc thư mục con được giữ nguyên. Các thư mục ẩn (`.git`, `.memory`...), `node_modules` và `target` bị bỏ qua. Nếu có một nguồn không hợp lệ (không phải `.md`, không đọc được dạng UTF-8) thì cả lần nhập dừng trước khi ghi bất kỳ file nào.

Không có `--category` hay `--tag` thì file được chép nguyên từng byte.

## Phân loại

Category và tag nằm trong frontmatter YAML của chính file:

```markdown
---
category: decisions
tags: [db, postgres]
---
# Chọn Postgres
...
```

amem chỉ đọc và ghi hai khóa `category` và `tags`. Mọi dòng frontmatter khác được giữ nguyên. Tag dạng danh sách nhiều dòng (`tags:` rồi `- a`) cũng đọc được. Khi ghi lại, amem đổi sang dạng `[a, b]`.

Category và tag không được chứa `, [ ] { } : # " '` và không được bắt đầu bằng ký tự đặc biệt của YAML. Nhờ vậy frontmatter luôn còn là YAML hợp lệ.

## Cấu hình

Danh sách workspace là file `workspaces.tsv` nằm trong:

- Windows: `%APPDATA%\amem\`
- macOS: `~/Library/Application Support/amem/`
- Linux: `$XDG_CONFIG_HOME/amem/` hoặc `~/.config/amem/`

Đặt biến `AMEM_HOME` để dùng thư mục khác.

Muốn dùng VS Code để sửa trên Windows: `$env:EDITOR = "code.cmd --wait"`.

## Cấu trúc mã nguồn

```
crates/
  amem-core/   thư viện: Workspace, import, search, phân loại, registry, AGENTS.md
    src/workspace.rs    thao tác trên .memory/
    src/frontmatter.rs  đọc/ghi category và tags
    src/agents.rs       mục amem trong AGENTS.md
    src/registry.rs     danh sách workspace
  amem-cli/    binary `amem`, chỉ phân tích tham số rồi gọi amem-core
  amem-app/    ứng dụng Tauri 2
    src/main.rs  các lệnh Tauri, mỗi lệnh gọi thẳng một hàm của amem-core
    ui/          HTML, CSS, JS thuần, không cần Node hay bundler
```

Toàn bộ logic nằm ở `amem-core`. CLI và app chỉ là lớp mỏng. Một MCP server sau này cũng chỉ cần thêm một crate mới phụ thuộc vào `amem-core` và gọi cùng các hàm `Workspace::docs`, `read`, `create`, `save`, `import`, `search`, `classify`, `duplicates`, `sync`. Vì mỗi lần gọi đều đọc thẳng từ thư mục, không có cache nào bị lệch khi người dùng hoặc agent sửa file bên ngoài.

## Chạy test

```sh
cargo test
```

## Giới hạn hiện tại

- Mỗi lệnh đọc lại toàn bộ `.memory/`. Với vài nghìn ghi chú vẫn nhanh. Nếu lớn hơn nhiều thì cần thêm index.
- Tìm kiếm là so khớp chuỗi con, chưa xếp hạng theo độ liên quan.
- Tiêu đề lấy từ dòng `# ` đầu tiên của thân file, nếu không có thì lấy tên file.
