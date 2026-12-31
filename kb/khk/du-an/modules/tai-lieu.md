# Tài liệu dự án và cách kiểm

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `README.md`, `docs/`, `CLAUDE.md` · State: current

## (không có tiêu đề) (`README.md`)

- ✨ Dùng để làm gì
- 📚 Con số
- 🧠 Kỹ thuật nổi bật
- 🚦 Trạng thái
- 📸 Giao diện
- 🚀 Chạy thử
- 🛠️ Vận hành
- 📁 Cấu trúc
- ✅ Kiểm trước khi merge
- 📚 Tài liệu
- ⚠️ Giới hạn
- 📄 Giấy phép

## Bảng kiểm chứng KHK (`docs/KIEM_CHUNG.md`)

- Rà soát độc lập ngày 2026-11-24
- Lịch và tiết khí (`skills/khk-lich`)
- Âm lịch Việt Nam (`skills/khk-tu-vi/scripts/vn_lunar.py`)
- Bát Tự (`skills/khk-bat-tu`)
- Tử Vi (`skills/khk-tu-vi`)
- Lục Hào (`skills/khk-luc-hao`)
- Mai Hoa Dịch Số (`skills/khk-mai-hoa`)
- Trạch Nhật (`skills/khk-trach-nhat`)
- Thẻ cổ thư (`knowledge`)
- Kỳ Môn Độn Giáp (`skills/khk-tam-thuc`)
- Thái Ất (`skills/khk-tam-thuc`)
- Thất Chính Tứ Dư (`skills/khk-tam-thuc`)
- Bát Trạch (`web/bat_trach.py`, thêm ngày 2026-11-25)
- Cách chạy lại các đối chiếu

## Kỹ thuật của QMystic (KHK) (`docs/KY_THUAT.md`)

- Bản Python cũ
- Lệnh `khk` và skill cho Claude
- Web và API
- Dữ liệu trong `du-lieu/`
- KB dự án và bộ skill cho Claude Code

## Gói hỏi Fable: thành môn, linh thần (Huyền Không) (`docs/doi_chieu/FABLE_HOI_THANH_MON_THUY_PHAP.md`)

- Câu 1 (chính). Linh thần của vận 5: 卷一 và 卷五 nói khác nhau
- Câu 2 (xác nhận). Hai câu "sao nào đến thủy khẩu" trong 沈氏
- Câu 3 (xác nhận). Số 5 ở cung thành môn, và các lỗi trong bảng 卷四
- Câu 4 (xác nhận). 天玉經內傳 thuộc phái nào

## Kết quả Fable: thành môn, linh thần (12/12/2026) (`docs/doi_chieu/FABLE_KET_QUA_THANH_MON_THUY_PHAP.md`)

- Câu 1. Linh thần của vận 5
- Câu 2. Hai câu "sao nào đến thủy khẩu"
- Câu 3. Số 5 ở cung thành môn, và các lỗi trong bảng 卷四
- Câu 4. 天玉經內傳 thuộc phái nào
- Điều kiện và giới hạn
- Kết luận

## Huyền Không: thành môn và thủy pháp, đối chiếu phiếu nhiều sách (`docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md`)

- 1. Thành môn (城門)
- 2. Linh thần, chính thần (零神 正神)
- 3. Thủy khẩu (水口)
- 4. Thủy pháp (水法)
- 5. Điểm lệch sau khi đọc trọn đoạn gốc

## Trạng thái KHK: bản Python ở qhome.cloud/khk/ (`docs/luu-tru/TRANG_THAI-python.md`)

- Đợt 17/12/2026 20:26: `824e833` lên máy chủ (QMystic)
- Đợt 16/12/2026 18:06: `2a78e25` lên máy chủ (kính lỏng)
- Đợt 15/12/2026 21:44: `b8a0344` lên máy chủ (audit Q Kit)
- Đợt 13/12/2026 23:28: mở công khai, không hỏi mật mã
- Đợt 12/12/2026 11:29: `88aa6dc` lên máy chủ (Thước Lỗ Ban, Huyền Không thủy pháp và sao tháng, hướng dẫn đọc Kỳ Môn)
- Đợt 11/12/2026 16:05: `79aad5a` lên máy chủ (Kỳ Môn siêu thần tiếp khí, hướng dẫn đọc theo thứ tự)
- Đợt 11/12/2026 13:55: `8ccfe93` lên máy chủ (KHK làm thay `almanac-widget`)
- Đợt 11/12/2026 01:02: `9a23d04` lên máy chủ (sửa lỗi audit 10/12)
- Đợt 09/12/2026 23:04: `9c054e7` lên máy chủ (R2 câu chữ)
- Đợt 09/12/2026 tối: `bd0a728` lên máy chủ (K-14: nút 典 lui khi cuộn)
- Đợt 09/12/2026: `5d65d66` lên máy chủ (R3: phím mũi tên, link bỏ qua, màu son)
- Đợt 08/12/2026: `372ed6b` lên máy chủ (sửa lỗi sau review)
- Đợt 03/12/2026: `44a4959` lên máy chủ (mở kho tàng, chuyển trang êm)
- Đợt 02/12/2026: `c6ea1ff` lên máy chủ
- 1. Bản đang chạy
- 2. Đợt 25–26/11/2026: dễ hiểu cho người mới
- 3. Kiểm tra đã chạy
- 4. Việc còn mở
- 5. Cách đưa một bản mới lên

## QMystic: giao diện mới trên máy chủ Rust (chặng R4) (`docs/rust/GIAO_DIEN.md`)

- 1. Mục tiêu và phạm vi
- 2. Bố cục (theo D2, gần cấu trúc cũ)
- 3. Kiến trúc
- 4. Hệ thiết kế (theo D2)
- 5. Ngân sách và cách đo
- 6. Kiểm
- 7. Chia việc
- 8. Ghi chú khi làm R4a
- 9. Ghi chú khi làm R4c (Chọn ngày, Lịch, Văn khấn)
- 10. Ghi chú khi làm R4e (Từ điển, Hỏi một việc, Công cụ khác, Về QMystic)
- 11. Ghi chú khi làm R4b (Lá số)
- 12. Ghi chú khi làm R4d (Phong thủy)
- 13. Ghi chú khi làm R4f
- 14. Hợp tuổi và Nhắc ngày (22/12/2026)
- 15. Đại Lục Nhâm (22/12/2026)
- 16. Bốn tính năng từ đợt đọc sách 22/12/2026
- 17. Khuôn mặt (22/12/2026)
- 18. Tiếng Anh và tiếng Nhật (22/12/2026)
- 19. Khoa học (23/12/2026)
- 20. Hướng dẫn và giải nghĩa (23/12/2026)
- 21. Ô ngày giờ và "Không rõ giờ sinh" (25/12/2026)
- 22. Màn thấp: 1920×1080 zoom 150% (26/12/2026)
- 23. Đăng nhập (30/12/2026)
- 24. Quy ước sau đợt audit Q Kit 4.2 (30/12/2026)
- 25. Safari và Firefox (30/12/2026)
- 26. Hôm nay của tôi (31/12/2026)

## Đề xuất: chuyển QMystic (KHK) sang Rust và làm lại giao diện (`docs/rust/KE_HOACH.md`)

- 1. Mục đích và phạm vi
- 2. Hiện trạng (số đo ngày 19/12/2026)
- 3. Kiến trúc đề xuất
- 4. Cách kiểm tương đương
- 5. Thiết kế lại giao diện
- 6. Triển khai
- 7. Lộ trình
- 8. Rủi ro
- 9. Điểm cần anh quyết

## Khác biệt có chủ ý giữa bản Rust và bản Python (`docs/rust/KHAC_BIET.md`)

- Máy chủ web

## Phát hành và cài đặt `khk-web` (`docs/rust/PHAT_HANH.md`)

- 1. Một bản phát hành gồm gì
- 2. Ba job của workflow
- 3. Việc chủ dự án cần làm một lần
- 4. Cắt một bản phát hành
- 5. Cài trên máy chủ
- 6. Quay về bản trước
- 7. Trên LXC `web` (mystic.qhome.cloud)
- 8. Kiểm thử đã chạy (19/12/2026)
- 9. Bản Python cất trên R2

## Tiến độ chuyển KHK sang Rust (`docs/rust/TRANG_THAI.md`)

- Số đo
- Cách chạy
- Bộ mẫu đóng băng
- Số đo máy chủ web
