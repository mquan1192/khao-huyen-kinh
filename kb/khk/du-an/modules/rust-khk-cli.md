# Mã Rust: khk-cli

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-cli/` · State: current

## Tệp

Lệnh `khk`: cùng đầu vào, đầu ra JSON với các CLI Python của skill KHK

- `rust/crates/khk-cli/src/am_lich.rs`: `khk am-lich`: lệnh dò dùng cho bộ ca mẫu, gọi thẳng các hàm âm lịch.
- `rust/crates/khk-cli/src/bat_tu.rs`: `khk bat-tu`: cùng hợp đồng với `bat_tu_cli.py`.
- `rust/crates/khk-cli/src/dich_chung.rs`: Phần chung của `khk luc-hao` và `khk mai-hoa`: cách Python đổi giá trị JSON sang chuỗi, kiểu lỗi của hai CLI (`DichError`, `ValueError` bắt ở `main()`, ngoại lệ không bắt) và tứ trụ từ `cast_time`.
- `rust/crates/khk-cli/src/lib.rs`: Lệnh `khk`: mỗi môn của KHK là một lệnh con.
- `rust/crates/khk-cli/src/lich.rs`: `khk lich`: cùng hợp đồng với `lich_cli.py`.
- `rust/crates/khk-cli/src/luc_hao.rs`: `khk luc-hao`: cùng hợp đồng với `luc_hao_cli.py`.
- `rust/crates/khk-cli/src/mai_hoa.rs`: `khk mai-hoa`: cùng hợp đồng với `mai_hoa_cli.py`.
- `rust/crates/khk-cli/src/main.rs`: Lệnh `khk`: mỗi môn của KHK là một lệnh con.
- `rust/crates/khk-cli/src/py.rs`: Đọc giá trị JSON theo đúng cách các CLI Python của KHK đọc (`float()`, `int()`, `strptime`).
- `rust/crates/khk-cli/src/tam_thuc.rs`: `khk tam-thuc`: cùng hợp đồng với `tam_thuc_cli.py`.
- `rust/crates/khk-cli/src/trach_nhat.rs`: `khk trach-nhat`: cùng hợp đồng với `trach_nhat_cli.py`.
- `rust/crates/khk-cli/src/tri_thuc.rs`: `khk phong-thuy`, `khk van-khan`, `khk the-co-thu`: bản Rust của `phong_thuy_api.py`, `van_khan_api.py` và `cards.py` (crate `khk-tri-thuc`).
- `rust/crates/khk-cli/src/tu_vi.rs`: `khk tu-vi`: cùng hợp đồng với `tuvi_cli.py`.
- `rust/crates/khk-cli/src/van_menh.rs`: `khk van-menh`: cùng hợp đồng với `so_van_menh.py`.
