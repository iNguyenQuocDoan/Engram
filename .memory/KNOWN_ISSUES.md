---
category: lỗi đã gặp
---
# Known Issues

<!-- Ghi lỗi khó hoặc dễ tái diễn, để không phải dò lại lần nữa. Chỉ ghi nguyên nhân đã xác minh. Chưa rõ thì để Status: Open và ghi rõ đâu là giả thuyết. Chép khung dưới đây:

## ISSUE-001: Tên lỗi

- Date:
- Status: Open / Resolved / Reopened
- Severity:
- Affected: thành phần, phiên bản

### Problem
Triệu chứng, kèm thông báo lỗi nguyên văn.

### Steps to Reproduce
Các bước tái hiện.

### Expected / Actual
Kết quả mong đợi và kết quả thực tế.

### Root Cause
Nguyên nhân đã xác minh.

### Fix
Cách sửa và chỗ sửa.

### Prevention
Regression test hoặc kiểm tra nào chặn lỗi này quay lại.

### Links
Commit, pull request, log.
-->

## ISSUE-001: cargo hết bộ nhớ ảo khi build trailnote-app (trước là engram-app)

- Date: 2026-12-23
- Status: Resolved (có cách tránh)
- Severity: thấp, chỉ ảnh hưởng máy dev
- Affected: `cargo test --workspace` và `cargo clippy --workspace` trên Windows, crate `trailnote-app` (Tauri)

### Problem
Build song song làm rustc không mmap được file `.rlib` lớn:

```
failed to mmap file '...\libtauri-....rlib': The paging file is too small for this operation to complete. (os error 1455)
```

### Steps to Reproduce
Chạy `cargo test --workspace` hoặc `cargo clippy --workspace --all-targets` với số job mặc định trên máy này.

### Expected / Actual
Mong đợi build xong. Thực tế `engram-app` (tên cũ) báo `error[E0786]: found invalid metadata files`, các crate khác vẫn build được.

### Root Cause
Windows hết paging file khi nhiều rustc chạy cùng lúc, theo đúng thông báo lỗi. Không phải lỗi code.

### Fix
Chạy với một job: `cargo test --workspace -j 1`, `cargo clippy --workspace --all-targets -j 1`. Cả hai đều qua. Cách khác là tăng paging file của Windows (chưa thử).

### Prevention
Không có. Đây là giới hạn của máy.

## ISSUE-002: cargo không thay được file exe khi MCP đang chạy

- Date: 2026-12-24
- Status: Resolved (có cách tránh)
- Severity: thấp, chỉ ảnh hưởng máy dev
- Affected: `cargo install --path crates/trailnote-cli` (trước là `crates/engram-cli`), `cargo build --release` trên Windows

### Problem
```
error: failed to remove file `D:\Project-Port\agent-memory\target\release\engram.exe`
Caused by:
  Access is denied. (os error 5)
```

### Root Cause
Một phiên Claude Code khác chạy MCP thẳng từ `target/release/engram.exe` (MCP của một dự án khác, hai tiến trình). Windows khoá file exe đang chạy. Lỗi xảy ra trước khi chép sang `~/.cargo/bin`, nên bản cài vẫn là bản cũ.

### Fix
Cài bằng thư mục build riêng: `cargo install --locked --path crates/trailnote-cli -j 1 --target-dir <thư mục tạm>`. MCP của repo này chạy `~/.cargo/bin/trailnote.exe`, không chạy file trong `target/`. Cấu hình MCP của dự án kia vẫn trỏ vào `target/release`, chưa sửa.

### Prevention
Cấu hình MCP trỏ vào bản đã cài, không trỏ vào `target/`.

## ISSUE-003: tên Engram trùng với sản phẩm khác

- Date: 2026-12-24
- Status: Resolved
- Severity: trung bình, ảnh hưởng tìm kiếm và dễ bị nhầm
- Affected: tên repo, crate, lệnh, thư mục cấu hình, plugin

### Problem
`get-engram/engram` (Engram AI Inc, getengram.app) là dịch vụ bộ nhớ cho AI qua MCP, có từ 2026-04 và nằm trong danh mục connector của Claude. Crate `engram` trên crates.io thuộc một công cụ backup khác. GitHub còn ít nhất bốn dự án "engram memory" khác.

### Fix
Đổi tên thành Trailnote: crate `trailnote-core`, `trailnote-cli`, `trailnote-app`, lệnh `trailnote`, thư mục cấu hình `trailnote`, biến `TRAILNOTE_HOME`, dấu `<!-- trailnote:start -->`. Bản mới vẫn nhận `ENGRAM_HOME`, thư mục cấu hình `engram` (khi chưa có `trailnote`) và dấu `<!-- engram:start -->` (được thay bằng dấu mới khi sync).

### Prevention
Kiểm tra tên trên crates.io, npm và GitHub trước khi đặt tên dự án. Regression test: `registry::tests::the_old_engram_folder_is_used_until_a_trailnote_folder_exists`, `agents::tests::moves_a_section_written_by_engram`.

