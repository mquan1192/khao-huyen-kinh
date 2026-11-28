# Cách giữ KB luôn mới

Trang viết tay. Áp dụng cho mọi PR của repo.

## Hai lớp

| Lớp | Nằm ở | Ai cập nhật | Lúc nào |
|---|---|---|---|
| Trang KB | `kb/khk/du-an/` (commit vào git) | `python sources/tools/kb_dong_bo.py --write` | Trong mỗi PR có sửa skill, sổ nguồn, thẻ, văn khấn, phong thủy, web, docs |
| Chỉ mục tìm kiếm | `.qkb/cache/` (không commit) | hook mở phiên, hoặc `qkb.py update` | Mỗi lần mở phiên Claude Code |

## Việc phải làm trong mỗi PR

1. Sửa mã, dữ liệu, tài liệu như thường.
2. Chạy `python sources/tools/kb_dong_bo.py --write` rồi commit thư mục `kb/`.
3. Có quyết định mới của chủ dự án hoặc điểm còn mở: thêm một dòng vào `kb/khk/du-an/notes.md`.
4. Chạy 4 bước kiểm trong `README.md`. Bước pytest có `sources/tests/test_kb_dong_bo.py`: KB lệch với repo thì test đỏ.

## Chỉ mục phủ những gì

`.qkb/config.json`: trang KB, `docs/`, `knowledge/`, `sources/`, `skills/`, `web/` (trừ `web/static/`), `README.md`. Không đọc `artifact/` (gói niêm phong).

## KB cổ thư trên máy riêng

Kho sách đã đọc và các phiếu trích nằm ngoài repo (phần `khk/co-thu`). Muốn tra từ repo: xuất gói dữ liệu bằng `.claude/tools/kbpack.py export` ở máy giữ kho, rồi `import` vào bản clone (bản nhập là chỉ đọc).
