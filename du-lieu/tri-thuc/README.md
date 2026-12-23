# Thẻ tri thức cổ thư (GĐ3)

`cards.yaml` gồm các "thẻ": mỗi thẻ là **một đoạn nguyên văn ngắn** trong cổ thư, kèm bản dịch Việt, nguồn và vị trí. Skill Tử Vi và Bát Tự dùng thẻ để trả lời câu "sách nói gì, ở đâu".

- **Nguyên văn**: chép đúng từng chữ từ bản Wikisource (kể cả chỗ bản chép trộn chữ giản thể), không sửa. `khk-cong-cu -- truc-tuyen` (chạy trong `rust/`) tải lại trang và kiểm từng câu; lần kiểm 11/12/2026: 165/165 khớp.
- **Bản dịch**: do Claude dịch sát nghĩa, đã rà lượt hai ngày 2026-11-25 (sửa 12 thẻ) và lượt ba ngày 11/12/2026 (sửa 3 thẻ, xem `translation.revised_3`), **chưa có người hiệu đính** (`translation.reviewed: false`). Chỗ khó ghi "(dịch tạm)" hoặc "(dịch thoát)". Khi trích cho người dùng phải để nguyên văn Hán bên cạnh.
- **Nguồn**: `source_id` trỏ vào `du-lieu/so-nguon/works.yaml`. Hiện có 32 thẻ Tử Vi (諸星問答論, Toàn Thư quyển 1) và 27 thẻ Bát Tự: 13 thẻ 淵海子平, 10 thẻ nhật chủ theo 滴天髓 天干論 (mỗi can ngày một bài), và 4 thẻ nguyên lý từ 滴天髓闡微, 珞琭子三命消息賦註, 李虛中命書, 神峰通考. Hai bộ Tứ Khố không chấm câu nên thẻ ghi `unpunctuated: true`. Thêm 106 thẻ `dieu_hau` từ 窮通寶鑑: câu mở đầu của từng can ngày theo từng tháng sinh (khóa dạng `甲日寅月`; tháng tính theo tiết, 正月 là tháng Dần). Riêng Ất tháng Sửu bản chép không có câu mở; Đinh tháng Thân và tháng Tý dùng câu chung của mùa. Sổ vận mệnh hiện thẻ này như lời sách chung, KHK không tự chọn dụng thần.
- **Ranh giới**: thẻ là lời sách, không phải kết luận của KHK về một lá số. Không ghép thẻ thành lời phán.

Tra nhanh: `echo '{"key":["紫微","七殺"]}' | khk the-co-thu --input -`

Sửa YAML xong, chạy trong `rust/`: `cargo run -q -p khk-cong-cu -- sinh` để ghi lại dữ liệu nhúng, rồi `cargo run -q -p khk-cong-cu -- kiem`.

Bộ mẫu và lời sách Đại Lục Nhâm ở [`luc_nham/`](luc_nham/README.md).

114 lá số mẫu trong bản khắc Tử Vi Đẩu Số Toàn Thư ở [`tu_vi/`](tu_vi/README.md).

Bảng 60 ngày × 12 tháng của 諏吉寶鏡圖 ở [`trach_nhat/`](trach_nhat/README.md).

Bản đồ khuôn mặt theo tuổi và mười hai cung ở [`tuong_phap/`](tuong_phap/README.md).

Giải mộng, điềm lạ theo giờ và Tiểu Lục Nhâm ở [`tap_chiem/`](tap_chiem/README.md).

Số đo nắng gió, nghiên cứu, phiếu xem nhà và lời thử mù của trang Khoa học ở [`khoa_hoc/`](khoa_hoc/README.md).
