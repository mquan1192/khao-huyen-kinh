# Mã Rust: khk-tu-vi

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-tu-vi/` · State: current

## Tệp

Tử Vi Đẩu Số KHK: lá số gốc, sao phụ, độ sáng, đại hạn và lưu niên theo engine Run4304-6404

- `rust/crates/khk-tu-vi/src/can_chi.rs`: Can, chi và phép đếm cung. Chi là chỉ số 0 (Tý) .. 11 (Hợi); can là 0 (Giáp) .. 9 (Quý).
- `rust/crates/khk-tu-vi/src/do_sang.rs`: Độ sáng sao (廟旺) theo bảng 7 bậc của Toàn Thư quyển 2, bản Rust của `quanshu_brightness.py`.
- `rust/crates/khk-tu-vi/src/dong_co.rs`: Các toán tử Tử Vi của engine niêm phong, chuyển nguyên logic sang Rust.
- `rust/crates/khk-tu-vi/src/la_so.rs`: Lập lá số và dựng JSON đầu ra, theo `build()` của `tuvi_cli.py`.
- `rust/crates/khk-tu-vi/src/lib.rs`: Tử Vi Đẩu Số KHK: lá số gốc tất định, bản Rust của `tuvi_cli.py`.
- `rust/crates/khk-tu-vi/src/sao_phu.rs`: Tạp diệu và các vòng sao an ngoài engine, bản Rust của `sao_phu.py`.
- `rust/crates/khk-tu-vi/src/ten.rs`: Tên tiếng Việt và lời lưu ý, giống các bảng trong `tuvi_cli.py`.
