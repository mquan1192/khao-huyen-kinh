# Nguồn dữ liệu Tam Thức

## 太乙金鏡式經 (唐 王希明), bản 四庫全書 trên Wikisource
Lấy bằng `index.php?action=raw` ngày 2026-11-22, giữ nguyên văn (wikitext), kiểm bằng sha256 trong `scripts/khk_taiyi.py`.

| File | Trang | sha256 |
|---|---|---|
| taiyi_jinjing_juan01.wikisource.txt | 太乙金鏡式經_(四庫全書本)/卷01 | 5a80bec0…8d30 |
| taiyi_jinjing_juan02.wikisource.txt | 太乙金鏡式經_(四庫全書本)/卷02 | 3c55547e…7a4c |
| taiyi_jinjing_juan03.wikisource.txt | 太乙金鏡式經_(四庫全書本)/卷03 | 3d5747ee…7227 |

Revid chưa ghi được vì API Wikisource trả 429 lúc lấy; sha256 là mốc kiểm.

### Quy tắc lấy từ sách
- 卷一 推上元積年: tới 大唐甲子 (開元十二年, 724) tích 1.937.281 筭; mỗi năm về trước trừ 1, về sau cộng 1.
- 卷一: 入元局 (去 360, 去 72), 太乙所在 (去 24, 約 3, 起一宮順行八宮不遊中五), 天目 (去 18, 起武徳順行十六神, 遇隂徳大武重留), 計神 (去 60, 起寅).
- 卷一/卷四: 嵗計直門 (去 240, 約 30, 起開門, 次休生左行).
- 卷二: tên và vị trí 十六神; số cung 太乙 (一乾 二離 三艮 四震 六兌 七坤 八坎 九巽); 始擊 (以計神加和徳宫求文昌所臨宫); 置筭 (正宫按本數, 間神加一, 行筭至太乙宫止; 若得十置一).
- 卷三: định nghĩa 掩, 囚, 闗, 格, 對 (chỉ dùng những gì xác định được bằng cung).

### Đối chiếu với bảng 陽局/隂局立成 (卷三)
Quy tắc trên tính lại 72 cục dương và 72 cục âm, mỗi cục 6 ô (太乙, 天目, 主筭, 客目, 客筭, 計神):
- Dương: 430/432 ô khớp. Lệch: cục 39 主筭 (sách 二十五, quy tắc 35), cục 50 主筭 (sách 六, quy tắc 16; có vẻ rơi chữ 十).
- Âm: 420/432 ô khớp. Lệch: cục 11, 15, 46 客筭; cục 25, 26, 27, 70 主筭; cục 37 客目; cục 43, 44 客目 và 客筭 (giá trị trùng với hàng kế bên, có vẻ chép lệch dòng).
- Mỗi ô lệch đều chỉ khác một chữ số hoặc lệch dòng, và các ô còn lại trong cùng hàng vẫn khớp quy tắc. (Nhận định của em: nhiều khả năng là lỗi chép, nhưng chưa có bản khắc thứ hai để xác nhận.)
- 歲計 chỉ dùng bảng dương.

### Phần suy ra, không có công thức trong sách
- 參將 = 大將 × 3 lấy hàng đơn vị: khớp hàng 1 hai bảng và 8 ví dụ 日計 trong 卷五.
- 算 20/30/40 → tướng ở cung 2/3/4: theo "餘皆以例而推之", khớp ví dụ 客計三十大將三, 客筭四十大將四.
