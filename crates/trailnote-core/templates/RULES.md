---
category: quy ước
---
# General Rules

<!-- Luật chung và sở thích làm việc, dùng cho mọi dự án. Bản gốc: file trong mẫu của Trailnote (`trailnote -w @template edit RULES.md`), chỉ sửa ở đó. Đọc trước khi viết code. Luật riêng của dự án ghi ở CONVENTIONS.md, không sửa vào đây. Hai file khác nhau thì theo CONVENTIONS.md. -->

## Working With Me
- Việc phải hỏi trước khi làm:
- Cách commit và mở PR:
- Cách kiểm tra trước khi báo xong:

## Code Style
- Theo style guide và formatter chuẩn của ngôn ngữ.
- Đặt tên theo nghiệp vụ, nhất quán với code xung quanh.
- Chỉ sửa trong phạm vi được giao. Không refactor, đổi tên hay format lại phần khác.

## Keep It Simple
- Chọn giải pháp nhỏ nhất làm đủ yêu cầu. Chưa ai cần thì chưa làm.
- Dùng cái đã có trước: code trong dự án, thư viện chuẩn, dependency đã cài. Không thêm dependency cho vài dòng code.
- Không thêm abstraction, interface, option, config hay lớp bọc "để sau này dùng".
- Không xử lý trường hợp không thể xảy ra.
- Code thừa thì xoá, không giữ lại "phòng khi cần".

## No AI Slop
- Comment chỉ giải thích lý do mà code không tự nói được. Không comment kể lại code.
- Không để lại code chết, log debug, TODO không ai nhận.
- Giao diện: không gradient, không nhãn dạng viên thuốc (pill), không chữ in hoa giãn cách làm nhãn, không gắn tag lặp lại, không thêm dòng gợi ý dưới mọi ô nhập.
- Văn bản (giao diện, tài liệu, commit): câu ngắn, nói thẳng. Không mở đầu xã giao, không câu tổng kết lặp lại ý trên, không từ sáo rỗng, không dùng gạch ngang dài để nối ý.
- Không bịa. API, số liệu, tên hàm, kết quả test chưa kiểm tra thì không ghi như đã đúng.

## Error Handling
- Xử lý lỗi ở nơi biết phải làm gì với nó. Còn lại thì trả lỗi lên kèm ngữ cảnh.
- Không nuốt lỗi. Không dùng giá trị mặc định để che lỗi nghiệp vụ.
- Kiểm tra dữ liệu ở ranh giới hệ thống: input người dùng, API ngoài, file.

## Security
- Không ghi secret vào code, log hay ghi chú.
- Kiểm tra quyền ở server, không chỉ ở giao diện.

## Documentation
- Tự cập nhật, không cần hỏi, trong phạm vi việc đã duyệt: STATUS.md khi bắt đầu, xong hoặc tạm dừng một việc; KNOWN_ISSUES.md khi gặp lỗi hoặc rút ra bài học. Ghi chú cùng vai trò nhưng khác tên cũng vậy.
- Phải được đồng ý trước khi sửa: REQUIREMENTS.md, ARCHITECTURE.md, DECISIONS.md, RULES.md, AGENTS.md và các ghi chú còn lại. Khi nghiệp vụ, cấu trúc hoặc quyết định thay đổi thì đề xuất nội dung cần sửa rồi chờ.
- Chỉ ghi điều đã xác minh.

## Definition of Done
- Build và các test liên quan đều qua (xem TESTING.md).
- Logic mới có test. Lỗi đã sửa có regression test.
- Không có thay đổi ngoài phạm vi.
- Tài liệu liên quan đã cập nhật, hoặc đã đề xuất nếu là tài liệu phải được đồng ý.
