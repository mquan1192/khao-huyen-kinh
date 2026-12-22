# khk-luc-hao: KHK — Lục Hào

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-luc-hao/` · Số file: 9 · Dấu nguồn: `677f153aca17` · State: current

## Dùng khi nào

Gieo và an quẻ Lục Hào (Dịch bốc, nạp giáp) theo Tăng San Bốc Dịch trong Khảo Huyền Kinh. Dùng khi người dùng muốn gieo quẻ hỏi một việc, đã gieo được 6 hào (đồng xu, cỏ thi), hỏi về quẻ chủ, quẻ biến, hào động, thế ứng, dụng thần, phục thần, tuần không, nguyệt phá. Quẻ an bằng scripts/luc_hao_cli.py; model chỉ hỏi và giải thích.

## Các mục của SKILL.md

- Nguyên tắc cứng (`skills/khk-luc-hao/SKILL.md:15`)
- Quy trình (`skills/khk-luc-hao/SKILL.md:22`)

## File

| File | Dòng | Nội dung |
|---|---|---|
| `skills/khk-luc-hao/SKILL.md` | 50 | KHK — Lục Hào |
| `skills/khk-luc-hao/data/PROVENANCE.md` | 19 | Nguồn dữ liệu Lục Hào |
| `skills/khk-luc-hao/data/zengshan_bagong_quantu.wikisource.txt` | 241 |  |
| `skills/khk-luc-hao/references/boundaries.md` | 8 | Lục Hào — Ranh giới KHK |
| `skills/khk-luc-hao/references/intake.md` | 12 | Lục Hào — Thu thập đầu vào |
| `skills/khk-luc-hao/references/reading-order.md` | 13 | Lục Hào — Thứ tự đọc quẻ |
| `skills/khk-luc-hao/scripts/khk_dich.py` | 240 | Lõi quẻ Dịch dùng chung cho Lục Hào và Mai Hoa (KHK). |
| `skills/khk-luc-hao/scripts/luc_hao_cli.py` | 305 | KHK Lục Hào CLI: an quẻ theo 增刪卜易 (nạp giáp, thế ứng, lục thân, lục thần, nguyệt kiến, nhật thần, |

Test: 14 hàm `test_` trong `skills/khk-luc-hao/`.

## Sách trong sổ nguồn

| Sách | Chữ Hán | Trạng thái |
|---|---|---|
| Tăng San Bốc Dịch | 增刪卜易 | PUBLIC_TRANSCRIPTION_LOCATED |
| Bốc Phệ Chính Tông | 卜筮正宗 | PUBLIC_FACSIMILE_LOCATED |
| Hỏa Châu Lâm | 火珠林 | PUBLIC_TRANSCRIPTION_LOCATED |
| Hoàng Kim Sách | 黃金策 | PUBLIC_TRANSCRIPTION_LOCATED |
| Dịch Lâm Bổ Di | 易林補遺 | PUBLIC_TRANSCRIPTION_LOCATED |

Chi tiết: `sources/works.yaml`.

## Điểm đối chiếu sách

| Mã | Bảng | KHK chọn | Suy luận |
|---|---|---|---|
| `lh_quai_than` | Quái thân (卦身) | A |  |
| `lh_phuc_than` | Phục thần (伏神) | A |  |
| `lh_tien_thoai` | Tiến thần, thoái thần (進神, 退神) | A | có |
| `lh_phan_ngam` | Phản ngâm (反吟) | A |  |
| `lh_phuc_ngam` | Phục ngâm (伏吟) | A |  |
| `lh_nap_giap` | Nạp giáp (納甲) | A |  |
| `lh_luc_thu` | Lục thú (六獸) | A |  |

Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `sources/doi_chieu.yaml`.
