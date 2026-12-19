# Tiến độ chuyển KHK sang Rust

Kế hoạch: [KE_HOACH.md](KE_HOACH.md). Khác biệt có chủ ý: [KHAC_BIET.md](KHAC_BIET.md). Chủ dự án chọn thứ tự "Rust trước, giao diện sau" và cho tự merge các PR của đợt Rust khi kiểm đạt (19/12/2026). Deploy chờ duyệt một lượt cuối.

| Chặng | Phần | Trạng thái | Bộ ca mẫu | PR |
|---|---|---|---|---|
| R0 | Skill Rust, kế hoạch | Xong |  | #156 |
| R1 | Workspace `rust/`, lệnh `khk`, `golden.py`, CI `rust.yml` | Xong |  | #157 |
| R2 | Lịch (`khk-lich`, `khk lich`) | Xong | 4.187 ca: 4.186 khớp, 1 khác biệt đã biết | #157 |
| R2 | Âm lịch Việt (`khk_lich::am_lich`, dùng chung cho Tử Vi, Mai Hoa, Trạch Nhật) | Xong | 94.607 ca (mọi ngày 1900-2100, đổi ngược từng tháng): khớp hết | #158 |
| R2 | Bát Tự (`khk-bat-tu`, `khk bat-tu`) | Xong | 2.830 ca: 2.828 khớp, 2 khác biệt đã biết | #160 |
| R2 | Tử Vi (`khk-tu-vi`, `khk tu-vi`) | Xong | 3.694 ca: 3.693 khớp, 1 khác biệt đã biết | #160 |
| R2 | Lục Hào, Mai Hoa (`khk-dich`, `khk luc-hao`, `khk mai-hoa`) | Xong | Lục Hào 6.527 ca: 6.525 khớp, 2 khác biệt đã biết; Mai Hoa 4.207 ca: 4.206 khớp, 1 khác biệt đã biết | #159 |
| R2 | Trạch Nhật | Chưa | | |
| R2 | Tam Thức: Kỳ Môn, Thái Ất, Thất Chính (`khk-tam-thuc`, `khk tam-thuc`) | Xong | 4.971 ca: 4.970 khớp, 1 khác biệt đã biết | #160 |
| R2 | Sổ vận mệnh | Chưa | | |
| R2 | Phong thủy, văn khấn, thẻ cổ thư | Chưa | | |
| R3 | Máy chủ `khk-web` | Chưa | | |
| R4 | Mockup, giao diện mới | Chưa | | |
| R5 | Phát hành, gỡ bản Python, prompt deploy | Chưa | | |

## Số đo

Trong container, 19/12/2026, bản build release:

| Phép đo | Python | Rust |
|---|---|---|
| Một lệnh `lich pillars` (chạy tiến trình mới, trung bình 20 lần) | 81 ms | 1,7 ms |
| 4.187 ca `lich` trong một tiến trình |  | 0,10 s (khoảng 24 µs mỗi ca) |
| Một lệnh `luc-hao` (tiến trình mới, trung bình 10 lần) | 111 ms | 2,4 ms |
| Một lệnh `mai-hoa` (tiến trình mới, trung bình 10 lần) | 113 ms | 2,7 ms |
| Một lệnh `bat-tu` (tiến trình mới, trung bình 10 lần) | 96,2 ms | 2,1 ms |
| Một lệnh `tu-vi` (tiến trình mới, trung bình 10 lần) | 92,3 ms | 3,1 ms |
| Một lệnh `tam-thuc` Kỳ Môn / Thái Ất / Thất Chính (tiến trình mới, trung bình 10 lần) | 124,8 / 71,1 / 326,8 ms | 1,9 / 1,4 / 25,4 ms |

## Cách chạy

```bash
cd rust
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p khk-cli
cd ..
PYTHONDONTWRITEBYTECODE=1 python3 -I -B rust/tools/golden.py lich
```
