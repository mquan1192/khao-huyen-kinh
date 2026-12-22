# khk-tu-vi: KHK — Tử Vi Đẩu Số

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-tu-vi/` · State: current

## Dùng khi nào

Lập và luận giải lá số Tử Vi Đẩu Số theo Khảo Huyền Kinh. Dùng khi người dùng nhắc tới Tử Vi, lá số, cung Mệnh/Thân, chính tinh, tứ hóa, đại hạn, tiểu hạn, lưu niên, hoặc muốn xem vận mệnh/sự nghiệp/tình cảm theo Tử Vi. Mọi phép an sao chạy bằng lệnh khk tu-vi; model chỉ hỏi và giải thích.

## Các mục của SKILL.md

- Nguyên tắc cứng
- Quy trình
  - Bước 0 — Xác định nhu cầu
  - Bước 1 — Thu thập đầu vào
  - Bước 2 — Chạy lệnh
  - Bước 3 — Trình bày lá số
  - Bước 4 — Luận giải
  - Bước 5 — Kết
- Khi người dùng đưa lá số có sẵn

## Tài liệu kèm

- `skills/khk-tu-vi/references/boundaries.md`: Ranh giới KHK cho Tử Vi
- `skills/khk-tu-vi/references/intake.md`: Hỏi đầu vào (intake)
- `skills/khk-tu-vi/references/reading-order.md`: Thứ tự luận giải

## Sách trong sổ nguồn

| Sách | Chữ Hán | Trạng thái |
|---|---|---|
| Tử Vi Đẩu Số Toàn Thư | 紫微斗數全書 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tử Vi Đẩu Số Toàn Tập | 紫微斗數全集 | SOURCE_NOT_LOCATED_PUBLIC |
| Tử Vi Đẩu Số Tiệp Lãm (1581) | 新刻纂集紫微斗數捷覽 | SOURCE_LOCATED_ACCESS_RESTRICTED |

Chi tiết: `du-lieu/so-nguon/works.yaml`.

## Điểm đối chiếu sách

| Mã | Bảng | KHK chọn | Suy luận |
|---|---|---|---|
| `tv_khoi_viet` | Thiên Khôi, Thiên Việt (天魁, 天鉞) | K | có |
| `tv_tu_hoa` | Tứ hóa của can Canh (庚年四化) | T | có |
| `tv_menh_chu` | Mệnh chủ, Thân chủ (命主, 身主) | A |  |

Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `du-lieu/so-nguon/doi_chieu.yaml`.
