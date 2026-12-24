---
category: tiến độ
---
# Status

<!-- Việc đang tới đâu. Sửa thẳng file này mỗi khi trạng thái đổi, không giữ lịch sử ở đây. Luật nghiệp vụ ghi ở REQUIREMENTS.md, lý do ghi ở DECISIONS.md. -->

- Cập nhật lần cuối: 2026-12-24

## In Progress
| Việc | Trạng thái | Đang chờ gì | Bước tiếp theo |
|------|------------|-------------|----------------|
| Cài thử `.mcpb` trong Claude Desktop | Đang làm | Chủ repo cài file trong app | Kiểm tra log và gọi tool trong Claude Desktop |
| Đăng lên awesome-mcp-servers | Tạm dừng | Danh sách chỉ nhận server đã có trang trên Glama; chủ repo thêm repo trên glama.ai | Soạn dòng mục "Knowledge & Memory", chủ repo duyệt rồi mới mở PR |

## Next
- Việc sẽ làm sau, theo thứ tự ưu tiên:

## Done
- Việc đã xong, kèm ngày và link:
- 2026-12-23: annotation cho 4 tool MCP (`list_notes`, `search_notes`, `read_note` chỉ đọc; `create_note` ghi nhưng không ghi đè). Đã push `main` (`5e3143f`).
- 2026-12-23: license `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `license.workspace` trong 3 crate). Đã push `main` (`0c56e07`).
- 2026-12-24: CONVENTIONS.md và TESTING.md điền theo cấu hình chủ repo xác nhận.
- 2026-12-24: MCP `trailnote` cho Claude Code ở repo này, scope local (`~/.claude.json`), chạy `~/.cargo/bin/trailnote.exe mcp --root D:/Project-Port/agent-memory`. Cài lại bằng `cargo install --locked --path crates/trailnote-cli -j 1` khi đổi code MCP.
- 2026-12-24: `create_note` qua MCP từ chối nội dung giống token, key, JWT, private key, mật khẩu trong URL (`crates/trailnote-core/src/secrets.rs`). Commit `0d6eac0`.
- 2026-12-24: plugin Claude Code ở `plugins/trailnote/` (MCP + skill `project-memory`), repo là marketplace `inguyenquocdoan`. Đã thử bằng `claude -p --plugin-dir` trong dự án tạm: gọi được `list_notes` và `read_note`. Commit `3b52ccc`.
- 2026-12-24: giai đoạn 1 (`docs/spec.md`) merge vào `main` (`a31aea3`) và push cùng các commit trên. 50 test qua.
- 2026-12-24: đổi tên Engram thành Trailnote (commit `1e02d8a`), repo GitHub thành iNguyenQuocDoan/Trailnote (link cũ tự chuyển hướng), mô tả mới, 18 topic. CI xanh cả Windows, Ubuntu, macOS.
- 2026-12-24: release v0.1.0 (https://github.com/iNguyenQuocDoan/Trailnote/releases/tag/v0.1.0): `trailnote-0.1.0-windows-x64.zip` gồm `trailnote.exe`, `trailnote-app.exe`, license, README; `SHA256SUMS.txt` (LF, `sha256sum -c` qua).
- 2026-12-24: extension Claude Desktop `trailnote-0.1.0-windows-x64.mcpb` (manifest ở `mcpb/manifest.json`, đóng gói bằng `npx @anthropic-ai/mcpb pack mcpb <file>` sau khi chép `target/release/trailnote.exe` vào `mcpb/server/`), đã đưa lên release v0.1.0. Đã thử chạy lệnh trong manifest sau khi giải nén. Chưa cài thử trong Claude Desktop. `server.json` qua `mcp-publisher validate`.
- 2026-12-24: đăng `io.github.iNguyenQuocDoan/trailnote` 0.1.0 lên MCP Registry (`mcp-publisher login github` rồi `publish`). API `registry.modelcontextprotocol.io/v0/servers?search=trailnote` trả về bản này, `status: active`. Bản mới thì sửa `version`, link `.mcpb` và `fileSha256` trong `server.json` rồi `publish` lại.
- 2026-12-24: README (cả hai bản) có mục "Why not just CLAUDE.md?", so sánh thêm với basic-memory. Chụp lại `docs/images/ghi-chu.png` bằng app thật (tiêu đề Trailnote, dự án mẫu `shop-api` trong `TRAILNOTE_HOME` riêng).
- 2026-12-24: thử plugin từ marketplace GitHub: cài được, MCP kết nối, skill nạp; agent không chắc tra ghi chú (ISSUE-004). Đã sửa: `connect claude` import thêm `@.memory/INDEX.md`, Haiku đúng 4/4. Đã gỡ plugin và marketplace sau khi thử.

