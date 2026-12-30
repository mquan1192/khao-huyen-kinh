# Cách giữ KB luôn mới

Trang viết tay. Áp dụng cho mọi PR của repo.

## Hai lớp

| Lớp | Nằm ở | Ai cập nhật | Lúc nào |
|---|---|---|---|
| Trang KB | `kb/khk/du-an/` (commit vào git) | `khk-cong-cu -- sinh` | Trong mỗi PR có sửa skill, dữ liệu, web, mã Rust, tài liệu |
| Chỉ mục tìm kiếm | `.qkb/cache/` (không commit) | hook mở phiên, hoặc `q kb update` | Mỗi lần mở phiên Claude Code |

## Việc phải làm trong mỗi PR

1. Sửa mã, dữ liệu, tài liệu như thường.
2. Chạy trong `rust/`: `cargo run -q -p khk-cong-cu -- sinh`, rồi commit các tệp sinh và thư mục `kb/`.
3. Có quyết định mới của chủ dự án hoặc điểm còn mở: thêm một dòng vào `kb/khk/du-an/notes.md`. Điểm còn mở đã xong thì xóa khỏi danh sách ở đó. Trang dài quá 12 KB thì chuyển quyết định cũ sang `topics/quyet-dinh-<kỳ>.md`.
4. Chạy các bước kiểm trong `README.md`. KB lệch với repo thì `cargo test` đỏ (test của `khk-cong-cu`).

`main` có thay đổi mới trong lúc PR đang mở: gộp `main` vào nhánh; `kb/` xung đột thì lấy một bên bất kỳ rồi chạy lại bước 2.

## Chỉ mục phủ những gì

`.qkb/config.json`: trang KB, `docs/`, `du-lieu/`, `skills/`, `web/` (trừ `web/static/`), `README.md`; mã nguồn `rust/crates/`.

## KB cổ thư trên máy riêng

Kho sách đã đọc và các phiếu trích nằm ngoài repo (phần `khk/co-thu`). Muốn tra từ repo thì tra trên máy giữ kho.
