# Tài liệu dự án và cách kiểm

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `README.md`, `docs/`, `CLAUDE.md`, `migration_tools/verify_source.py` · Số file: 22 · Dấu nguồn: `e62905652fe1` · State: current

## README (`README.md`)

- ✨ Dùng để làm gì (`README.md:21`)
- 📸 Ảnh màn hình (`README.md:35`)
- 📚 Con số (`README.md:52`)
- 🧱 Kỹ thuật (`README.md:65`)
- Skill cho Claude (ngoài gói niêm phong) (`README.md:73`)
- Web và API nhúng (`README.md:93`)
- Sổ nguồn cổ thư (`README.md:103`)
- Thẻ tri thức cổ thư (`README.md:109`)
- Văn khấn (`README.md:113`)
- Phong thủy (`README.md:117`)
- KB dự án và bộ skill cho Claude Code (`README.md:123`)
- Kiểm tra trước khi merge (thay cho CI) (`README.md:135`)
- Giấy phép (`README.md:154`)

## Đối chiếu chéo giữa các sách (`docs/DOI_CHIEU_SACH.md`)

- Tóm tắt (`docs/DOI_CHIEU_SACH.md:11`)
- Bát Tự (`docs/DOI_CHIEU_SACH.md:72`)
- Tử Vi (`docs/DOI_CHIEU_SACH.md:421`)
- Lục Hào (`docs/DOI_CHIEU_SACH.md:449`)
- Chọn ngày (`docs/DOI_CHIEU_SACH.md:565`)
- Kỳ Môn (`docs/DOI_CHIEU_SACH.md:684`)
- Lục Nhâm (`docs/DOI_CHIEU_SACH.md:838`)
- Thái Ất (`docs/DOI_CHIEU_SACH.md:942`)
- Thất Chính Tứ Dư (`docs/DOI_CHIEU_SACH.md:986`)
- Hướng nhà (`docs/DOI_CHIEU_SACH.md:1022`)
- Sách đã dùng để đối chiếu (`docs/DOI_CHIEU_SACH.md:1134`)
- Môn chưa đối chiếu chéo được (`docs/DOI_CHIEU_SACH.md:1183`)
- Sách có bản công khai nhưng chưa góp được vào phép tính (`docs/DOI_CHIEU_SACH.md:1191`)
- Sách nền đã đọc mà chưa có điểm chung với phép tính (`docs/DOI_CHIEU_SACH.md:1197`)
- Sách chưa có bản công khai (`docs/DOI_CHIEU_SACH.md:1210`)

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

- Đợt 17/12/2026 20:26: `824e833` lên máy chủ (QMystic) (`docs/TRANG_THAI.md:5`)
- Đợt 16/12/2026 18:06: `2a78e25` lên máy chủ (kính lỏng) (`docs/TRANG_THAI.md:23`)
- Đợt 15/12/2026 21:44: `b8a0344` lên máy chủ (audit Q Kit) (`docs/TRANG_THAI.md:44`)
- Đợt 13/12/2026 23:28: mở công khai, không hỏi mật mã (`docs/TRANG_THAI.md:71`)
- Đợt 12/12/2026 11:29: `88aa6dc` lên máy chủ (Thước Lỗ Ban, Huyền Không thủy pháp và sao tháng, hướng dẫn đọc Kỳ Môn) (`docs/TRANG_THAI.md:80`)
- Đợt 11/12/2026 16:05: `79aad5a` lên máy chủ (Kỳ Môn siêu thần tiếp khí, hướng dẫn đọc theo thứ tự) (`docs/TRANG_THAI.md:97`)
- Đợt 11/12/2026 13:55: `8ccfe93` lên máy chủ (KHK làm thay `almanac-widget`) (`docs/TRANG_THAI.md:108`)
- Đợt 11/12/2026 01:02: `9a23d04` lên máy chủ (sửa lỗi audit 10/12) (`docs/TRANG_THAI.md:117`)
- Đợt 09/12/2026 23:04: `9c054e7` lên máy chủ (R2 câu chữ) (`docs/TRANG_THAI.md:128`)
- Đợt 09/12/2026 tối: `bd0a728` lên máy chủ (K-14: nút 典 lui khi cuộn) (`docs/TRANG_THAI.md:141`)
- Đợt 09/12/2026: `5d65d66` lên máy chủ (R3: phím mũi tên, link bỏ qua, màu son) (`docs/TRANG_THAI.md:149`)
- Đợt 08/12/2026: `372ed6b` lên máy chủ (sửa lỗi sau review) (`docs/TRANG_THAI.md:161`)
- Đợt 03/12/2026: `44a4959` lên máy chủ (mở kho tàng, chuyển trang êm) (`docs/TRANG_THAI.md:178`)
- Đợt 02/12/2026: `c6ea1ff` lên máy chủ (`docs/TRANG_THAI.md:185`)
- 1. Bản đang chạy (`docs/TRANG_THAI.md:192`)
- 2. Đợt 25–26/11/2026: dễ hiểu cho người mới (`docs/TRANG_THAI.md:379`)
- 3. Kiểm tra đã chạy (`docs/TRANG_THAI.md:394`)
- 4. Việc còn mở (`docs/TRANG_THAI.md:700`)
- 5. Cách đưa một bản mới lên (`docs/TRANG_THAI.md:716`)

## Gói hỏi Fable: thành môn, linh thần (Huyền Không) (`docs/doi_chieu/FABLE_HOI_THANH_MON_THUY_PHAP.md`)

- Câu 1 (chính). Linh thần của vận 5: 卷一 và 卷五 nói khác nhau (`docs/doi_chieu/FABLE_HOI_THANH_MON_THUY_PHAP.md:12`)
- Câu 2 (xác nhận). Hai câu "sao nào đến thủy khẩu" trong 沈氏 (`docs/doi_chieu/FABLE_HOI_THANH_MON_THUY_PHAP.md:27`)
- Câu 3 (xác nhận). Số 5 ở cung thành môn, và các lỗi trong bảng 卷四 (`docs/doi_chieu/FABLE_HOI_THANH_MON_THUY_PHAP.md:41`)
- Câu 4 (xác nhận). 天玉經內傳 thuộc phái nào (`docs/doi_chieu/FABLE_HOI_THANH_MON_THUY_PHAP.md:62`)

## Kết quả Fable: thành môn, linh thần (12/12/2026) (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md`)

- Câu 1. Linh thần của vận 5 (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md:14`)
- Câu 2. Hai câu "sao nào đến thủy khẩu" (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md:54`)
- Câu 3. Số 5 ở cung thành môn, và các lỗi trong bảng 卷四 (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md:67`)
- Câu 4. 天玉經內傳 thuộc phái nào (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md:98`)
- Điều kiện và giới hạn (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md:111`)
- Kết luận (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md:116`)

## Huyền Không: thành môn và thủy pháp, đối chiếu phiếu nhiều sách (`docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md`)

- 1. Thành môn (城門) (`docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md:17`)
- 2. Linh thần, chính thần (零神 正神) (`docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md:76`)
- 3. Thủy khẩu (水口) (`docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md:114`)
- 4. Thủy pháp (水法) (`docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md:162`)
- 5. Điểm lệch sau khi đọc trọn đoạn gốc (`docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md:207`)

## QMystic: giao diện mới trên máy chủ Rust (chặng R4) (`docs/rust/GIAO_DIEN.md`)

- 1. Mục tiêu và phạm vi (`docs/rust/GIAO_DIEN.md:7`)
- 2. Bố cục (theo D2, gần cấu trúc cũ) (`docs/rust/GIAO_DIEN.md:14`)
- 3. Kiến trúc (`docs/rust/GIAO_DIEN.md:43`)
- 4. Hệ thiết kế (theo D2) (`docs/rust/GIAO_DIEN.md:70`)
- 5. Ngân sách và cách đo (`docs/rust/GIAO_DIEN.md:86`)
- 6. Kiểm (`docs/rust/GIAO_DIEN.md:101`)
- 7. Chia việc (`docs/rust/GIAO_DIEN.md:109`)
- 8. Ghi chú khi làm R4a (`docs/rust/GIAO_DIEN.md:122`)
- 9. Ghi chú khi làm R4c (Chọn ngày, Lịch, Văn khấn) (`docs/rust/GIAO_DIEN.md:132`)
- 10. Ghi chú khi làm R4e (Từ điển, Hỏi một việc, Công cụ khác, Về QMystic) (`docs/rust/GIAO_DIEN.md:142`)
- 11. Ghi chú khi làm R4b (Lá số) (`docs/rust/GIAO_DIEN.md:152`)
- 12. Ghi chú khi làm R4d (Phong thủy) (`docs/rust/GIAO_DIEN.md:160`)
- 13. Ghi chú khi làm R4f (`docs/rust/GIAO_DIEN.md:169`)
- 14. Hợp tuổi và Nhắc ngày (22/12/2026) (`docs/rust/GIAO_DIEN.md:185`)
- 15. Đại Lục Nhâm (22/12/2026) (`docs/rust/GIAO_DIEN.md:195`)
- 16. Bốn tính năng từ đợt đọc sách 22/12/2026 (`docs/rust/GIAO_DIEN.md:204`)

## Đề xuất: chuyển QMystic (KHK) sang Rust và làm lại giao diện (`docs/rust/KE_HOACH.md`)

- 1. Mục đích và phạm vi (`docs/rust/KE_HOACH.md:7`)
- 2. Hiện trạng (số đo ngày 19/12/2026) (`docs/rust/KE_HOACH.md:21`)
- 3. Kiến trúc đề xuất (`docs/rust/KE_HOACH.md:42`)
- 4. Cách kiểm tương đương (`docs/rust/KE_HOACH.md:70`)
- 5. Thiết kế lại giao diện (`docs/rust/KE_HOACH.md:79`)
- 6. Triển khai (`docs/rust/KE_HOACH.md:91`)
- 7. Lộ trình (`docs/rust/KE_HOACH.md:98`)
- 8. Rủi ro (`docs/rust/KE_HOACH.md:111`)
- 9. Điểm cần anh quyết (`docs/rust/KE_HOACH.md:121`)

## Khác biệt có chủ ý giữa bản Rust và bản Python (`docs/rust/KHAC_BIET.md`)

- Máy chủ web (`docs/rust/KHAC_BIET.md:25`)

## Phát hành và cài đặt `khk-web` (`docs/rust/PHAT_HANH.md`)

- 1. Một bản phát hành gồm gì (`docs/rust/PHAT_HANH.md:7`)
- 2. Ba job của workflow (`docs/rust/PHAT_HANH.md:23`)
- 3. Việc chủ dự án cần làm một lần (`docs/rust/PHAT_HANH.md:37`)
- 4. Cắt một bản phát hành (`docs/rust/PHAT_HANH.md:49`)
- 5. Cài trên máy chủ (`docs/rust/PHAT_HANH.md:58`)
- 6. Quay về bản trước (`docs/rust/PHAT_HANH.md:92`)
- 7. Trên LXC `web` (qmystic.qhome.cloud) (`docs/rust/PHAT_HANH.md:108`)
- 8. Kiểm thử đã chạy (19/12/2026) (`docs/rust/PHAT_HANH.md:142`)
- 9. Bản Python cất trên R2 (`docs/rust/PHAT_HANH.md:157`)

## Tiến độ chuyển KHK sang Rust (`docs/rust/TRANG_THAI.md`)

- Số đo (`docs/rust/TRANG_THAI.md:35`)
- Cách chạy (`docs/rust/TRANG_THAI.md:52`)
- Bộ mẫu đóng băng (`docs/rust/TRANG_THAI.md:64`)
- Số đo máy chủ web (`docs/rust/TRANG_THAI.md:79`)

## Kiểm trước khi merge

Bốn bước trong `README.md`, mục "Kiểm tra trước khi merge". Bước 2 (pytest) có kiểm KB còn khớp repo.
