# khk-lich: KHK — Lịch tiết khí và tứ trụ

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-lich/` · Số file: 7 · Dấu nguồn: `4c7ce831a7c7` · State: current

## Dùng khi nào

Tra 24 tiết khí, tháng tiết, lập tứ trụ Bát Tự và tính số ngày tới tiết để khởi đại vận theo Khảo Huyền Kinh. Dùng khi cần trụ năm, tháng, ngày, giờ, giờ giao tiết, Lập Xuân, hoặc khi skill khác (Bát Tự, Kỳ Môn, Trạch Nhật) cần lịch tiết khí. Mọi phép tính chạy bằng scripts/lich_cli.py; model chỉ hỏi và giải thích.

## Các mục của SKILL.md

- Nguyên tắc cứng (`skills/khk-lich/SKILL.md:10`)
- Lệnh (`skills/khk-lich/SKILL.md:19`)

## File

| File | Dòng | Nội dung |
|---|---|---|
| `skills/khk-lich/SKILL.md` | 27 | KHK — Lịch tiết khí và tứ trụ |
| `skills/khk-lich/data/PROVENANCE.md` | 21 | Nguồn bảng tiết khí `tiet_khi_utc.csv` |
| `skills/khk-lich/data/tiet_khi_utc.csv` | — | file nhị phân |
| `skills/khk-lich/scripts/khk_lich.py` | 220 | KHK lịch dùng chung: 24 tiết khí, tháng tiết, tứ trụ (Bát Tự) và khoảng cách tới tiết. |
| `skills/khk-lich/scripts/lich_cli.py` | 59 | CLI JSON cho skill lịch KHK. |
| `skills/khk-lich/tools/gen_tiet_khi.py` | 47 | Sinh bảng 24 tiết khí 1900-2101 (UTC) từ lịch thiên văn JPL DE440s. |

Test: 15 hàm `test_` trong `skills/khk-lich/`.
