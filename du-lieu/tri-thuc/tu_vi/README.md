# Lá số mẫu trong Tử Vi Đẩu Số Toàn Thư

`la_so_mau.json` chép 114 lá số in ở tờ 192 đến 249 của bản khắc 南陽堂 ([ảnh trên Internet Archive](https://archive.org/details/20260506_20260506_1217)), dùng để thử phép an sao của KHK.

Mỗi lá có tên và ngày sinh in trong sách, năm, tháng, ngày, giờ, cục và sao ở mười hai cung. Chữ đọc chưa chắc có dấu `？`. Các lá mang tên người xưa là ví dụ của sách; KHK không xác nhận ngày sinh của họ.

Kết quả so với KHK: 101 lá khớp trọn ở các sao được kiểm. 13 lá có chỗ khác, ghi ở khóa `lech`.

Test `khop_la_so_toan_thu` trong `rust/crates/khk-tu-vi/src/dong_co.rs` tính lại cả bộ. Bản khắc còn khác bảng KHK ở tứ hóa can Canh, xem mục `tv_tu_hoa` trong `du-lieu/so-nguon/doi_chieu.yaml`.
