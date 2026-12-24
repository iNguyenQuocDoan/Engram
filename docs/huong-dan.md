# Hướng dẫn sử dụng Trailnote

Trailnote giữ ghi chú dài hạn cho AI agent (Claude Code, Codex, Cursor...) ngay trong từng dự án. Ghi chú là file Markdown thường nằm trong thư mục `.memory/`. Agent được dặn đọc mục lục trước, rồi chỉ mở những ghi chú cần cho việc đang làm.

Mọi thứ nằm trên máy bạn. Trailnote không gửi dữ liệu đi đâu và không dùng database.

## Trailnote thêm gì vào dự án

```
shop-api/
  AGENTS.md            có thêm mục "Project memory" chỉ cho agent cách dùng bộ nhớ
  .memory/
    INDEX.md           mục lục mọi ghi chú, nhóm theo phân loại (Trailnote tự viết)
    quy-uoc-api.md
    backend/luong-dang-nhap.md
```

Ngoài hai thứ đó, Trailnote không đụng vào file nào khác của dự án. `CLAUDE.md` chỉ được thêm một dòng khi bạn bấm **Kết nối Claude Code**.

## Cài đặt

Tải hoặc build `trailnote-app` (xem [README](../README.vi.md#ứng-dụng-desktop)). Trên Windows đó là một file `trailnote-app.exe`, bấm đúp là chạy, không cần cài.

## Thêm dự án

Bấm **Thêm dự án…** ở cột trái rồi chọn thư mục gốc của dự án. Trailnote sẽ:

1. tạo thư mục `.memory/` và file `.memory/INDEX.md`;
2. chép các ghi chú trong **Mẫu cho dự án mới**, trừ `RULES.md`, vào `.memory/`, nếu dự án chưa có thư mục này;
3. thêm mục hướng dẫn agent vào `AGENTS.md`, hoặc tạo `AGENTS.md` nếu chưa có;
4. ghi nhớ dự án vào danh sách để lần sau mở app là thấy.

Thêm lại một dự án đã có không làm mất gì. Trailnote chỉ làm mới mục lục và mục trong `AGENTS.md`, không chép mẫu vào nữa.

## Mẫu cho dự án mới

Nếu dự án nào của bạn cũng cần những ghi chú giống nhau (quy ước code, kiến trúc, các quyết định, lỗi đã gặp), hãy đặt chúng vào mẫu. Bấm **Mẫu cho dự án mới** ở cột trái: mẫu mở ra như một dự án, sửa, thêm, xoá ghi chú như bình thường.

Lần đầu mở, mẫu có sẵn 8 file, chia theo người viết:

| Ghi chú | Ai viết | Nội dung |
|---|---|---|
| `REQUIREMENTS.md` | BA | Mục tiêu, phạm vi, user story và acceptance criteria, luật nghiệp vụ |
| `ARCHITECTURE.md` | SA | Thành phần, luồng dữ liệu, ranh giới module, triển khai |
| `DECISIONS.md` | SA | Các quyết định kiến trúc (ADR): bối cảnh, phương án, lý do |
| `TESTING.md` | QA, dev | Lệnh chạy test, cần test gì, kịch bản test |
| `CONVENTIONS.md` | Cả nhóm | Quy ước riêng của dự án: đặt tên, dependency, Git |
| `KNOWN_ISSUES.md` | Dev | Lỗi đã gặp: nguyên nhân đã xác minh, cách sửa, cách chặn tái diễn |
| `STATUS.md` | Agent, dev | Việc đang làm, sắp làm, đã xong |
| `RULES.md` | Bạn | Quy tắc làm việc của bạn cho mọi dự án |

Khung mẫu cho từng mục (ADR, user story, lỗi) nằm trong `<!-- -->` để agent không tưởng là dữ liệu thật. Không cần ghi chú nào thì xoá đi.

`RULES.md` không được chép vào dự án. Mẫu giữ bản duy nhất, nên sửa một chỗ là đủ. Bấm **Kết nối RULES.md với Claude Code** trong phần mẫu để mọi phiên Claude Code đọc file này. File chỉ có trên máy bạn, nên luật mà cả nhóm phải theo thì ghi ở `CONVENTIONS.md`.

Mẫu chỉ được chép vào dự án **mới**, tức dự án chưa có `.memory/`. Sửa mẫu không làm thay đổi các dự án đã thêm trước đó.

## Nhập ghi chú có sẵn

Bấm **Nhập file** để chọn một hoặc nhiều file `.md`, hoặc **Nhập thư mục** để lấy mọi file `.md` trong một thư mục (kể cả thư mục con). Trước khi nhập, bạn có thể gán sẵn phân loại và tag cho cả lô.

Trailnote không bao giờ ghi đè ghi chú đã có. Sau khi nhập, app chia kết quả thành ba nhóm:

- **Đã nhập**: file đã được chép vào `.memory/`.
- **Bỏ qua vì trùng nội dung**: nội dung giống hệt một ghi chú đã có (không tính phần phân loại, tag ở đầu file). Không có gì thay đổi.
- **Bỏ qua vì trùng tên**: đã có ghi chú cùng tên nhưng nội dung khác. Ghi chú cũ được giữ nguyên. Nếu muốn giữ cả hai, bấm **Nhập các file này dưới tên mới**, file mới sẽ có tên như `luong-dang-nhap-2.md`.

Khi nhập thư mục, Trailnote bỏ qua các thư mục ẩn (`.git`, `.memory`...), `node_modules` và `target`.

## Xem và sửa ghi chú

Bấm vào một ghi chú ở cột giữa để mở nó. Sửa trực tiếp trong khung soạn thảo, rồi bấm **Lưu** hoặc nhấn `Ctrl+S` (`Cmd+S` trên Mac).

![Một ghi chú đang mở](images/ghi-chu.png)

Nếu trong lúc bạn đang sửa, file bị thay đổi ở nơi khác (agent ghi vào, hoặc bạn sửa bằng editor khác), Trailnote sẽ không lưu đè. App báo "File đã bị sửa ở nơi khác" và cho bạn mở bản đang có trên ổ đĩa. Khi đó những gì bạn vừa gõ sẽ mất, nên hãy chép ra trước nếu cần.

Tạo ghi chú mới bằng **Ghi chú mới**. Đặt tên có dấu `/` để đưa vào thư mục con, ví dụ `quyet-dinh/chon-database`.

## Phân loại và tag

Mỗi ghi chú có một phân loại và nhiều tag. Sửa ở hai ô phía trên khung soạn thảo, tag cách nhau bằng dấu phẩy, rồi bấm **Đổi phân loại**. Nếu ghi chú đang có thay đổi chưa lưu, hãy lưu trước.

Cột trái liệt kê các phân loại và tag kèm số ghi chú. Bấm vào để lọc.

Phân loại và tag được ghi vào đầu file theo dạng mà nhiều công cụ Markdown khác cũng đọc được:

```markdown
---
category: quyết định
tags: [db]
---
# Chọn Postgres thay vì MongoDB
```

Tên phân loại và tag không được chứa các ký tự `, [ ] { } : # " '`.

## Tìm kiếm

Gõ vào ô **Tìm trong ghi chú**. Kết quả là những ghi chú chứa đủ mọi từ bạn gõ, không phân biệt hoa thường. Dưới mỗi kết quả có dòng khớp đầu tiên. Tìm kiếm kết hợp được với bộ lọc phân loại ở cột trái.

## Tìm ghi chú trùng lặp

**Tìm trùng lặp** liệt kê các nhóm ghi chú có nội dung giống hệt nhau trong `.memory/`. Trailnote không tự xoá gì. Mở từng cái để quyết định giữ cái nào.

## Để agent dùng bộ nhớ

Mục Trailnote thêm vào `AGENTS.md` dặn agent:

- đọc `.memory/INDEX.md` trước khi làm việc;
- chỉ mở ghi chú liên quan, không nạp cả thư mục;
- tự cập nhật `STATUS.md` và `KNOWN_ISSUES.md` trong phạm vi việc bạn đã duyệt, chỉ ghi điều đã xác minh;
- hỏi trước khi sửa, đổi tên hay xoá ghi chú khác, nhất là `REQUIREMENTS.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `RULES.md`;
- được tạo ghi chú mới cho kiến thức đã xác minh mà chưa ghi chú nào có.

Đây là lời dặn, không phải khoá file. Nên commit `.memory/` vào git để xem lại được mọi thay đổi.

Codex, Cursor và nhiều agent khác tự đọc `AGENTS.md`. **Claude Code** bỏ qua `AGENTS.md` khi dự án có `CLAUDE.md`, và các bản trước 2.1.277 không bao giờ đọc. Bấm **Kết nối Claude Code** (hay chạy `trailnote connect claude`) để Trailnote thêm các dòng sau vào `CLAUDE.md` của dự án, phần còn lại giữ nguyên:

```markdown
@AGENTS.md
@.memory/INDEX.md
```

Mục lục được đưa vào luôn vì agent chỉ được dặn "đọc mục lục trước" thì hay trả lời mà không tra. Dự án đã kết nối từ trước thì bấm lại một lần để thêm dòng thứ hai.

Khi app đang mở một dự án, nó theo dõi thư mục `.memory/` của dự án đó. Agent hay editor khác thêm, sửa, xoá file thì danh sách ghi chú và `INDEX.md` tự cập nhật. Ghi chú bạn đang mở mà chưa sửa gì cũng tự hiện bản mới. Nếu bạn đang sửa dở, app giữ nguyên những gì bạn gõ, và khi lưu sẽ báo file đã bị sửa ở nơi khác.

Khi app không mở, `INDEX.md` không tự cập nhật. Sau khi sửa file bằng tay, mở app hoặc bấm **Cập nhật INDEX.md và AGENTS.md** (hay chạy `trailnote sync`) để mục lục khớp lại.

### Cho agent gọi thẳng Trailnote (MCP)

Thay vì tự đọc file, agent có thể dùng Trailnote như một công cụ qua MCP. Khi đó agent có 4 việc: xem danh sách ghi chú, tìm kiếm, đọc một ghi chú, và tạo ghi chú mới. Agent không sửa hay xoá được ghi chú cũ qua đường này. Nếu nội dung có vẻ chứa API key, token, private key hay mật khẩu trong URL, Trailnote từ chối lưu và báo dòng nào. Agent cần ghi tên biến môi trường thay cho giá trị thật.

Cần cài lệnh `trailnote` trước (xem [README](../README.vi.md#dòng-lệnh)). Sau đó, với Claude Code, chạy trong thư mục dự án:

```sh
claude mcp add trailnote -- trailnote mcp
```

Cách cấu hình cho Cursor và Codex có trong [README](../README.vi.md#kết-nối-agent-qua-mcp).

Nên commit cả thư mục `.memory/` vào git để người khác trong nhóm và agent của họ dùng chung bộ nhớ.

## Dùng dòng lệnh

Mọi việc trong app đều làm được bằng lệnh `trailnote`, tiện cho script hoặc cho chính agent gọi:

```sh
trailnote init                          # thêm dự án ở thư mục hiện tại
trailnote import ~/notes --category api # nhập thư mục
trailnote search token hết hạn          # tìm kiếm
trailnote tag luong-dang-nhap --add security
trailnote sync                          # cập nhật INDEX.md và AGENTS.md
```

Danh sách đầy đủ ở [README](../README.vi.md#các-lệnh).

## Câu hỏi thường gặp

**Xoá hoặc đổi tên ghi chú thế nào?**
Xoá hoặc đổi tên file trong `.memory/` bằng trình quản lý file, rồi bấm **Cập nhật INDEX.md và AGENTS.md**.

**Một dự án hiện "mất thư mục".**
Thư mục dự án đã bị chuyển hoặc xoá. Bấm vào dự án khác, chọn **Bỏ dự án khỏi danh sách**, rồi **Thêm dự án…** ở vị trí mới. Bỏ khỏi danh sách không xoá file nào.

**Báo lỗi "AGENTS.md has `<!-- trailnote:start -->` but no `<!-- trailnote:end -->`".**
Dòng đánh dấu cuối của mục Trailnote trong `AGENTS.md` đã bị xoá. Trailnote dừng lại để không xoá nhầm nội dung của bạn. Mở `AGENTS.md`, xoá phần còn sót của mục "Project memory" hoặc thêm lại dòng `<!-- trailnote:end -->`, rồi thử lại.

**Danh sách dự án lưu ở đâu?**
Trong file `workspaces.tsv` ở `%APPDATA%\trailnote\` (Windows), `~/Library/Application Support/trailnote/` (macOS) hoặc `~/.config/trailnote/` (Linux).
