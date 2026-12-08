# Web và API nhúng

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `web/` · Số file: 76 · Dấu nguồn: `f3f53c0a65e0` · State: current

## Các mục của web/README.md

- Chạy trên máy (`web/README.md:9`)
- Cấu hình (biến môi trường) (`web/README.md:17`)
- API (`web/README.md:41`)
- Nhúng vào trang khác (`web/README.md:67`)
- Chọn ngày dạng lịch (`web/README.md:79`)
- Hướng nhà (Bát Trạch) (`web/README.md:106`)
- Xuất file Markdown (`xuat_md.py`, `static/xuat-md.js`) (`web/README.md:110`)
- Lịch vạn niên (`web/README.md:120`)
- Chú giải ⓘ và Từ điển (`web/README.md:137`)
- Hướng dẫn cho người mới (`static/huong-dan.js`) (`web/README.md:145`)
- Chữ Hán: chạm để xem âm và nghĩa (`web/README.md:170`)
- Lá số: chế độ Gọn và Đủ sao (`web/README.md:182`)
- Lá số: Khôi, Việt, Hỏa, Linh có dấu ° (`web/README.md:186`)
- Mật mã gia đình 6 số (`web/README.md:190`)
- Phòng vệ trước tấn công từ ngoài (`web/README.md:194`)
- Giao diện và thẻ "Hôm nay theo KHK" (`web/README.md:210`)
  - Bố cục desktop từ 1.500 CSS px (`web/README.md:220`)
- Đưa cho cả nhà dùng (`web/README.md:236`)
- Gắn vào dashboard qhome.cloud (`web/README.md:244`)
- Kiểm tra (`web/README.md:248`)
- Trang "Về KHK" (`#ve-khk`) (`web/README.md:256`)

## Đường dẫn API thấy trong `web/server.py` (5)

- `/api/health`
- `/api/hom-nay`
- `/api/mon`
- `/api/trach-nhat/actions`
- `/api/xem-ngay/roles`

## Mã Python

| File | Dòng | Nội dung |
|---|---|---|
| `web/bat_trach.py` | 138 | Bát Trạch (hướng nhà) theo 陽宅十書 (Dương Trạch Thập Thư, đời Minh), bản chép trong 欽定古今圖書集成 博物彙編 |
| `web/han_viet.py` | 58 | Đọc tên thần sát, quan hệ can chi (chữ Hán) ra âm Hán Việt để hiện trên web. |
| `web/hom_nay.py` | 178 | "Hôm nay theo KHK": thông tin chung của canh giờ hiện tại cho thẻ trên dashboard. |
| `web/khk_api.py` | 170 | Lớp API mỏng của KHK: gọi đúng các CLI đã có trong skills/, không tính lại gì. |
| `web/lich_thang.py` | 268 | Lịch vạn niên dạng lịch tháng: mỗi ngày có dương lịch, âm lịch, can chi, nạp âm, tiết khí, trực, thần hoàng đạo |
| `web/phong_thuy_api.py` | 74 | API Phong thủy: POST /api/phong-thuy. |
| `web/server.py` | 542 | Máy chủ web + API nhúng của KHK. Chỉ dùng thư viện chuẩn Python (3.10+), không cần cài thêm gì. |
| `web/tools/gen_nguon.py` | 118 | Sinh web/static/nguon.json cho trang "Về KHK" từ sources/works.yaml, sources/thu_muc.yaml, web/nguon_khac.yaml, |
| `web/van_khan_api.py` | 57 | API Văn khấn: POST /api/van-khan. |
| `web/xem_ngay.py` | 396 | Xem ngày theo việc, dạng lịch tháng/năm: ghép Trạch Nhật (Hiệp Kỷ Biện Phương Thư) với tuổi người làm việc, |
| `web/xuat_md.py` | 420 | Xuất kết quả KHK thành một file Markdown để đọc và lưu trữ. |

File tĩnh trong `web/static/`: 44. Test: 139 hàm `test_` trong `web/tests/`.
