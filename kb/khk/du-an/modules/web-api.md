# Web và API nhúng

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `web/`, `rust/crates/khk-web/` · State: current

## Các mục của web/README.md

- Chạy trên máy
- Cấu hình (biến môi trường)
- API
- Lịch của ngày cho dashboard và tệp dùng chung
- Phòng vệ trước tấn công từ ngoài
- Kiểm tra

## Đường dẫn API đọc (GET)

- `/api/health`
- `/api/hom-nay`
- `/api/lich-ngay`
- `/api/mon`
- `/api/trach-nhat/actions`
- `/api/xem-ngay/roles`

Đường dẫn tính (POST): bảng `MON` trong `rust/crates/khk-web/src/api.rs` và `la_ghep` trong `src/ghep/mod.rs`.
