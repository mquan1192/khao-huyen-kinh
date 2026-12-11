# Tài liệu dự án và cách kiểm

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `README.md`, `docs/`, `CLAUDE.md`, `migration_tools/verify_source.py` · Số file: 6 · Dấu nguồn: `dfa17472a621` · State: current

## Khảo Huyền Kinh — GitHub source tree (`README.md`)

- Skills (outside the sealed package) (`README.md:11`)
- Web và API nhúng (`README.md:31`)
- Sổ nguồn cổ thư (`README.md:41`)
- Thẻ tri thức cổ thư (`README.md:47`)
- Văn khấn (`README.md:51`)
- Phong thủy (`README.md:55`)
- KB dự án và bộ skill cho Claude Code (`README.md:61`)
- Kiểm tra trước khi merge (thay cho CI) (`README.md:73`)

## Đối chiếu chéo giữa các sách (`docs/DOI_CHIEU_SACH.md`)

- Tóm tắt (`docs/DOI_CHIEU_SACH.md:11`)
- Bát Tự (`docs/DOI_CHIEU_SACH.md:58`)
- Tử Vi (`docs/DOI_CHIEU_SACH.md:389`)
- Lục Hào (`docs/DOI_CHIEU_SACH.md:417`)
- Chọn ngày (`docs/DOI_CHIEU_SACH.md:484`)
- Kỳ Môn (`docs/DOI_CHIEU_SACH.md:593`)
- Thái Ất (`docs/DOI_CHIEU_SACH.md:701`)
- Thất Chính Tứ Dư (`docs/DOI_CHIEU_SACH.md:745`)
- Hướng nhà (`docs/DOI_CHIEU_SACH.md:781`)
- Sách đã dùng để đối chiếu (`docs/DOI_CHIEU_SACH.md:827`)
- Môn chưa đối chiếu chéo được (`docs/DOI_CHIEU_SACH.md:860`)
- Sách có bản công khai nhưng chưa góp được vào phép tính (`docs/DOI_CHIEU_SACH.md:867`)
- Sách nền đã đọc mà chưa có điểm chung với phép tính (`docs/DOI_CHIEU_SACH.md:873`)
- Sách chưa có bản công khai (`docs/DOI_CHIEU_SACH.md:886`)

## Bảng kiểm chứng KHK (`docs/KIEM_CHUNG.md`)

- Rà soát độc lập ngày 2026-11-24 (`docs/KIEM_CHUNG.md:11`)
- Lịch và tiết khí (`skills/khk-lich`) (`docs/KIEM_CHUNG.md:36`)
- Âm lịch Việt Nam (`skills/khk-tu-vi/scripts/vn_lunar.py`) (`docs/KIEM_CHUNG.md:49`)
- Bát Tự (`skills/khk-bat-tu`) (`docs/KIEM_CHUNG.md:66`)
- Tử Vi (`skills/khk-tu-vi`) (`docs/KIEM_CHUNG.md:95`)
- Lục Hào (`skills/khk-luc-hao`) (`docs/KIEM_CHUNG.md:150`)
- Mai Hoa Dịch Số (`skills/khk-mai-hoa`) (`docs/KIEM_CHUNG.md:163`)
- Trạch Nhật (`skills/khk-trach-nhat`) (`docs/KIEM_CHUNG.md:171`)
- Thẻ cổ thư (`knowledge`) (`docs/KIEM_CHUNG.md:213`)
- Kỳ Môn Độn Giáp (`skills/khk-tam-thuc`) (`docs/KIEM_CHUNG.md:219`)
- Thái Ất (`skills/khk-tam-thuc`) (`docs/KIEM_CHUNG.md:244`)
- Thất Chính Tứ Dư (`skills/khk-tam-thuc`) (`docs/KIEM_CHUNG.md:262`)
- Bát Trạch (`web/bat_trach.py`, thêm ngày 2026-11-25) (`docs/KIEM_CHUNG.md:289`)
- Cách chạy lại các đối chiếu (`docs/KIEM_CHUNG.md:297`)

## Trạng thái KHK (web và bản đang chạy) (`docs/TRANG_THAI.md`)

- Đợt 11/12/2026 16:05: `79aad5a` lên máy chủ (Kỳ Môn siêu thần tiếp khí, hướng dẫn đọc theo thứ tự) (`docs/TRANG_THAI.md:5`)
- Đợt 11/12/2026 13:55: `8ccfe93` lên máy chủ (KHK làm thay `almanac-widget`) (`docs/TRANG_THAI.md:16`)
- Đợt 11/12/2026 01:02: `9a23d04` lên máy chủ (sửa lỗi audit 10/12) (`docs/TRANG_THAI.md:25`)
- Đợt 09/12/2026 23:04: `9c054e7` lên máy chủ (R2 câu chữ) (`docs/TRANG_THAI.md:36`)
- Đợt 09/12/2026 tối: `bd0a728` lên máy chủ (K-14: nút 典 lui khi cuộn) (`docs/TRANG_THAI.md:49`)
- Đợt 09/12/2026: `5d65d66` lên máy chủ (R3: phím mũi tên, link bỏ qua, màu son) (`docs/TRANG_THAI.md:57`)
- Đợt 08/12/2026: `372ed6b` lên máy chủ (sửa lỗi sau review) (`docs/TRANG_THAI.md:69`)
- Đợt 03/12/2026: `44a4959` lên máy chủ (mở kho tàng, chuyển trang êm) (`docs/TRANG_THAI.md:86`)
- Đợt 02/12/2026: `c6ea1ff` lên máy chủ (`docs/TRANG_THAI.md:93`)
- 1. Bản đang chạy (`docs/TRANG_THAI.md:100`)
- 2. Đợt 25–26/11/2026: dễ hiểu cho người mới (`docs/TRANG_THAI.md:281`)
- 3. Kiểm tra đã chạy (`docs/TRANG_THAI.md:296`)
- 4. Việc còn mở (`docs/TRANG_THAI.md:602`)
- 5. Cách đưa một bản mới lên (`docs/TRANG_THAI.md:621`)

## Kiểm trước khi merge

Bốn bước trong `README.md`, mục "Kiểm tra trước khi merge". Bước 2 (pytest) có kiểm KB còn khớp repo.
