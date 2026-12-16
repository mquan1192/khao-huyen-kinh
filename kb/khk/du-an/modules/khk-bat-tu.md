# khk-bat-tu: KHK — Bát Tự

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-bat-tu/` · Số file: 8 · Dấu nguồn: `48412b86a468` · State: current

## Dùng khi nào

Lập và giải thích lá số Bát Tự (Tứ Trụ, Tử Bình) theo Khảo Huyền Kinh. Dùng khi người dùng nhắc tới Bát Tự, Tứ Trụ, can chi ngày sinh, nhật chủ, thập thần, tàng can, nguyệt lệnh, cách cục, đại vận, lưu niên, hoặc muốn xem vận theo Bát Tự. Mọi phép tính chạy bằng scripts/bat_tu_cli.py trên lịch tiết khí JPL và operator Bát Tự của engine KHK đã niêm phong; model chỉ hỏi và giải thích.

## Các mục của SKILL.md

- Nguyên tắc cứng (`skills/khk-bat-tu/SKILL.md:17`)
- Lệnh (`skills/khk-bat-tu/SKILL.md:27`)

## File

| File | Dòng | Nội dung |
|---|---|---|
| `skills/khk-bat-tu/SKILL.md` | 34 | KHK — Bát Tự |
| `skills/khk-bat-tu/references/boundaries.md` | 22 | Ranh giới KHK cho Bát Tự |
| `skills/khk-bat-tu/references/intake.md` | 12 | Hỏi gì trước khi lập Bát Tự |
| `skills/khk-bat-tu/references/reading-order.md` | 20 | Thứ tự giải thích |
| `skills/khk-bat-tu/scripts/bat_tu_cli.py` | 356 | KHK Bát Tự CLI: tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, |
| `skills/khk-bat-tu/scripts/bo_sung.py` | 391 | Phần bổ sung cho lá Bát Tự: nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát. |

Test: 34 hàm `test_` trong `skills/khk-bat-tu/`.

## Sách trong sổ nguồn

| Sách | Chữ Hán | Trạng thái |
|---|---|---|
| Uyên Hải Tử Bình | 淵海子平 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tử Bình Chân Thuyên | 子平真詮 | SOURCE_NOT_LOCATED_PUBLIC |
| Trích Thiên Tủy | 滴天髓 | PUBLIC_TRANSCRIPTION_LOCATED |
| Trích Thiên Tủy Xiển Vi | 滴天髓闡微 | PUBLIC_TRANSCRIPTION_LOCATED |
| Cùng Thông Bảo Giám | 窮通寶鑑 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tam Mệnh Thông Hội | 三命通會 | PUBLIC_TRANSCRIPTION_LOCATED |
| Thần Phong Thông Khảo | 神峰通考 | PUBLIC_TRANSCRIPTION_LOCATED |
| Lý Hư Trung Mệnh Thư | 李虛中命書 | PUBLIC_TRANSCRIPTION_LOCATED |
| Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú | 珞琭子三命消息賦註 | PUBLIC_TRANSCRIPTION_LOCATED |
| Ngọc Chiếu Định Chân Kinh | 玉照定真經 | PUBLIC_TRANSCRIPTION_LOCATED |
| Ngũ Hành Tinh Kỷ | 五行精紀 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tam Mệnh Chỉ Mê Phú | 三命指迷賦 | PUBLIC_TRANSCRIPTION_LOCATED |
| Ngũ Hành Đại Nghĩa | 五行大義 | PUBLIC_TRANSCRIPTION_LOCATED |

Chi tiết: `sources/works.yaml`.

## Điểm đối chiếu sách

| Mã | Bảng | KHK chọn | Suy luận |
|---|---|---|---|
| `bt_thien_at` | Thiên Ất Quý Nhân (天乙貴人) | A |  |
| `bt_tang_can` | Can tàng trong chi (地支藏干) | A |  |
| `bt_loc` | Lộc của mười can (十干祿) | A |  |
| `bt_duong_nhan` | Dương Nhận (羊刃, 陽刃) | A | có |
| `bt_truong_sinh_tho` | Trường sinh của Thổ (戊己長生) | A | có |
| `bt_am_can_nghich` | Vòng trường sinh của can âm (陽生陰死) | A |  |
| `bt_thien_duc` | Thiên Đức (天德) | A |  |
| `bt_nguyet_duc` | Nguyệt Đức (月德) | A |  |
| `bt_nguyet_duc_hop` | Nguyệt Đức Hợp (月德合) | A |  |
| `bt_sao_tam_hop` | Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp) | A |  |
| `bt_khoi_van` | Tuổi vào đại vận (起運) | A |  |
| `bt_nap_am` | Nạp âm sáu mươi Giáp Tý (納音) | A |  |
| `bt_co_than_qua_tu` | Cô Thần, Quả Tú (孤辰, 寡宿) | A |  |
| `bt_tieu_van` | Tiểu vận (小運) | none |  |
| `bt_ranh_nam` | Ranh năm và ranh tháng (立春, 節) | A |  |

Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `sources/doi_chieu.yaml`.
