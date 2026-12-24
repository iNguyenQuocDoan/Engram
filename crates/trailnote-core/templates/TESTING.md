---
category: kiểm thử
---
# Testing

<!-- QA và dev viết. Đọc trước khi viết hoặc sửa test. -->

## Commands
- Toàn bộ test:
- Một test:
- Lint, type check, format:

## Layout
- Unit test:
- Integration và E2E test:
- Fixtures, dữ liệu mẫu:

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
- Phần chưa có test:
- Test chậm hoặc chập chờn:
