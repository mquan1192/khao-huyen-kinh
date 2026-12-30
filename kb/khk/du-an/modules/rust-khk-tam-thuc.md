# Mã Rust: khk-tam-thuc

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-tam-thuc/` · State: current

## Tệp

Tam Thức KHK: Kỳ Môn Độn Giáp (siêu thần tiếp khí), Thái Ất 歲計, Thất Chính Tứ Dư

- `rust/crates/khk-tam-thuc/src/ky_mon.rs`: Kỳ Môn Độn Giáp: địa bàn và bảng cục của engine, thiên bàn, cửu tinh, bát môn, bát thần (phép 轉盤).
- `rust/crates/khk-tam-thuc/src/ky_mon_cuc.rs`: Kỳ Môn: định tiết cho từng khối 15 ngày theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏).
- `rust/crates/khk-tam-thuc/src/lib.rs`: Tam Thức KHK: Kỳ Môn Độn Giáp (siêu thần tiếp khí), Đại Lục Nhâm, Thái Ất 歲計, Thất Chính Tứ Dư.
- `rust/crates/khk-tam-thuc/src/luc_nham.rs`: Đại Lục Nhâm (大六壬): bốn khóa, ba truyền, mười hai thiên tướng, nguyệt tướng, ngày và đêm.
- `rust/crates/khk-tam-thuc/src/luc_nham_hoan_canh.rs`: Các khóa thể Đại Lục Nhâm cần thêm mùa, năm, tháng, bản mệnh hoặc hành niên (六壬大全 quyển 7 đến 10).
- `rust/crates/khk-tam-thuc/src/so.rs`: Phép tính số thực theo đúng cách Python làm (`%`, `//`, `round`), để kết quả trùng từng bit.
- `rust/crates/khk-tam-thuc/src/thai_at.rs`: Thái Ất 歲計 theo 太乙金鏡式經 (王希明, bản 四庫全書).
- `rust/crates/khk-tam-thuc/src/that_chinh.rs`: Thất Chính Tứ Dư: vị trí 七政 và 羅 計 孛 trên hoàng đạo, 二十八宿, 十二次 và cung theo sách.
