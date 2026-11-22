# Nguồn dữ liệu Lục Hào

| File | Nguồn | Bản | sha256 |
|---|---|---|---|
| `zengshan_bagong_quantu.wikisource.txt` | 增刪卜易 › 八宮圖第三 › 八卦各宮全圖, zh.wikisource (`action=raw`) | revid 2100341 (2022-01-20), tải 2026-11-22 | `f1ce5842…c11e` |

Chép nguyên văn wikitext, không sửa chữ. Script chỉ đọc **tên quẻ** và thứ tự trong cung từ file này. Vạch, nạp giáp, thế ứng, lục thân do quy tắc 安世應要領 và operator engine KHK tính ra; test `test_engine_reproduces_zengshan_table` buộc kết quả khớp từng ô của bảng, ngoài đúng 5 lỗi chép sau:

| Quẻ | Ô | Bản chép | Đúng theo quy tắc |
|---|---|---|---|
| 兌爲澤 | hào 6 | 來土 | 未土 |
| 澤水困 | hào 1 | 卯木 | 寅木 |
| 地風升 | hào 4 | 妻則 | 妻財 |
| 地火明夷 | hào 4 | 五上 | 丑土 |
| 澤天夬 | hào 4 | thiếu ký hiệu vạch | ⚊ |

Tên 山雷顧 trong bảng là lỗi chép của 山雷頤 (`NAME_FIXES` trong `khk_dich.py`).

Lớp chứng: bảng nạp giáp và lục thần engine ghi `LATER_EDITORIAL_ADDITION` (phần người chép thêm ở đầu trang Wikisource). Bảng 六神章第十八 trong chính văn cho cùng kết quả (có test).
