# Đại Lục Nhâm: bộ mẫu và lời sách

Thư mục này là dữ liệu để dựng trang Đại Lục Nhâm. Nguồn chính là 六壬大全 (Lục Nhâm Đại Toàn), bản chữ giản thể trên zh.wikisource.

| File | Nội dung |
|---|---|
| `bo_mau.json` | 720 khóa (60 ngày × 12 độ lệch). Mỗi dòng: `ngay` can chi ngày; `lech` = nguyệt tướng trừ giờ, tính theo Tý = 0; `tu_khoa` bốn khóa, chữ trên trước chữ dưới; `phep` tên phép (chín phép); `cach` tên cách nhỏ; `tam_truyen` sơ, trung, mạt; `tuong_ngay`, `tuong_dem` mười hai thiên tướng ban ngày và ban đêm, xếp theo chi của thiên bàn từ Tý đến Hợi; `di_ban` chỉ có ở 17 khóa thiệp hại tính khác theo cách mạnh, trọng, quý |
| `la_so_sach.yaml` | 75 lá số chép từ sách, kèm trang và câu Hán, để thử phép tính; ba lá sách in sai ghi riêng ở `in_sai` |
| `thien_tuong.yaml` | Mười hai thiên tướng: nghĩa và lời sách khi đứng ở từng chi |
| `nguyet_tuong.yaml` | Mười hai nguyệt tướng: tên, khí bắt đầu, nghĩa |
| `khoa_the.yaml` | 62 khóa thể: câu định nghĩa trong sách, lời dịch |
| `cach_doc.yaml` | Sáu bước đọc một khóa, mỗi bước có câu trích |

## Chỗ các sách chép lệch

KHK chọn theo số đông, xem các mục `ln_*` trong `sources/doi_chieu.yaml`. Phép thiệp hại lấy độ sâu (năm sách trên sáu).

## Kiểm

```
python knowledge/tools/luc_nham.py --check     # tính lại 75 lá số và 720 khóa
python knowledge/tools/luc_nham.py --online    # tải lại các trang, so từng câu Hán
```

`knowledge/tools/luc_nham.py` là bản đối chiếu, không phải bản chạy trên trang. Lời dịch chưa có người hiệu đính.
