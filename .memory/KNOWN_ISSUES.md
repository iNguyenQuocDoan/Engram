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

## ISSUE-001: cargo hết bộ nhớ ảo khi build engram-app

- Date: 2026-12-23
- Status: Resolved (có cách tránh)
- Severity: thấp, chỉ ảnh hưởng máy dev
- Affected: `cargo test --workspace` và `cargo clippy --workspace` trên Windows, crate `engram-app` (Tauri)

### Problem
Build song song làm rustc không mmap được file `.rlib` lớn:

```
failed to mmap file '...\libtauri-....rlib': The paging file is too small for this operation to complete. (os error 1455)
```

### Steps to Reproduce
Chạy `cargo test --workspace` hoặc `cargo clippy --workspace --all-targets` với số job mặc định trên máy này.

### Expected / Actual
Mong đợi build xong. Thực tế `engram-app` báo `error[E0786]: found invalid metadata files`, các crate khác vẫn build được.

### Root Cause
Windows hết paging file khi nhiều rustc chạy cùng lúc, theo đúng thông báo lỗi. Không phải lỗi code.

### Fix
Chạy với một job: `cargo test --workspace -j 1`, `cargo clippy --workspace --all-targets -j 1`. Cả hai đều qua. Cách khác là tăng paging file của Windows (chưa thử).

### Prevention
Không có. Đây là giới hạn của máy.

## ISSUE-002: cargo không thay được engram.exe khi MCP đang chạy

- Date: 2026-12-24
- Status: Resolved (có cách tránh)
- Severity: thấp, chỉ ảnh hưởng máy dev
- Affected: `cargo install --path crates/engram-cli`, `cargo build --release` trên Windows

### Problem
```
error: failed to remove file `D:\Project-Port\agent-memory\target\release\engram.exe`
Caused by:
  Access is denied. (os error 5)
```

### Root Cause
Một phiên Claude Code khác chạy MCP thẳng từ `target/release/engram.exe` (MCP của một dự án khác, hai tiến trình). Windows khoá file exe đang chạy. Lỗi xảy ra trước khi chép sang `~/.cargo/bin`, nên bản cài vẫn là bản cũ.

### Fix
Cài bằng thư mục build riêng: `cargo install --locked --path crates/engram-cli -j 1 --target-dir <thư mục tạm>`. MCP của repo này chạy `~/.cargo/bin/engram.exe`, không chạy file trong `target/`. Cấu hình MCP của dự án kia vẫn trỏ vào `target/release`, chưa sửa.

### Prevention
Cấu hình MCP trỏ vào bản đã cài, không trỏ vào `target/`.

