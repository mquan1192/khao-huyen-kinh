# Cách giữ KB luôn mới

Trang viết tay. Áp dụng cho mọi PR của repo.

## Hai lớp

| Lớp | Nằm ở | Ai cập nhật | Lúc nào |
|---|---|---|---|
| Trang KB | `kb/khk/du-an/` (commit vào git) | `python sources/tools/kb_dong_bo.py --write` | Trong mỗi PR có sửa skill, sổ nguồn, thẻ, văn khấn, phong thủy, web, docs |
| Chỉ mục tìm kiếm | `.qkb/cache/` (không commit) | hook mở phiên, hoặc `python -E -s -B .qkb/engine/scripts/qkb.py update` | Mỗi lần mở phiên Claude Code |

## Việc phải làm trong mỗi PR

1. Sửa mã, dữ liệu, tài liệu như thường.
2. Chạy `python sources/tools/kb_dong_bo.py --write` rồi commit thư mục `kb/`.
3. Có quyết định mới của chủ dự án hoặc điểm còn mở: thêm một dòng vào `kb/khk/du-an/notes.md`.
4. Chạy 4 bước kiểm trong `README.md`. Bước pytest có `sources/tests/test_kb_dong_bo.py`: KB lệch với repo thì test đỏ.

## Chỉ mục phủ những gì

`.qkb/config.json`: trang KB, `docs/`, `knowledge/`, `sources/`, `skills/`, `web/` (trừ `web/static/`), `README.md`. Không đọc `artifact/` (gói niêm phong).

## KB cổ thư trên máy riêng

Kho sách đã đọc và các phiếu trích nằm ngoài repo (phần `khk/co-thu`). Gói kb 2.1 chưa có công cụ xuất / nhập gói dữ liệu (`kbpack.py` của bản 1 đã bỏ); engine vẫn đọc gói đã nhập trước đó. Muốn tra từ repo thì tra trên máy giữ kho.
