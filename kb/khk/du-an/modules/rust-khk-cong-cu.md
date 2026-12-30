# Mã Rust: khk-cong-cu

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-cong-cu/` · State: current

## Tệp

Công cụ của repo KHK: sinh dữ liệu nhúng từ YAML, kiểm sổ nguồn và kho tri thức

- `rust/crates/khk-cong-cu/src/doi_chieu.rs`: Bảng đối chiếu chéo giữa các sách: kiểm `doi_chieu.yaml` và dựng `docs/DOI_CHIEU_SACH.md`.
- `rust/crates/khk-cong-cu/src/duong.rs`: Chỗ để các tệp nguồn và tệp sinh ra, tính từ gốc repo.
- `rust/crates/khk-cong-cu/src/gia.rs`: Đọc YAML thành [`Value`] giữ thứ tự khóa, lấy giá trị gọn, và ghi JSON đúng kiểu các tệp đã có.
- `rust/crates/khk-cong-cu/src/kb.rs`: Trang KB của dự án (`kb/khk/du-an/`), dựng từ tệp trong repo: mỗi skill một trang, thêm các trang sổ nguồn, đối chiếu, thẻ, văn khấn, phong thủy, mã Rust, web, tài liệu và `INDEX.md`.
- `rust/crates/khk-cong-cu/src/main.rs`: Công cụ của repo KHK: sinh dữ liệu nhúng, kiểm sổ nguồn, thẻ, phong thủy, văn khấn, và kiểm câu trích với Wikisource.
- `rust/crates/khk-cong-cu/src/sinh.rs`: Danh sách tệp sinh từ dữ liệu gốc: ghi lại, hoặc kiểm tệp đã commit còn khớp.
- `rust/crates/khk-cong-cu/src/so_nguon.rs`: Sổ nguồn cổ thư: kiểm `works.yaml`, `thu_muc.yaml`, bằng chứng của từng nguồn, và dựng `nguon.json` cho trang `Về QMystic`.
- `rust/crates/khk-cong-cu/src/tri_thuc.rs`: Kiểm kho tri thức: thẻ cổ thư, phong thủy, văn khấn, Lục Nhâm.
- `rust/crates/khk-cong-cu/src/truc_tuyen.rs`: Tải lại trang Wikisource, kiểm từng câu trích trong kho dữ liệu còn đúng nguyên văn.
- `rust/crates/khk-cong-cu/src/tu_dien.rs`: Từ điển và bảng chữ Hán: kiểm hai tệp YAML ở `du-lieu/tu-dien`, dựng JSON cho giao diện.
- `rust/crates/khk-cong-cu/src/yaml.rs`: Đọc YAML thành [`Value`] giữ thứ tự khóa. `serde-saphyr` chỉ đọc vào kiểu có sẵn, không có kiểu giá trị chung; `serde_json::Value` thì sắp lại khóa, nên crate này có kiểu riêng.
