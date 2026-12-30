# Mã Rust: khk-dich

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-dich/` · State: current

## Tệp

Lõi quẻ Dịch dùng chung cho Lục Hào và Mai Hoa: 8 quái, 64 quẻ bát cung, nạp giáp, thế ứng, lục thân

- `rust/crates/khk-dich/src/lib.rs`: Lõi quẻ Dịch dùng chung cho Lục Hào và Mai Hoa (KHK).
- `rust/crates/khk-dich/src/luc_hao_sau.rs`: Lục Hào, phần xét sâu theo Tăng San Bốc Dịch (增刪卜易) và Bốc Phệ Chính Tông (卜筮正宗): tiến thoái thần, ám động, nhật phá, phản ngâm, phục ngâm, quái thân ở hào ẩn, các ngày có thể ứng.
- `rust/crates/khk-dich/src/ten_que.rs`: Tên 64 quẻ theo 八宮. Bảng cố định, đã khớp bản Python (KHK v2.0.1-python).
