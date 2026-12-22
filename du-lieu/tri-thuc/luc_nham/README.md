# Đại Lục Nhâm: bộ mẫu và lời sách

Thư mục này là dữ liệu để dựng trang Đại Lục Nhâm. Nguồn chính là 六壬大全 (Lục Nhâm Đại Toàn), bản chữ giản thể trên zh.wikisource.

| File | Nội dung |
|---|---|
| `bo_mau.json` | 720 khóa (60 ngày × 12 độ lệch). Mỗi dòng: `ngay` can chi ngày; `lech` = nguyệt tướng trừ giờ, tính theo Tý = 0; `tu_khoa` bốn khóa, chữ trên trước chữ dưới; `phep` tên phép (chín phép); `cach` tên cách nhỏ; `tam_truyen` sơ, trung, mạt; `tuong_ngay`, `tuong_dem` mười hai thiên tướng ban ngày và ban đêm, xếp theo chi của thiên bàn từ Tý đến Hợi; `di_ban` chỉ có ở 17 khóa thiệp hại tính khác theo cách mạnh, trọng, quý |
| `la_so_sach.yaml` | 75 lá số chép từ sách, kèm trang và câu Hán, để thử phép tính; ba lá sách in sai ghi riêng ở `in_sai` |
| `thien_tuong.yaml` | Mười hai thiên tướng: nghĩa và lời sách khi đứng ở từng chi |
| `nguyet_tuong.yaml` | Mười hai nguyệt tướng: tên, khí bắt đầu, nghĩa |
| `khoa_the.yaml` | 62 khóa thể: câu định nghĩa trong sách, lời dịch |
| `truc_chi.json` | 720 khóa của 御定六壬直指, chép tay từ ảnh: `khoa` số thứ tự trong ngày, `to` tờ ảnh, tam truyền, khóa thể, bốn câu quyết, lời giải và ví dụ chữ Hán. 21 khóa có tam truyền khác KHK ghi thêm `khk`: 15 khóa do phép thiệp hại, 6 khóa lẻ. Chữ hoặc đoạn đọc chưa chắc có dấu `？` |
| `cach_doc.yaml` | Sáu bước đọc một khóa, mỗi bước có câu trích |

## Chỗ các sách chép lệch

KHK chọn theo số đông, xem các mục `ln_*` trong `du-lieu/so-nguon/doi_chieu.yaml`. Phép thiệp hại lấy độ sâu (năm sách trên tám).

## Kiểm

```
cargo run -q -p khk-cong-cu -- kiem          # chạy trong rust/
cargo run -q -p khk-cong-cu -- truc-tuyen    # tải lại các trang, so từng câu Hán
```

Phép tính ở crate `khk-tam-thuc`; `cargo test` tính lại 75 lá số và 720 khóa. Lời dịch chưa có người hiệu đính.
