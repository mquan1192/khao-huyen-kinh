# Web và API nhúng

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `web/` · Số file: 145 · Dấu nguồn: `8b25a4119498` · State: current

## Các mục của web/README.md

- Chạy trên máy (`web/README.md:9`)
- Cấu hình (biến môi trường) (`web/README.md:17`)
- API (`web/README.md:44`)
- Nhúng vào trang khác (`web/README.md:73`)
- Chọn ngày dạng lịch (`web/README.md:85`)
- Hướng nhà (Bát Trạch) (`web/README.md:112`)
- Xuất file Markdown (`xuat_md.py`, `static/xuat-md.js`) (`web/README.md:116`)
- Lịch vạn niên (`web/README.md:126`)
- Chú giải ⓘ và Từ điển (`web/README.md:143`)
- Hướng dẫn cho người mới (`static/huong-dan.js`) (`web/README.md:151`)
- Chữ Hán: chạm để xem âm và nghĩa (`web/README.md:176`)
- Lá số: chế độ Gọn và Đủ sao (`web/README.md:188`)
- Lá số: Khôi, Việt, Hỏa, Linh có dấu ° (`web/README.md:192`)
- Mật mã gia đình 6 số (`web/README.md:196`)
- Phòng vệ trước tấn công từ ngoài (`web/README.md:200`)
- Giao diện và thẻ "Hôm nay theo KHK" (`web/README.md:218`)
  - Bố cục desktop từ 1.500 CSS px (`web/README.md:228`)
- Đưa cho cả nhà dùng (`web/README.md:248`)
- Thẻ Lịch của dashboard (`lich_ngay.py`) và tệp dùng chung `static/assets/` (`web/README.md:256`)
- Gắn vào dashboard qhome.cloud (`web/README.md:278`)
- Kiểm tra (`web/README.md:282`)
- Trang "Về KHK" (`#ve-khk`) (`web/README.md:290`)

## Đường dẫn API thấy trong `web/server.py` (6)

- `/api/health`
- `/api/hom-nay`
- `/api/lich-ngay`
- `/api/mon`
- `/api/trach-nhat/actions`
- `/api/xem-ngay/roles`

## Mã Python

| File | Dòng | Nội dung |
|---|---|---|
| `web/bat_trach.py` | 138 | Bát Trạch (hướng nhà) theo 陽宅十書 (Dương Trạch Thập Thư, đời Minh), bản chép trong 欽定古今圖書集成 博物彙編 |
| `web/han_viet.py` | 58 | Đọc tên thần sát, quan hệ can chi (chữ Hán) ra âm Hán Việt để hiện trên web. |
| `web/hom_nay.py` | 197 | "Hôm nay theo KHK": thông tin chung của canh giờ hiện tại cho thẻ trên dashboard. |
| `web/khk_api.py` | 175 | Lớp API mỏng của KHK: gọi đúng các CLI đã có trong skills/, không tính lại gì. |
| `web/lich_ngay.py` | 241 | Lịch một ngày cho thẻ "Lịch" của dashboard (QHome): âm lịch, can chi, hoàng đạo hay hắc đạo, trực, việc nên làm |
| `web/lich_thang.py` | 268 | Lịch vạn niên dạng lịch tháng: mỗi ngày có dương lịch, âm lịch, can chi, nạp âm, tiết khí, trực, thần hoàng đạo |
| `web/phong_thuy_api.py` | 83 | API Phong thủy: POST /api/phong-thuy. |
| `web/server.py` | 700 | Máy chủ web + API nhúng của KHK. Chỉ dùng thư viện chuẩn Python (3.10+), không cần cài thêm gì. |
| `web/tools/gen_nguon.py` | 119 | Sinh web/static/nguon.json cho trang "Về KHK" từ sources/works.yaml, sources/thu_muc.yaml, web/nguon_khac.yaml, |
| `web/tools/logo_qmystic.py` | 163 | Sinh logo QMystic (bát quái + âm dương, nét kim loại QHome, vòng chữ Q) ra web/static. |
| `web/van_khan_api.py` | 57 | API Văn khấn: POST /api/van-khan. |
| `web/xem_ngay.py` | 396 | Xem ngày theo việc, dạng lịch tháng/năm: ghép Trạch Nhật (Hiệp Kỷ Biện Phương Thư) với tuổi người làm việc, |
| `web/xuat_md.py` | 426 | Xuất kết quả KHK thành một file Markdown để đọc và lưu trữ. |

File tĩnh trong `web/static/`: 68. Test: 198 hàm `test_` trong `web/tests/`.
