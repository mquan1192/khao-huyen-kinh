# khk-tu-vi: KHK — Tử Vi Đẩu Số

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-tu-vi/` · Số file: 11 · Dấu nguồn: `e557a8c00dac` · State: current

## Dùng khi nào

Lập và luận giải lá số Tử Vi Đẩu Số theo Khảo Huyền Kinh. Dùng khi người dùng nhắc tới Tử Vi, lá số, cung Mệnh/Thân, chính tinh, tứ hóa, đại hạn, tiểu hạn, lưu niên, hoặc muốn xem vận mệnh/sự nghiệp/tình cảm theo Tử Vi. Mọi phép an sao chạy bằng scripts/tuvi_cli.py trên engine KHK đã niêm phong; model chỉ hỏi và giải thích.

## Các mục của SKILL.md

- Nguyên tắc cứng (`skills/khk-tu-vi/SKILL.md:15`)
- Quy trình (`skills/khk-tu-vi/SKILL.md:24`)
  - Bước 0 — Xác định nhu cầu (`skills/khk-tu-vi/SKILL.md:26`)
  - Bước 1 — Thu thập đầu vào (`skills/khk-tu-vi/SKILL.md:29`)
  - Bước 2 — Chạy CLI (`skills/khk-tu-vi/SKILL.md:32`)
  - Bước 3 — Trình bày lá số (`skills/khk-tu-vi/SKILL.md:82`)
  - Bước 4 — Luận giải (`skills/khk-tu-vi/SKILL.md:85`)
  - Bước 5 — Kết (`skills/khk-tu-vi/SKILL.md:88`)
- Khi người dùng đưa lá số có sẵn (`skills/khk-tu-vi/SKILL.md:96`)

## File

| File | Dòng | Nội dung |
|---|---|---|
| `skills/khk-tu-vi/SKILL.md` | 97 | KHK — Tử Vi Đẩu Số |
| `skills/khk-tu-vi/data/quanshu_brightness_table.txt` | 52 |  |
| `skills/khk-tu-vi/references/boundaries.md` | 82 | Ranh giới KHK cho Tử Vi |
| `skills/khk-tu-vi/references/intake.md` | 30 | Hỏi đầu vào (intake) |
| `skills/khk-tu-vi/references/reading-order.md` | 54 | Thứ tự luận giải |
| `skills/khk-tu-vi/scripts/quanshu_brightness.py` | 68 | Độ sáng sao (廟旺) theo bảng trong Tử Vi Đẩu Số Toàn Thư, quyển 2 (bản chép Wikisource). |
| `skills/khk-tu-vi/scripts/sao_phu.py` | 264 | Tạp diệu và các vòng sao của Tử Vi, an ngoài engine niêm phong (không sửa gì trong artifact/). |
| `skills/khk-tu-vi/scripts/tuvi_cli.py` | 661 | KHK Tử Vi CLI — deterministic natal chart via the sealed Khảo Huyền Kinh engine. |
| `skills/khk-tu-vi/scripts/vn_lunar.py` | 235 | Vietnamese lunisolar calendar (âm lịch Việt Nam), UTC+7 profile. |

Test: 43 hàm `test_` trong `skills/khk-tu-vi/`.

## Sách trong sổ nguồn

| Sách | Chữ Hán | Trạng thái |
|---|---|---|
| Tử Vi Đẩu Số Toàn Thư | 紫微斗數全書 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tử Vi Đẩu Số Toàn Tập | 紫微斗數全集 | SOURCE_NOT_LOCATED_PUBLIC |
| Tử Vi Đẩu Số Tiệp Lãm (1581) | 新刻纂集紫微斗數捷覽 | SOURCE_LOCATED_ACCESS_RESTRICTED |

Chi tiết: `sources/works.yaml`.

## Điểm đối chiếu sách

| Mã | Bảng | KHK chọn | Suy luận |
|---|---|---|---|
| `tv_khoi_viet` | Thiên Khôi, Thiên Việt (天魁, 天鉞) | T | có |
| `tv_menh_chu` | Mệnh chủ, Thân chủ (命主, 身主) | A |  |

Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `sources/doi_chieu.yaml`.
