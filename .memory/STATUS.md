---
category: tiến độ
---
# Status

<!-- Việc đang tới đâu. Sửa thẳng file này mỗi khi trạng thái đổi, không giữ lịch sử ở đây. Luật nghiệp vụ ghi ở REQUIREMENTS.md, lý do ghi ở DECISIONS.md. -->

- Cập nhật lần cuối: 2026-12-24

## In Progress
| Việc | Trạng thái | Đang chờ gì | Bước tiếp theo |
|------|------------|-------------|----------------|
| SEO: metadata crate, GitHub Release, đăng danh sách MCP | Tạm dừng | Quyết định có đổi tên không: tên Engram đã có sản phẩm thương mại `get-engram/engram` cùng mảng (trong danh mục connector của Claude), crate `engram` trên crates.io đã bị lấy | Chủ repo chọn tên |

## Next
- Việc sẽ làm sau, theo thứ tự ưu tiên:

## Done
- Việc đã xong, kèm ngày và link:
- 2026-12-23: annotation cho 4 tool MCP (`list_notes`, `search_notes`, `read_note` chỉ đọc; `create_note` ghi nhưng không ghi đè). Đã push `main` (`5e3143f`).
- 2026-12-23: license `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `license.workspace` trong 3 crate). Đã push `main` (`0c56e07`).
- 2026-12-24: CONVENTIONS.md và TESTING.md điền theo cấu hình chủ repo xác nhận.
- 2026-12-24: MCP `engram` cho Claude Code ở repo này, scope local (`~/.claude.json`), chạy `~/.cargo/bin/engram.exe mcp --root D:/Project-Port/agent-memory`. Cài lại bằng `cargo install --locked --path crates/engram-cli -j 1` khi đổi code MCP.
- 2026-12-24: `create_note` qua MCP từ chối nội dung giống token, key, JWT, private key, mật khẩu trong URL (`crates/engram-core/src/secrets.rs`). Commit `0d6eac0`.
- 2026-12-24: plugin Claude Code ở `plugins/engram/` (MCP + skill `project-memory`), repo là marketplace `inguyenquocdoan`. Đã thử bằng `claude -p --plugin-dir` trong dự án tạm: gọi được `list_notes` và `read_note`. Commit `3b52ccc`.
- 2026-12-24: giai đoạn 1 (`docs/spec.md`) merge vào `main` (`a31aea3`) và push cùng các commit trên. 50 test qua.
