# Mã Rust: khk-tri-thuc

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-tri-thuc/` · State: current

## Tệp

Tri thức KHK: phong thủy (24 sơn, Huyền Không, Bát Trạch, Thước Lỗ Ban), văn khấn, thẻ cổ thư

- `rust/crates/khk-tri-thuc/src/api.rs`: Hai API mỏng của web: `POST /api/phong-thuy` (`phong_thuy_api.py`) và `POST /api/van-khan` (`van_khan_api.py`). Kiểm trường, gọi hàm tri thức, đổi lỗi.
- `rust/crates/khk-tri-thuc/src/du_lieu.rs`: Dữ liệu nhúng: JSON sinh từ YAML bởi `khk-cong-cu -- sinh` (`cargo test` kiểm khớp).
- `rust/crates/khk-tri-thuc/src/lib.rs`: Tri thức KHK: phong thủy, văn khấn, thẻ cổ thư.
- `rust/crates/khk-tri-thuc/src/nhac_ngay.rs`: Nhắc ngày: mùng 1, rằm, Tết và lễ, giỗ, ngày tốt đã chọn, xuất ra tệp lịch `.ics` (RFC 5545) cho lịch điện thoại, kèm bài văn khấn.
- `rust/crates/khk-tri-thuc/src/phong_thuy/cua_bep.rs`: Cửa, phòng chính, bếp theo 陽宅三要, bếp, giường, bàn thờ theo mệnh và các thế nhà nên tránh theo 八宅明鏡. Chỉ kể lời sách, không chấm nhà. Không có trong `/api`.
- `rust/crates/khk-tri-thuc/src/phong_thuy/huyen_khong.rs`: Huyền Không phi tinh theo Thẩm Thị Huyền Không Học (tttkh), dữ liệu ở `huyen_khong.yaml`; sao tháng (月紫白). Bản Rust của phần `phi_tinh` trong `phong_thuy.py`.
- `rust/crates/khk-tri-thuc/src/phong_thuy/lo_ban.rs`: Thước Lỗ Ban theo Lỗ Ban Kinh, Sự Lâm Quảng Ký, Dương Trạch Thập Thư.
- `rust/crates/khk-tri-thuc/src/phong_thuy/mod.rs`: Phong thủy: 24 sơn, Tam nguyên cửu vận, sao năm (Tử Bạch), Bát Trạch, phi tinh Huyền Không, Thước Lỗ Ban. Khung tra cứu, không chấm nhà.
- `rust/crates/khk-tri-thuc/src/phong_thuy/xem_nha.rs`: `xem_nha`: gộp các bước Bát Trạch cho một căn nhà (người ở, hướng, cửa, bếp, phòng, thế đất, trong nhà, thế nước), kèm cách sửa có sách và tục lệ (nhãn chưa có sách).
- `rust/crates/khk-tri-thuc/src/py.rs`: Phép tính và cách in theo đúng Python, để kết quả trùng từng bit với bản gốc.
- `rust/crates/khk-tri-thuc/src/tap_chiem.rs`: Điềm mộng (周公解夢), điềm lạ theo giờ và Tiểu Lục Nhâm (玉匣記). Chỉ tra và đếm, không luận thêm.
- `rust/crates/khk-tri-thuc/src/the_co_thu.rs`: Thẻ tri thức cổ thư (`du-lieu/tri-thuc/cards.yaml`): tra theo sao, thập thần; kiểm cấu trúc.
- `rust/crates/khk-tri-thuc/src/van_khan.rs`: Văn khấn KHK: điền sẵn bài khấn (ngày âm, can chi, Hành khiển) và liệt kê các lễ.
