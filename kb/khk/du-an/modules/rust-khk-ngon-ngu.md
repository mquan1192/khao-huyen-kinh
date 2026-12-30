# Mã Rust: khk-ngon-ngu

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-ngon-ngu/` · State: current

## Tệp

Dịch trang và đoạn HTML của QMystic sang tiếng Anh, tiếng Nhật bằng bảng câu (du-lieu/ngon-ngu)

- `rust/crates/khk-ngon-ngu/src/bang.rs`: Bảng câu, đọc một lần từ các tệp `du-lieu/ngon-ngu/*.tsv` nhúng lúc build.
- `rust/crates/khk-ngon-ngu/src/chu.rs`: Dịch một đoạn chữ: tra cả đoạn, tách câu, khớp câu mẫu, tách vế, ghép tên riêng.
- `rust/crates/khk-ngon-ngu/src/html.rs`: Đi qua HTML do `khk-giao-dien` dựng (thẻ đóng đủ, giá trị thuộc tính luôn trong nháy kép) và dịch phần chữ. Mọi chữ dịch được thoát lại trước khi ghi.
- `rust/crates/khk-ngon-ngu/src/lib.rs`: Tiếng Anh và tiếng Nhật cho `QMystic`.
