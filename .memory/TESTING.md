---
category: kiểm thử
---
# Testing

<!-- QA và dev viết. Đọc trước khi viết hoặc sửa test. -->

## Commands
- Toàn bộ test: `cargo test --workspace -j 1`. Máy này hết paging file nếu chạy song song (KNOWN_ISSUES ISSUE-001).
- Một test: `cargo test -p trailnote-cli mcp::tests::handshake_and_tool_list`
- Lint: `cargo clippy --workspace --all-targets -j 1`
- CI (`.github/workflows/ci.yml`): test `trailnote-core` và `trailnote-cli` trên Windows, macOS, Linux; build `trailnote-app` trên Windows.

## Layout
- Unit test: module `tests` ở cuối từng file trong `crates/*/src/`.
- Integration và E2E test: chưa có thư mục `tests/`. MCP được thử bằng cách gửi JSON-RPC vào `trailnote mcp` qua stdin.
- Fixtures, dữ liệu mẫu: thư mục tạm bằng `tempfile`.

## What To Test
- Mỗi thay đổi có logic: happy path, unhappy path, edge case.
- Mỗi lỗi đã sửa: một regression test, ghi tên test vào KNOWN_ISSUES.md.
- Acceptance criteria trong REQUIREMENTS.md là nguồn cho test nghiệp vụ.

## Rules
- Test kiểm tra hành vi, không kiểm tra chi tiết cài đặt.
- Test đỏ thì tìm nguyên nhân. Không sửa test cho xanh, không bỏ qua hay xoá test đỏ.
- Test không phụ thuộc thứ tự chạy, giờ hệ thống hay mạng ngoài.

## Test Cases
<!-- Test thủ công hoặc kịch bản E2E, mỗi kịch bản một mục:

### TC-001: Tên
- Liên quan: US-xxx, ISSUE-xxx
- Điều kiện trước:
- Các bước:
- Kết quả mong đợi:
-->

## Known Gaps
- Phần chưa có test: giao diện `trailnote-app`. Thử tay: chạy `target/debug/trailnote-app.exe` rồi bấm. Script click và chụp màn hình từng dùng không còn trên máy.
- Mới chỉ thử trên Windows 11.
