# Lục Hào: bảng quẻ, luật và quẻ mẫu trong sách

Thư mục này là dữ liệu để bổ sung trang Lục Hào. Hai nguồn chính là 增刪卜易 (Tăng San Bốc Dịch, bản chữ trên zh.wikisource) và 卜筮正宗 (Bốc Phệ Chính Tông, đọc bằng mắt từ ảnh bản khắc 1787).

| File | Nội dung |
|---|---|
| `bang_64_que.yaml` | 64 quẻ theo tám cung, kèm phục thần và quái thân, chép từ 卜筮正宗 quyển 2 |
| `que_sach.json` | 274 bảng quẻ của 增刪卜易: `chi`, `than` từ hào 1 đến hào 6, `the` là hào Thế; quẻ có hào động thì thêm `bien`, `bien_chi`, `bien_than`. `thang`, `ngay` để trống khi câu dẫn không ghi |
| `quy_tac.yaml` | 15 luật: cách tính, ý sách, chỗ các sách khác nhau, câu trích |
| `que_mau.yaml` | 14 quẻ việc đời thường có kết quả, để làm ví dụ và thử phép tính |

## Kết quả đối chiếu

- Cả 64 quẻ đều có mặt trong `que_sach.json`. KHK an quẻ khớp cả 274 bảng: hào Thế, địa chi, lục thân, quẻ biến.
- Phục thần của 卜筮正宗 khớp phép tính ở cả 64 quẻ. Quái thân khớp 58 quẻ; sáu quẻ còn lại bản in không đánh dấu, ghi ở `sot`.
- 卜筮正宗 đánh dấu quái thân cả khi nó nằm ở hào ẩn. KHK hiện chỉ tìm ở hào hiện.
- Bản Wikisource của 增刪卜易 chép quẻ 震之豐 thành bảng quẻ 噬嗑 (`增刪卜易/26又1`). 卜筮正宗 quyển 14 in đúng: hào ba động, Thìn hóa Hợi.

Các bảng trên Wikisource đều tăm tắp, có thể người chép đã dùng máy để kẻ lại. Vì vậy 274 bảng này là phép thử tốt, nhưng không tính là 274 lần sách gốc xác nhận.

## Kiểm

```
cargo run -q -p khk-cong-cu -- kiem          # chạy trong rust/
cargo run -q -p khk-cong-cu -- truc-tuyen    # tải lại các trang, so từng câu Hán
```

Phép tính ở crate `khk-dich`; test của crate so với các bảng quẻ in trong sách. Lời tóm bằng tiếng Việt đã được Claude soát lại với nguyên văn ngày 31/12/2026, chưa có người đọc duyệt.
