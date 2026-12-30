# Mã Rust: khk-van-menh

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-van-menh/` · State: current

## Tệp

Sổ vận mệnh cá nhân: ghép lá Tử Vi, Bát Tự, lời sách và nhật ký

- `rust/crates/khk-van-menh/src/lib.rs`: Sổ vận mệnh cá nhân KHK: bản Rust của `so_van_menh.py`.
- `rust/crates/khk-van-menh/src/markdown.rs`: Sổ Markdown cho người đọc (`render_md` của bản Python): mã máy đổi thành lời thường, can chi đọc tiếng Việt kèm chữ Hán, ngày viết dd/mm/yyyy. Chỉ đổi cách viết; số liệu giữ như JSON.
- `rust/crates/khk-van-menh/src/nhat_ky.rs`: Nhật ký: đọc (`_journal`) và đặt cạnh vận hạn đang chạy (`_align`), không chấm điểm.
- `rust/crates/khk-van-menh/src/py.rs`: Cách Python đọc và in giá trị JSON mà Sổ vận mệnh cần: `str()`, `repr()`, `bool()`, `strip()`, `strptime(..., "%Y-%m-%d")`.
- `rust/crates/khk-van-menh/src/the.rs`: Chọn thẻ lời sách hợp với lá số (`_cards` của bản Python).
