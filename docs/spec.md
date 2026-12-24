# Đặc tả Trailnote

Trạng thái: đã duyệt ngày 2026-12-21. Giai đoạn 1 đã code trên branch `feat/phase-1`, chưa merge.

Trailnote giữ ghi chú dài hạn cho AI agent dưới dạng file Markdown trong `.memory/` của từng dự án. Tài liệu này ghi những gì sẽ thêm vào bản 0.1.0, theo thứ tự làm.

## Nguyên tắc

- File Markdown trong repo là nguồn duy nhất. Không database.
- Không âm thầm ghi đè hay xoá ghi chú. Không động vào chữ người dùng tự viết trong `AGENTS.md` và `CLAUDE.md`.
- Không gọi AI hay dịch vụ ngoài, không vector database.
- Dự án và mẫu đang có vẫn chạy được mà không phải sửa gì.
- Dùng lại code có sẵn trong `trailnote-core`. Không thêm lớp trừu tượng cho nhu cầu chưa có.

## Đã có trong 0.1.0

- `INDEX.md` tự sinh, mục Trailnote trong `AGENTS.md` nằm giữa hai dòng đánh dấu.
- Nhập file và thư mục không ghi đè, tìm ghi chú trùng y hệt.
- Phân loại, tag, tìm kiếm. Frontmatter giữ nguyên các khoá Trailnote không biết.
- Một mẫu cho dự án mới, sửa được. Mẫu gốc trong code có 6 ghi chú.
- App desktop, CLI, MCP server (`list_notes`, `search_notes`, `read_note`, `create_note`).

## Không làm

- Tự phát hiện hướng dẫn mâu thuẫn nhau về ý nghĩa. Việc này cần AI hoặc người đọc.
- Mỗi loại dự án một bộ mẫu riêng.
- Số phiên bản cho từng ghi chú. Git đã lưu lịch sử.
- Tài khoản, đồng bộ đám mây, tự cập nhật app.

## Bộ ghi chú

Lõi, chép vào mọi dự án mới:

| File | Nội dung |
|---|---|
| `REQUIREMENTS.md` | Tổng quan, phạm vi, luật nghiệp vụ |
| `ARCHITECTURE.md` | Thành phần, ranh giới module, luồng dữ liệu |
| `CONVENTIONS.md` | Quy ước riêng của dự án, quy trình Git |
| `DECISIONS.md` | Các ADR |
| `TESTING.md` | Lệnh test, kịch bản test |
| `KNOWN_ISSUES.md` | Lỗi đã gặp, bài học, nợ kỹ thuật |
| `STATUS.md` | Việc đang làm, việc sắp làm, lộ trình |

Module tuỳ chọn, có từ giai đoạn 3: `API.md`, `DATA.md`, `SECURITY.md`, `DEPLOYMENT.md`.

`RULES.md` là quy tắc làm việc chung của người dùng. File này không thuộc dự án nào và không được chép vào dự án.

Ghi chú mẫu chỉ có khung và hướng dẫn đặt trong `<!-- -->`. Không có nội dung bịa.

## Giai đoạn 1: bỏ việc phải làm tay

### 1.1 Quy tắc chung chỉ có một bản gốc

- Bản gốc nằm ở `template/.memory/RULES.md` trong thư mục cấu hình Trailnote, sửa được trong app như hiện nay.
- Thêm dự án mới thì chép mọi ghi chú của mẫu, trừ `RULES.md`.
- Dự án đã có sẵn một bản `RULES.md` thì giữ nguyên bản đó.
- `RULES.md` chỉ có trên máy người dùng, không nằm trong repo. Luật mà cả nhóm phải theo thì ghi ở `CONVENTIONS.md`.

### 1.2 Mẫu gốc trong code

- Thêm `STATUS.md` và `RULES.md`. Mẫu gốc thành 8 file.
- `CONVENTIONS.md` chỉ giữ phần riêng của dự án. Các luật chung chuyển sang `RULES.md`.
- Repo Trailnote công khai, nên `RULES.md` trong code không chứa sở thích cá nhân.
- Người đã có mẫu thì mẫu không bị thay đổi.

### 1.3 Kết nối Claude Code

Claude Code bỏ qua `AGENTS.md` khi dự án có `CLAUDE.md`, và các bản trước 2.1.277 không bao giờ đọc. Thêm lệnh `trailnote connect claude` và nút tương ứng trong app:

- Trong dự án: thêm dòng `@AGENTS.md` và `@.memory/INDEX.md` vào `CLAUDE.md`, tạo file nếu chưa có. Mục lục vào luôn vì khi chỉ có lời dặn đọc nó trước, Haiku trả lời mà không tra 3/6 lần; có mục lục trong ngữ cảnh thì 8/8 lần mở đúng ghi chú (ISSUE-004).
- Với `--global`: thêm dòng trỏ tới `RULES.md` vào `~/.claude/CLAUDE.md`.
- Dòng nào đã có thì không thêm lần nữa. Phần chữ còn lại giữ nguyên.
- Chỉ chạy khi người dùng bấm hoặc gõ lệnh. `init` và `sync` không sửa `CLAUDE.md`.
- `CLAUDE.md` của dự án không chứa đường dẫn trên máy người dùng, vì file đó thường được commit.

Đường dẫn có dấu cách (như `Application Support` trên macOS) phải viết `\ ` trước mỗi dấu cách, dùng `/` cả trên Windows.

### 1.4 Quyền sửa ghi chú

Tách bộ nhớ vận hành khỏi tài liệu định hướng dự án. Mục Trailnote trong `AGENTS.md` và phần Documentation của `RULES.md` cùng ghi một luật:

| Ghi chú | Agent được làm gì |
|---|---|
| `STATUS.md`, `KNOWN_ISSUES.md`, hoặc ghi chú cùng vai trò nhưng khác tên | Tự cập nhật trong phạm vi việc đã duyệt, chỉ ghi điều đã xác minh |
| `REQUIREMENTS.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `RULES.md`, `AGENTS.md` | Đề xuất, được đồng ý mới sửa |
| Ghi chú khác đã có | Như trên. Đổi tên và xoá cũng phải hỏi |
| Ghi chú mới | Được tạo cho kiến thức đã xác minh, không được thay đổi yêu cầu, kiến trúc hay quyết định |
| `INDEX.md` | Không sửa, Trailnote tự sinh |

Đây là lời dặn agent, không phải khoá file. MCP không có thêm công cụ sửa hay xoá. Agent sửa hai file vận hành như file bình thường.

### 1.5 Sửa lỗi

`trailnote -w @template sync` tạo ra một `AGENTS.md` thừa trong thư mục mẫu. Với mẫu, `sync` chỉ được viết `INDEX.md`.

### 1.6 CI

GitHub Actions chạy test của `trailnote-core` và `trailnote-cli` trên Windows, macOS, Linux. App chỉ build trên Windows.

### Xong khi

- [x] Thêm dự án mới: có đủ 7 ghi chú lõi, không có `RULES.md`.
- [x] Thêm lại dự án cũ dùng tên ghi chú khác (`kien-truc.md`, `quy-uoc.md`...): không ghi chú nào đổi, không có ghi chú mới.
- [x] Mẫu có sẵn của người dùng giữ nguyên từng byte, trừ `INDEX.md`.
- [x] `connect claude` chạy hai lần chỉ có một dòng `@AGENTS.md` và một dòng `@.memory/INDEX.md`; chữ có sẵn trong `CLAUDE.md` không đổi. Bản `--global` cũng vậy.
- [x] Một phiên Claude Code mới trong dự án thử đọc được cả `RULES.md` và mục Trailnote.
- [x] `sync` trên mẫu không tạo `AGENTS.md`.
- [ ] CI qua trên cả ba hệ điều hành.
- [x] `docs/huong-dan.md`, `README.md`, `README.vi.md` khớp với hành vi mới.

## Giai đoạn 2: biết ghi chú nào còn đúng

### 2.1 Metadata

Hai khoá frontmatter mới, đều không bắt buộc:

```markdown
---
category: kiến trúc
tags: [db]
status: outdated
last_verified: 2026-12-21
---
```

- `status`: `draft`, `active`, `outdated`, `deprecated`, `archived`. Không ghi thì hiểu là `active`.
  - `outdated`: nội dung có thể đã sai, cần xem lại.
  - `deprecated`: đã có thứ khác thay thế, không dùng cho việc mới.
  - `archived`: chỉ giữ để tra cứu.
- `last_verified`: ngày gần nhất có người đối chiếu nội dung với thực tế, dạng `YYYY-MM-DD`.
- `INDEX.md` ghi `status` cạnh ghi chú không phải `active`, để agent biết trước khi mở. Ghi chú `archived` xếp cuối.
- Trailnote không tự đổi `status`.

### 2.2 Lệnh `trailnote check`

Chỉ báo, không sửa. Có lỗi thì trả mã thoát khác 0. App hiện cùng danh sách. Kiểm tra:

- Link tới file không tồn tại, chỉ với link tương đối trong ghi chú.
- `status` hoặc `last_verified` sai giá trị.
- Hai ADR trùng số trong `DECISIONS.md`.
- `Superseded by ADR-xxx` trỏ tới ADR không tồn tại.

Bỏ qua chữ trong khối code và trong `<!-- -->`, vì khung mẫu có ví dụ ở đó. Ghi chú trùng nội dung vẫn dùng `trailnote dupes`.

### Xong khi

- [ ] Mỗi loại lỗi có một test bắt được và một test không báo nhầm.
- [ ] Mẫu gốc và ghi chú không có frontmatter: `check` không báo gì.
- [ ] Đổi phân loại hoặc tag không làm mất `status`, `last_verified`.
- [ ] Sửa được hai khoá này trong app và CLI. `list_notes` của MCP trả về `status`.

## Giai đoạn 3: module và profile

- Module là một file `.md` trong `modules/` của thư mục cấu hình. Người dùng thêm file vào đó là có module mới.
- Profile là một file trong `profiles/`, mỗi dòng một tên module. Nhân bản profile là chép file.
- Lần đầu dùng, Trailnote tạo 4 module và các profile sau:

| Profile | Module |
|---|---|
| `backend`, `fullstack`, `monorepo` | API, DATA, SECURITY, DEPLOYMENT |
| `frontend` | API, DEPLOYMENT |
| `app` (mobile, desktop, CLI) | DATA, DEPLOYMENT |
| `library` (SDK, framework) | API |
| `game` | DATA |
| `infra` | SECURITY, DEPLOYMENT |
| `data` (AI/ML) | DATA, SECURITY |

- Thêm dự án: app hiện ô chọn profile và danh sách module để bật tắt. CLI dùng `trailnote init --profile backend`. Không chọn gì thì chỉ có bộ lõi.
- Dự án đã có: `trailnote module add API`, hoặc nút trong app. File cùng tên đã tồn tại thì báo và giữ nguyên.

### Xong khi

- [ ] Không chọn profile: kết quả giống hệt giai đoạn 1.
- [ ] Profile trỏ tới module không tồn tại: báo tên module thiếu và không tạo gì trong dự án.
- [ ] Thêm module vào dự án có file cùng tên: file cũ không đổi.
- [ ] Tên module không thể trỏ ra ngoài thư mục `modules/`.

## Giai đoạn 4: chỉ làm khi cần

- Nhập, xuất profile. Làm khi có người muốn chia sẻ profile. Trước đó, chép file là đủ.
- Nâng cấp mẫu cho dự án đã thêm. Làm khi mẫu đổi mà nhiều dự án cần theo. Khi đó Trailnote chỉ hiện khác biệt, người dùng quyết định từng file.

## Tính năng nằm ở đâu

| Tính năng | App | CLI | MCP |
|---|---|---|---|
| Kết nối Claude Code | Có | `connect claude` | Không |
| Sửa `status`, `last_verified` | Có | `tag` | Không |
| Xem `status` | Có | `list` | `list_notes` |
| Kiểm tra ghi chú | Có | `check` | Không |
| Module, profile | Có | `init --profile`, `module add` | Không |

Logic nằm ở `trailnote-core`. App, CLI và MCP chỉ gọi vào.

## Sau giai đoạn 1

Bộ cài kèm lệnh `trailnote`, để dùng được MCP mà không phải tự build. Đã duyệt, chưa làm.
