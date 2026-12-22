# Nguồn bảng tiết khí `tiet_khi_utc.csv`

| Mục | Giá trị |
|---|---|
| Nội dung | 24 tiết khí mỗi năm, 1900–2101 (4.848 dòng), giờ **UTC** tới giây |
| Định nghĩa | Thời điểm kinh độ hoàng đạo biểu kiến địa tâm của Mặt Trời (hoàng đạo và xuân phân thực của ngày) bằng bội số 15° |
| Lịch thiên văn | JPL DE440s (`de440s.bsp`, sha256 `c1c7feeab882263fc493a9d5a5b2ddd71b54826cdf65d8d17a76126b260a49f2`), tải từ naif.jpl.nasa.gov ngày 2026-11-21 |
| Phần mềm | Skyfield 1.55 (ΔT mặc định của Skyfield), script `gen_tiet_khi.py` (bản Python đã lưu trữ) |
| sha256 file CSV | `2036ee093727af6377925cb7db5d958b36021ae4f7d4efa3d2fa32889773e518` (test của crate `khk-lich` kiểm tệp nhúng) |
| Tái lập | Chạy lại script trên cho ra file giống từng byte (đã kiểm 2026-11-21) |

## Đối chiếu độc lập (2026-11-21)

- **Công thức Meeus ch.25** (độ chính xác thấp): mọi dòng lệch dưới 0,02° (khoảng 29 phút). Có trong test.
- **Đài Thiên văn Hồng Kông**: Lập Xuân 2024 lúc 16:27 HKT, Xuân Phân 2024 lúc 11:06 HKT, khớp tới phút. Có trong test.
- **lunar-python 1.4 (6tail)**: 4.600 tiết khí 1901–2100 lệch trung vị 12 giây, tối đa 120 giây. Tứ trụ khớp 20.000/20.000 thời điểm ngẫu nhiên 1976–2100, quy tắc giờ Tý muộn khớp 3.000/3.000. Chạy một lần ngoài repo, không phải dependency.

## Giới hạn

- Giờ tiết khí sai số cỡ vài giây do ΔT ước lượng. Người sinh sát giờ giao tiết (trong vòng vài phút) nên được báo là ca biên.
- Bảng không chứa lịch âm, không chứa quy ước lịch pháp thời phong kiến (lịch Hiệp Kỷ, Thời Hiến...). Lịch sử dùng khác cần nguồn riêng.
