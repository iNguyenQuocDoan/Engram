# Engram

[English](README.md) | Tiếng Việt

Công cụ quản lý bộ nhớ cho AI agent (Claude Code, Codex, Cursor...), viết bằng Rust.

Mỗi project giữ bộ nhớ của mình trong thư mục `.memory/` dưới dạng file Markdown thường. Không có database: file `.md` là nguồn dữ liệu duy nhất. Có thể đọc, sửa, commit bằng git hay xóa bộ nhớ mà không cần Engram.

![Engram đang mở một ghi chú](docs/images/ghi-chu.png)

Có ba cách dùng: ứng dụng desktop `engram-app`, dòng lệnh `engram`, và MCP server (`engram mcp`) để agent gọi thẳng. Tất cả đọc ghi cùng các file, dùng chung danh sách dự án.

Hướng dẫn sử dụng từng bước: [docs/huong-dan.md](docs/huong-dan.md).

Viết cho Windows, macOS và Linux. Hiện mới chạy thử trên Windows 11.

## Ứng dụng desktop

```sh
cargo build --release -p engram-app
```

File chạy nằm ở `target/release/engram-app.exe` (Windows) hoặc `target/release/engram-app` (macOS, Linux). Đây là một file duy nhất, có thể chép đi đâu cũng được.

Yêu cầu khi build:

- Windows: WebView2, có sẵn trên Windows 10/11.
- macOS: Xcode Command Line Tools.
- Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev` (tên gói trên Debian/Ubuntu).

Trong app:

- **Thêm dự án…** chọn thư mục dự án. Engram tạo `.memory/` và thêm mục hướng dẫn vào `AGENTS.md`.
- **Nhập file** / **Nhập thư mục** chọn file `.md`, có thể gán phân loại và tag. Sau khi nhập, app báo rõ file nào đã nhập, file nào bị bỏ qua vì trùng nội dung hay trùng tên. File trùng tên có thể nhập lại dưới tên mới bằng một nút bấm.
- Bấm vào ghi chú để xem và sửa. `Ctrl+S` để lưu. Nếu file đã bị sửa ở nơi khác (bởi agent, editor khác) kể từ lúc mở, app không lưu đè mà cho mở bản trên ổ đĩa.
- Cột trái lọc theo phân loại và tag. Ô tìm kiếm tìm ghi chú chứa đủ mọi từ.
- **Tìm trùng lặp** liệt kê các ghi chú có nội dung giống nhau.
- **Mẫu cho dự án mới**: ghi chú ở đây được chép vào mỗi dự án mới thêm (dự án chưa có `.memory/`). Lần đầu có sẵn 8 file: `ARCHITECTURE` và `DECISIONS` (SA), `REQUIREMENTS` (BA), `TESTING` (QA), `CONVENTIONS` (quy ước riêng của dự án), `KNOWN_ISSUES` (lỗi đã gặp), `STATUS` (tiến độ), `RULES` (quy tắc làm việc của bạn, không chép vào dự án). Sửa, thêm, xoá tuỳ ý.
- **Kết nối Claude Code** thêm dòng `@AGENTS.md` vào `CLAUDE.md` của dự án đang mở. Nút **Kết nối RULES.md với Claude Code** trong phần mẫu thêm `RULES.md` vào `CLAUDE.md` của riêng bạn, dùng cho mọi dự án.
- App theo dõi `.memory/` của dự án đang mở. Khi agent hoặc editor khác thêm, sửa, xoá file, danh sách và `INDEX.md` tự cập nhật.

Muốn tạo bộ cài (`.msi`, `.dmg`, `.deb`...) thì cài Tauri CLI rồi build:

```sh
cargo install tauri-cli --version "^2"
cd crates/engram-app
cargo tauri build
```

## Dòng lệnh

Cần Rust 1.85 trở lên (edition 2024).

```sh
cargo install --path crates/engram-cli
```

Lệnh `engram` được cài vào `~/.cargo/bin`.

## Bắt đầu nhanh

```sh
cd my-project
engram init                                  # tạo .memory/, INDEX.md và thêm mục vào AGENTS.md
engram import ~/notes/auth.md                # nhập một file
engram import ~/notes/backend --category api # nhập cả thư mục, gán category
engram list
engram search token hết hạn
```

## Kết nối agent qua MCP

`engram mcp` chạy một MCP server qua stdio. Agent có 4 công cụ: `list_notes`, `search_notes`, `read_note`, `create_note`. Không có công cụ sửa hay xoá: ghi chú cũ không bị agent đổi qua đường này. Ghi chú có vẻ chứa thông tin đăng nhập (API key, token GitHub hay AWS, private key, mật khẩu nằm trong URL) bị từ chối, để nó không lọt vào file được commit.

Cần cài lệnh `engram` vào PATH trước (`cargo install --path crates/engram-cli`).

Plugin cho Claude Code nối MCP server ở mọi dự án. Nó kèm một skill dặn Claude khi nào đọc ghi chú và điều gì đáng lưu:

```
/plugin marketplace add iNguyenQuocDoan/Engram
/plugin install engram@inguyenquocdoan
```

Nếu chỉ cần MCP, chạy trong thư mục dự án:

```sh
claude mcp add engram -- engram mcp
```

Hoặc dùng chung cho cả nhóm bằng file `.mcp.json` ở gốc dự án (Cursor dùng cùng dạng này trong `.cursor/mcp.json`):

```json
{
  "mcpServers": {
    "engram": { "command": "engram", "args": ["mcp"] }
  }
}
```

Codex, trong `~/.codex/config.toml`:

```toml
[mcp_servers.engram]
command = "engram"
args = ["mcp"]
```

Server tìm dự án từ thư mục mà agent khởi động nó. Nếu agent khởi động ở chỗ khác, chỉ rõ bằng `engram mcp --root /đường/dẫn/dự-án`.

## Sau khi `init`, project có gì

```
my-project/
  AGENTS.md          mục "Project memory" nằm giữa <!-- engram:start --> và <!-- engram:end -->
  .memory/
    INDEX.md         danh sách mọi ghi chú, nhóm theo category (engram tự tạo lại)
    auth.md
    backend/db.md
```

`AGENTS.md` hướng dẫn agent đọc `INDEX.md` trước, rồi chỉ mở những ghi chú liên quan đến việc đang làm, không nạp cả thư mục. Agent được tự cập nhật `STATUS.md` và `KNOWN_ISSUES.md`, còn ghi chú khác phải hỏi trước khi sửa. Phần nằm ngoài hai dấu đánh dấu là của bạn, Engram không động vào. Nếu `AGENTS.md` chưa có thì Engram tạo mới.

## Các lệnh

| Lệnh | Việc làm |
|------|----------|
| `engram init [PATH] [--name N]` | Tạo `.memory/`, ghi `INDEX.md`, thêm mục vào `AGENTS.md`, đăng ký workspace. Chạy lại không sao. |
| `engram workspace list` | Liệt kê các workspace đã đăng ký. `(missing)` nghĩa là thư mục không còn. |
| `engram workspace remove N` | Bỏ đăng ký. File trong project giữ nguyên. |
| `engram import PATH... [--category C] [--tag T]... [--keep-both]` | Nhập file `.md` hoặc mọi file `.md` trong thư mục. |
| `engram list [--category C] [--tag T]` | Liệt kê ghi chú. |
| `engram show NOTE` | In nội dung ghi chú. |
| `engram edit NOTE` | Mở ghi chú bằng `$VISUAL` hoặc `$EDITOR`. Nếu không đặt thì dùng `notepad` trên Windows, `vi` trên hệ khác. |
| `engram search WORD... [--category C]` | Tìm ghi chú chứa đủ mọi từ (không phân biệt hoa thường), in các dòng khớp. |
| `engram tag NOTE [--category C \| --clear-category] [--add T]... [--remove T]...` | Đổi category và tag. |
| `engram dupes` | Liệt kê các ghi chú trong `.memory/` có nội dung giống nhau. |
| `engram sync` | Tạo lại `INDEX.md` và mục trong `AGENTS.md`. Chạy sau khi sửa file bằng tay. |
| `engram connect claude [--global]` | Thêm `@AGENTS.md` vào `CLAUDE.md` của dự án. Có `--global` thì thêm `RULES.md` của mẫu vào `CLAUDE.md` của riêng bạn. Chạy lại không sao. |
| `engram mcp [--root PATH]` | Chạy MCP server qua stdio cho agent. |

`NOTE` là đường dẫn bên trong `.memory/`, có hoặc không có đuôi `.md`: `auth`, `backend/db.md`, `.memory/backend/db.md` đều được.

Mặc định engram tìm workspace từ thư mục hiện tại đi lên. Có thể dùng `-w NAME` để chọn workspace đã đăng ký từ bất kỳ đâu, hoặc `-w @template` để làm việc với mẫu:

```sh
engram -w my-project search postgres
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

engram chỉ đọc và ghi hai khóa `category` và `tags`. Mọi dòng frontmatter khác được giữ nguyên. Tag dạng danh sách nhiều dòng (`tags:` rồi `- a`) cũng đọc được. Khi ghi lại, engram đổi sang dạng `[a, b]`.

Category và tag không được chứa `, [ ] { } : # " '` và không được bắt đầu bằng ký tự đặc biệt của YAML. Nhờ vậy frontmatter luôn còn là YAML hợp lệ.

## Cấu hình

Danh sách workspace là file `workspaces.tsv` nằm trong:

- Windows: `%APPDATA%\engram\`
- macOS: `~/Library/Application Support/engram/`
- Linux: `$XDG_CONFIG_HOME/engram/` hoặc `~/.config/engram/`

Mẫu cho dự án mới nằm trong thư mục con `template/.memory/` ở cùng chỗ. Đặt biến `ENGRAM_HOME` để dùng thư mục khác.

Muốn dùng VS Code để sửa trên Windows: `$env:EDITOR = "code.cmd --wait"`.

## Cấu trúc mã nguồn

```
crates/
  engram-core/   thư viện: Workspace, import, search, phân loại, registry, AGENTS.md
    src/workspace.rs    thao tác trên .memory/
    src/frontmatter.rs  đọc/ghi category và tags
    src/agents.rs       mục engram trong AGENTS.md
    src/registry.rs     danh sách workspace, mẫu cho dự án mới
    src/claude.rs       thêm import vào CLAUDE.md
    src/secrets.rs      nhận ra token, key, mật khẩu trước khi lưu
  engram-cli/    binary `engram`, chỉ phân tích tham số rồi gọi engram-core
    src/mcp.rs   MCP server (JSON-RPC qua stdio, không dùng SDK)
  engram-app/    ứng dụng Tauri 2
    src/main.rs  các lệnh Tauri, mỗi lệnh gọi thẳng một hàm của engram-core
    ui/          HTML, CSS, JS thuần, không cần Node hay bundler
plugins/engram/  plugin Claude Code: MCP server và skill project-memory
```

Toàn bộ logic nằm ở `engram-core`. CLI, MCP server và app chỉ là lớp mỏng gọi cùng các hàm `Workspace::docs`, `read`, `create`, `save`, `import`, `search`, `classify`, `duplicates`, `sync`. Vì mỗi lần gọi đều đọc thẳng từ thư mục, không có cache nào bị lệch khi người dùng hoặc agent sửa file bên ngoài.

## Chạy test

```sh
cargo test
```

## Giới hạn hiện tại

- Mỗi lệnh đọc lại toàn bộ `.memory/`. Với vài nghìn ghi chú vẫn nhanh. Nếu lớn hơn nhiều thì cần thêm index.
- Tìm kiếm là so khớp chuỗi con, chưa xếp hạng theo độ liên quan.
- Tiêu đề lấy từ dòng `# ` đầu tiên của thân file, nếu không có thì lấy tên file.

## Giấy phép

MIT hoặc Apache-2.0, tuỳ bạn chọn. Xem [LICENSE-MIT](LICENSE-MIT) và [LICENSE-APACHE](LICENSE-APACHE).
