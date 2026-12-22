# khk-luc-hao: KHK — Lục Hào

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `skills/khk-luc-hao/` · State: current

## Dùng khi nào

Gieo và an quẻ Lục Hào (Dịch bốc, nạp giáp) theo Tăng San Bốc Dịch trong Khảo Huyền Kinh. Dùng khi người dùng muốn gieo quẻ hỏi một việc, đã gieo được 6 hào (đồng xu, cỏ thi), hỏi về quẻ chủ, quẻ biến, hào động, thế ứng, dụng thần, phục thần, tuần không, nguyệt phá. Quẻ an bằng lệnh khk luc-hao; model chỉ hỏi và giải thích.

## Các mục của SKILL.md

- Nguyên tắc cứng
- Quy trình

## Tài liệu kèm

- `skills/khk-luc-hao/references/boundaries.md`: Lục Hào — Ranh giới KHK
- `skills/khk-luc-hao/references/intake.md`: Lục Hào — Thu thập đầu vào
- `skills/khk-luc-hao/references/reading-order.md`: Lục Hào — Thứ tự đọc quẻ

## Sách trong sổ nguồn

| Sách | Chữ Hán | Trạng thái |
|---|---|---|
| Tăng San Bốc Dịch | 增刪卜易 | PUBLIC_TRANSCRIPTION_LOCATED |
| Bốc Phệ Chính Tông | 卜筮正宗 | PUBLIC_FACSIMILE_LOCATED |
| Hỏa Châu Lâm | 火珠林 | PUBLIC_TRANSCRIPTION_LOCATED |
| Hoàng Kim Sách | 黃金策 | PUBLIC_TRANSCRIPTION_LOCATED |
| Dịch Lâm Bổ Di | 易林補遺 | PUBLIC_TRANSCRIPTION_LOCATED |

Chi tiết: `du-lieu/so-nguon/works.yaml`.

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

Lý do từng điểm: `docs/DOI_CHIEU_SACH.md`, dữ liệu ở `du-lieu/so-nguon/doi_chieu.yaml`.
