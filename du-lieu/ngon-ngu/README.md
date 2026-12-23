# Bảng dịch tiếng Anh, tiếng Nhật

Máy chủ dựng trang bằng tiếng Việt, tới lúc gửi mới tra các bảng này để đổi sang ngôn ngữ người xem chọn (crate `rust/crates/khk-ngon-ngu`). Câu chưa có trong bảng thì giữ tiếng Việt.

Mỗi dòng một câu, các cột cách nhau bằng tab. Dòng bắt đầu bằng `#` là ghi chú.

| Tệp | Nội dung | Cột |
|---|---|---|
| `thuat-ngu.tsv` | tên riêng và thuật ngữ, được ghép với nhau khi đứng cạnh | Việt, Anh, Nhật |
| `giao-dien.tsv` | nút, nhãn, lời dẫn | Việt, Anh, Nhật |
| `ket-qua.tsv` | câu kết quả, lời báo lỗi | Việt, Anh, Nhật |
| `tu-dien.tsv` | tên và nghĩa trong Từ điển | Việt, Anh, Nhật |
| `chu-han.tsv` | âm đọc và nghĩa của chữ Hán | chữ, pinyin, nghĩa Anh, âm on, nghĩa Nhật |
| `js.tsv` | chuỗi trong `web/giao-dien/*.js`, viết cả dấu nháy | Việt, Anh, Nhật |

## Chỗ trống

- `{n}`: con số, ngày, khoảng số. `{x}`: một cụm, được dịch tiếp. `{t}`: chữ người dùng gõ, giữ nguyên.
- Bản dịch gọi lại theo thứ tự: `{1}`, `{2}`… và phải dùng đủ mọi chỗ trống.
- Câu gốc không ghi dấu chấm hay hai chấm cuối, bản dịch cũng vậy; dấu đóng ngoặc thì giữ. Mẫu có `{…}` phân biệt chữ hoa ở đầu câu; câu thường thì không.

## Chữ nhiều nghĩa

Đặt ngữ cảnh trước câu gốc: `gioi:Nam` là nam giới, còn `Nam` là phương Nam; `tu:Mão` là sao 昴; `mat:…` chỉ dùng cho trang Khuôn mặt; `hp:B` là chữ tắt của Bắc trên hình. Ngữ cảnh được nhận ra trong `khk-ngon-ngu/src/html.rs`.

## Quy ước dịch

- Tiếng Anh: tên riêng viết pinyin (`Jia-Zi`); cung, thập thần, ngũ hành, phương hướng, tiết khí dịch nghĩa.
- Tiếng Nhật: dùng thuật ngữ Hán của nghề, chữ giản thể Nhật (徳, 禄, 沢).
- Một khái niệm một từ trong mọi bảng. Bản dịch chưa có người hiệu đính.

## Thêm câu và soát

Thêm giao diện mới thì thêm dòng dịch trong cùng PR. Soát câu còn tiếng Việt trên các trang đã lưu, chạy trong `rust/`:

```bash
cargo run -q -p khk-ngon-ngu --example thieu -- en cau <tệp hoặc thư mục .html>
```

Test `khk-web/tests/ngon_ngu.rs` (chạy với `--features test-hooks`) đỏ khi trang chính còn câu chưa dịch. Trang chủ đổi theo canh giờ nên được soát bằng đồng hồ thử, đủ mọi quẻ giờ. Phần chưa dịch theo quyết định ngày 22/12/2026: bài văn khấn, thẻ cổ thư và lời sách trích, giải mộng, thư mục sách.
