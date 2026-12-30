# Mã Rust: khk-bat-tu

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-bat-tu/` · State: current

## Tệp

Bát Tự (Tử Bình): tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, thần sát

- `rust/crates/khk-bat-tu/src/bang.rs`: Bảng chữ của phần bổ sung, sinh từ `bo_sung.py` (chép đúng từng chữ).
- `rust/crates/khk-bat-tu/src/bo_sung.rs`: Phần bổ sung cho lá Bát Tự: nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát. Bản Rust của `bo_sung.py` (theo 三命通會 quyển 1 đến 3); chỉ nêu "an ở đâu", không phán cát hung.
- `rust/crates/khk-bat-tu/src/can_chi.rs`: Can, chi, ngũ hành và cặp can chi, dùng chỉ số (can 0..10, chi 0..12).
- `rust/crates/khk-bat-tu/src/engine.rs`: Các operator Bát Tự của engine KHK (Run22504-28104), chép lại logic từ `*.py`. Bản Python nạp các tệp đó sau khi kiểm SHA-256; bản Rust biên dịch sẵn logic nên không đọc tệp lúc chạy.
- `rust/crates/khk-bat-tu/src/lib.rs`: Bát Tự (Tử Bình): tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát.
