# khk-trach-nhat: KHK — Trạch Nhật (chọn ngày)

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-trach-nhat/` · Số file: 5 · Dấu nguồn: `61263230b5eb` · State: current

## Dùng khi nào

Chọn ngày giờ tốt cho một việc (cưới gả, chuyển nhà, khai trương, động thổ, an táng, xuất hành, nhập học…) theo Khâm Định Hiệp Kỷ Biện Phương Thư trong Khảo Huyền Kinh. Dùng khi người dùng hỏi xem ngày, chọn ngày, ngày tốt xấu, giờ hoàng đạo, ngày nào hợp tuổi để làm việc gì. Tính bằng scripts/trach_nhat_cli.py trên chuỗi operator Trạch Nhật của engine; model chỉ hỏi và giải thích.

## Các mục của SKILL.md

- Nguyên tắc cứng (`skills/khk-trach-nhat/SKILL.md:10`)
- Quy trình (`skills/khk-trach-nhat/SKILL.md:18`)

## File

| File | Dòng | Nội dung |
|---|---|---|
| `skills/khk-trach-nhat/SKILL.md` | 55 | KHK — Trạch Nhật (chọn ngày) |
| `skills/khk-trach-nhat/references/boundaries.md` | 10 | Trạch Nhật — Ranh giới KHK |
| `skills/khk-trach-nhat/scripts/swisseph_kh_shim.py` | 45 | Thay thế tối thiểu cho `swisseph` mà engine Trạch Nhật (CURRENT_RUN4204/CALENDAR) cần, dựa trên bảng |
| `skills/khk-trach-nhat/scripts/trach_nhat_cli.py` | 318 | KHK Trạch Nhật CLI: tìm ngày giờ cho một việc theo 欽定協紀辨方書, chạy trên chuỗi operator Trạch Nhật của engine. |

Test: 11 hàm `test_` trong `skills/khk-trach-nhat/`.

## Sách trong sổ nguồn

| Sách | Chữ Hán | Trạng thái |
|---|---|---|
| Khâm Định Hiệp Kỷ Biện Phương Thư | 欽定協紀辨方書 | PUBLIC_TRANSCRIPTION_LOCATED |
| Khâm Định Tinh Lịch Khảo Nguyên | 欽定星曆考原 | PUBLIC_TRANSCRIPTION_LOCATED |
| Ngọc Hạp Ký | 玉匣記 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tú Diệu Kinh | 宿曜經 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tuyển Trạch Kỷ Yếu (Triều Tiên) | 選擇紀要 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tuyển Trạch Yếu Lược (Triều Tiên) | 選擇要略 | PUBLIC_TRANSCRIPTION_LOCATED |
| Đổng Công Tuyển Trạch Nhật Yếu Lãm | 董公選擇日要覽 | PUBLIC_TRANSCRIPTION_LOCATED |
| Chu Công Giải Mộng | 周公解夢 | PUBLIC_TRANSCRIPTION_LOCATED |

Chi tiết: `sources/works.yaml`.

## Điểm đối chiếu sách

| Mã | Bảng | KHK chọn | Suy luận |
|---|---|---|---|
| `tn_thien_xa` | Thiên Xá (天赦) | A |  |
| `tn_thien_an` | Thiên Ân (天恩) | A |  |
| `tn_mau_thuong` | Mẫu Thương (母倉) | A |  |
| `tn_tam_sat` | Tam Sát (三煞) | A |  |
| `tn_hoang_dao` | Hoàng đạo, hắc đạo (黃道黑道) | A |  |
| `tn_nguyet_yem` | Nguyệt Yếm (月厭) | A |  |
| `tn_nguyet_an` | Nguyệt Ân, Tứ Tướng, Thời Đức (月恩, 四相, 時德) | A |  |

Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `sources/doi_chieu.yaml`.
