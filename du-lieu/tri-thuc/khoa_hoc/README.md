# Dữ liệu trang Khoa học

Dữ liệu của trang `/khoa-hoc`: số đo và nghiên cứu đặt cạnh lời sách. Quy tắc của trang: ba phần "Sách nói", "Đo được", "Nghiên cứu" để riêng, không cộng thành một điểm. Khi sách và số đo trái nhau thì hiện cả hai; việc liên quan tới sức khỏe và an toàn theo số đo.

## Nắng và gió (`nang_gio.yaml`)

Tính từ số liệu theo giờ của NASA POWER, 2022–2024, tại TP.HCM và Hà Nội, cho tám hướng tường. Đầu tệp ghi đơn vị và cách tính. Số liệu cho cả một vùng rộng, chưa kể nhà bên che.

## Nghiên cứu (`nghien_cuu.yaml`)

Mỗi môn có tình trạng (có cơ sở, có cơ sở một phần, không ủng hộ, chưa ai kiểm) và mã nguồn. Mỗi nguồn ghi mức đã đọc: phần chính, bản tóm tắt, hoặc qua trang thuật lại. "Chưa ai kiểm" nghĩa là chưa tìm thấy phép thử tới ngày 23/12/2026.

## Phiếu xem nhà (`phieu_nha.yaml`)

Mười hai mục tự kiểm. Mục có câu sách tương ứng thì trỏ tới mã câu trong `du-lieu/tri-thuc/phong_thuy/`.

## Thử mù lá số (`thu_mu.yaml`)

Mười hai câu, mỗi câu một lời ngắn cho từng chính tinh, viết lại từ 紫微斗數全書 quyển 2. Phần đã lược ghi ở đầu tệp. Bản viết lại do Claude làm, đã soát lại với câu Hán ngày 31/12/2026, chưa có người đọc duyệt.

Sửa YAML xong, chạy trong `rust/`: `cargo run -q -p khk-cong-cu -- sinh`.
