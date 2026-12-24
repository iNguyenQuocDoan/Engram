---
category: quy ước
---
# Project Conventions

<!-- Chỉ ghi luật riêng của dự án này. Luật chung ở RULES.md. Mục nào không dùng thì xoá. -->

## Repo
- Repo của chủ dự án: https://github.com/iNguyenQuocDoan/Trailnote, public. Hỏi trước mỗi lần push.
- Push thẳng lên `main`, không qua pull request.
- Push trong phiên không tương tác: `git -c credential.helper= -c "credential.helper=!gh auth git-credential" push origin main`.

## Naming and Structure
- Logic ở `crates/trailnote-core`. `crates/trailnote-cli` (bin `trailnote`, gồm cả MCP server) và `crates/trailnote-app` (Tauri 2) chỉ là lớp mỏng gọi vào core.
- Markdown trong `.memory/` là nguồn dữ liệu duy nhất, không có database.

## Git
- Commit message theo Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`, `chore:`), tiếng Anh.
- Không có dòng `Co-Authored-By`, không có chân trang "Generated with".

## Off Limits
- Không ghi secret hay token của `gh` vào code, log hay ghi chú.
