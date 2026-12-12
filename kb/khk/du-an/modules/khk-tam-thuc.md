# khk-tam-thuc: KHK — Tam Thức (Kỳ Môn, Thái Ất, Thất Chính)

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-tam-thuc/` · Số file: 26 · Dấu nguồn: `6325014355d8` · State: current

## Dùng khi nào



## Các mục của SKILL.md

- Nguyên tắc cứng (`skills/khk-tam-thuc/SKILL.md:16`)
- Chạy (`skills/khk-tam-thuc/SKILL.md:23`)

## File

| File | Dòng | Nội dung |
|---|---|---|
| `skills/khk-tam-thuc/SKILL.md` | 37 | KHK — Tam Thức (Kỳ Môn, Thái Ất, Thất Chính) |
| `skills/khk-tam-thuc/data/PROVENANCE.md` | 98 | Nguồn dữ liệu Tam Thức |
| `skills/khk-tam-thuc/data/dunjia_yanyi_juan1.wikisource.txt` | 68 |  |
| `skills/khk-tam-thuc/data/dunjia_yanyi_juan2.wikisource.txt` | 135 |  |
| `skills/khk-tam-thuc/data/dunjia_yanyi_juan3.wikisource.txt` | 276 |  |
| `skills/khk-tam-thuc/data/juxing_lon.csv` | — | file nhị phân |
| `skills/khk-tam-thuc/data/qizheng_daily_lon.csv.gz` | — | file nhị phân |
| `skills/khk-tam-thuc/data/taiyi_jinjing_juan01.wikisource.txt` | 182 |  |
| `skills/khk-tam-thuc/data/taiyi_jinjing_juan02.wikisource.txt` | 90 |  |
| `skills/khk-tam-thuc/data/taiyi_jinjing_juan03.wikisource.txt` | 101 |  |
| `skills/khk-tam-thuc/data/yanbo_diaosou_ge.wikisource.txt` | 136 |  |
| `skills/khk-tam-thuc/references/boundaries.md` | 35 | Tam Thức — Ranh giới KHK |
| `skills/khk-tam-thuc/references/reading-order.md` | 34 | Kỳ Môn — Thứ tự đọc một bàn |
| `skills/khk-tam-thuc/scripts/khk_qimen.py` | 137 | KHK Kỳ Môn: thiên bàn, cửu tinh, bát môn, bát thần (phép 轉盤) dựng trên địa bàn của engine. |
| `skills/khk-tam-thuc/scripts/khk_qimen_ju.py` | 67 | KHK Kỳ Môn: định tiết cho từng khối 15 ngày theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏). |
| `skills/khk-tam-thuc/scripts/khk_qizheng.py` | 219 | KHK Thất Chính Tứ Dư: vị trí 七政 và 羅 計 孛 trên hoàng đạo, 二十八宿 và 十二次. |
| `skills/khk-tam-thuc/scripts/khk_taiyi.py` | 249 | KHK Thái Ất 歲計 theo 太乙金鏡式經 (王希明, bản 四庫全書 trên Wikisource). |
| `skills/khk-tam-thuc/scripts/tam_thuc_cli.py` | 367 | KHK Tam Thức CLI: phần Kỳ Môn Độn Giáp, Thái Ất, Thất Chính Tứ Dư mà engine KHK đã chạy được. |
| `skills/khk-tam-thuc/tools/gen_cung_do.py` | 53 | Sinh cột kinh độ của CUNG_SACH trong scripts/khk_qizheng.py và in bảng kiểm (chỉ chạy khi cần tạo lại). |
| `skills/khk-tam-thuc/tools/gen_qizheng_tables.py` | 71 | Sinh hai bảng cho Thất Chính (chỉ chạy khi cần tạo lại; skill và test KHÔNG cần công cụ này). |

Test: 48 hàm `test_` trong `skills/khk-tam-thuc/`.

## Sách trong sổ nguồn

| Sách | Chữ Hán | Trạng thái |
|---|---|---|
| Tinh Học Đại Thành | 星學大成 | PUBLIC_TRANSCRIPTION_LOCATED |
| Quả Lão Tinh Tông | 果老星宗 | PUBLIC_TRANSCRIPTION_LOCATED |
| Thái Ất Kim Kính Thức Kinh | 太乙金鏡式經 | PUBLIC_TRANSCRIPTION_LOCATED |
| Yên Ba Điếu Tẩu Ca | 煙波釣叟歌 | PUBLIC_TRANSCRIPTION_LOCATED |
| Độn Giáp Diễn Nghĩa | 遁甲演義 | PUBLIC_TRANSCRIPTION_LOCATED |
| Thái Bạch Âm Kinh | 太白陰經 | PUBLIC_TRANSCRIPTION_LOCATED |
| Kỳ Môn Độn Giáp Thống Tông | 奇門遁甲統宗 | PUBLIC_TRANSCRIPTION_LOCATED |
| Kỳ Môn Bảo Giám | 奇門寶鑑 | PUBLIC_TRANSCRIPTION_LOCATED |
| Kỳ Môn Độn Giáp Nguyên Linh Kinh | 奇門遁甲元靈經 | PUBLIC_TRANSCRIPTION_LOCATED |
| Thái Ất Bí Thư | 太乙秘書 | PUBLIC_TRANSCRIPTION_LOCATED |
| Tinh Mệnh Tổng Quát | 星命總括 | PUBLIC_TRANSCRIPTION_LOCATED |
| Nguyên Sử (Lịch chí, Thụ Thời lịch kinh) | 元史 | PUBLIC_TRANSCRIPTION_LOCATED |

Chi tiết: `sources/works.yaml`.

## Điểm đối chiếu sách

| Mã | Bảng | KHK chọn | Suy luận |
|---|---|---|---|
| `tc_cung_do` | Ranh mười hai cung (過宮度數) | A |  |
| `km_cuc_tiet_khi` | Số cục theo tiết khí (陰陽遁局) | A |  |
| `ta_hanh_cung` | Thái Ất đi cung (太乙行宮) | A |  |
| `km_luc_nghi_kich_hinh` | Lục nghi kích hình (六儀擊刑) | A |  |
| `km_bat_than` | Tên tám thần (八神) | A | có |
| `km_trung_ngu` | Cung giữa gửi ở đâu (中五寄宮) | A |  |
| `km_cuu_tinh_bat_mon` | Cung gốc của chín sao, tám cửa (九星, 八門) | A |  |
| `km_sieu_than` | Siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) | A |  |
| `ta_tich_nien` | Tích niên Thái Ất (太乙積年) | A |  |
| `ta_thien_muc` | Thiên Mục, chủ toán, khách toán (天目, 主算, 客算) | A |  |
| `tc_phan_da` | Phân dã (分野) | none |  |
| `km_thu_tu_doc` | Thứ tự đọc một bàn Kỳ Môn | A |  |
| `km_minh_la_can_nao` | Người hỏi ứng với can nào | A | có |
| `km_ky_mon_hoi_hop` | Cửa và ba kỳ cùng ô | A |  |

Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `sources/doi_chieu.yaml`.
