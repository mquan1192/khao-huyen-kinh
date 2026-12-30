# Mã Rust: khk-lich

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-lich/` · State: current

## Tệp

Lịch KHK: 24 tiết khí (bảng JPL DE440s), tứ trụ, khoảng cách tới tiết

- `rust/crates/khk-lich/src/am_lich.rs`: Âm lịch Việt Nam (UTC+7), bản Rust của `vn_lunar.py`.
- `rust/crates/khk-lich/src/lib.rs`: Lịch KHK: 24 tiết khí, tháng tiết, tứ trụ (Bát Tự) và khoảng cách tới tiết.
- `rust/crates/khk-lich/src/thoi_gian.rs`: Ngày giờ dân sự không múi giờ, tính bằng micro giây kể từ 1970-01-01 00:00.
