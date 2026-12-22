# Nguồn dữ liệu Tam Thức

## 太乙金鏡式經 (唐 王希明), bản 四庫全書 trên Wikisource
Lấy bằng `index.php?action=raw` ngày 2026-11-22, giữ nguyên văn (wikitext), sha256 của từng tệp ở bảng dưới.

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

## Kỳ Môn: 煙波釣叟歌 và 遁甲演義 (明 程道生, bản 四庫)
Lấy từ Wikisource bằng `index.php?action=raw` ngày 2026-11-22.

| File | Trang | sha256 |
|---|---|---|
| yanbo_diaosou_ge.wikisource.txt | 煙波釣叟歌 (bản 羅通 sửa, PD-old) | 702f6311b7b5f19812f4ccf73a5523e877617f807eb6d55cb03f851bd6812d55 |
| dunjia_yanyi_juan1.wikisource.txt | 遁甲演義_(四庫全書本)/卷1 | cb6060b194dec30759baeaeccb5e1ce0e8f8ae28f22d331c54a95b26c8f7515b |
| dunjia_yanyi_juan2.wikisource.txt | 遁甲演義_(四庫全書本)/卷2 | b9519b8ce35564a1c8ac9fadd18581c44e96c9a3dfc63ed062a378fd987df69f |
| dunjia_yanyi_juan3.wikisource.txt | 遁甲演義_(四庫全書本)/卷3 | aae24cff703a2993af010798cc96a9e8f112424fe299167d460f93614ef5c4ef |

### Quy tắc dùng
- 演義 卷一, 超神接氣置閏訣 và 超接引例: phép định tiết cho khối 15 ngày (siêu, chính thụ, tiếp, đặt nhuận ở 芒種 và 大雪), dựng ở crate `khk-tam-thuc`; ví dụ 丙戌年 làm test.
- 歌: 九宮逢甲為直符; 符上之門為直使; 十時一易; 值符常遣加時干; 值使順逆遁宮去.
- 歌: 值符前三六合位, 太陰之神在前二, 後一宮中為九天, 後二之神為九地.
- 歌: tên các cách can trên can (龍返首, 鳥跌穴, 龍逃走, 虎猖狂, 蛇夭矯, 雀投江, 白入熒, 熒入白, 大格, 刑格, 上格) và 三遁.
- 演義 卷一: 甲辰在五 天禽為直符 死門為直使.

### Lục nghi kích hình (六儀擊刑)
KHK gọi tên cách này khi can nghi đang làm trực phù (nghi của tuần giờ, như sách nói 「甲子直符加三宮」) rơi trên thiên bàn đúng cung: 戊 (甲子) cung 3, 己 (甲戌) cung 2, 庚 (甲申) cung 8, 辛 (甲午) cung 9, 壬 (甲辰) cung 4, 癸 (甲寅) cung 4 (`LIUYI_JIXING` trong `khk_qimen.py`; chỉ gọi tên, không nói tốt xấu). Đối chiếu ngày 2026-11-26 trên kho sách local: 6 sách độc lập cùng một bảng (cách A): 武經總要 後集卷二十一, 景祐遁甲符應經 (qua 欽定古今圖書集成 藝術典 卷705), 遁甲演義 卷2, 奇門遁甲統宗, 煙波釣叟歌 (theo địa chi), 太白陰經 卷九 (chỉ ví dụ 甲子). Dị bản 甲辰臨三宮 (古今圖書集成 卷707) là chữ nhầm 三/四 nên không theo. Sách nói lục giáp làm trực phù; KHK xét theo can nghi trên thiên bàn, không xét nghi có làm trực phù hay không. Chi tiết: `du-lieu/so-nguon/doi_chieu.yaml`, mục `km_luc_nghi_kich_hinh`.

### Đối chiếu với ví dụ 假如 trong 遁甲演義
- 卷二: 20/21 ví dụ can thiên bàn trên địa bàn tái tạo đúng, kèm cung trực phù tới. Cũng tái tạo đúng 5 ví dụ 三遁, 2 ví dụ bát thần (một dương, một âm) và ví dụ trực sử.
- 卷一: tái tạo đúng ví dụ 陽遁一局 甲子, 乙丑, 丙寅 (vị trí 蓬 và 休) và 甲辰旬 天禽 死門.
- Không tái tạo được 1 ví dụ: 卷二 "小滿上元陽五局 甲申日壬申時 … 天柱為六庚下臨九宮". Theo quy tắc chung (cùng cục đó, ví dụ 庚午時 kế bên khớp), 天柱 tới cung 2. (Nhận định của em: có thể sách nhầm, hoặc tác giả lấy theo tuần của ngày. Chưa đủ cơ sở để sửa quy tắc.)
- Ở mọi ví dụ, cung 5 gửi Khôn 2 (天禽 và can cung 5 đi cùng cung 2). Phái gửi theo mùa (寄艮/寄坤) chưa hỗ trợ.
- Sách đã nạp không ghi tên ba thần 前一, 前四, 前五 (theo chiều độn). Đối chiếu ngày 2026-11-26 trên kho sách local: 欽定協紀辨方書 卷35 và 遁甲演義 卷3 chép đủ dãy 直符 螣蛇 太陰 六合 白虎 玄武 九地 九天, nên KHK ghi nguồn bằng tên hai sách này thay cho nhãn `CONVENTION`. Dị danh: 奇門遁甲統宗 (phần định nghĩa) gọi vị thứ năm, thứ sáu là 勾陳, 朱雀; 協紀 ghi cách ấy là 一説.

## Thất Chính Tứ Dư
Engine KHK không có hệ tọa độ Thất Chính. KHK dựng một hệ cụ thể, mỗi lựa chọn có tên trong `frame` của output.

| File | Nội dung | Cách sinh |
|---|---|---|
| qizheng_daily_lon.csv.gz | Kinh độ hoàng đạo biểu kiến địa tâm (hoàng đạo và xuân phân thực của ngày) của 日 月 水 金 火 木 土 lúc 00:00 UT, 1920-01-01 tới 2080-12-31 | `gen_qizheng_tables.py` (bản Python đã lưu trữ), JPL DE440s, Skyfield 1.55 |
| juxing_lon.csv | Kinh độ hoàng đạo của 28 距星 mỗi 10 năm, 1900–2100 | cùng công cụ, pyswisseph 2.10 với `sefstars.txt` của Swiss Ephemeris |

### Nguồn của từng lựa chọn
- 距星: bảng "二十八宿及其距星" trên Wikipedia tiếng Trung, trang 二十八宿 (dẫn 冯时 2013). Bảng dùng tên Minh–Thanh: 奎宿二 (ζ And), 觜宿二 (φ¹ Ori), 參宿三 (δ Ori).
- Tọa độ sao lấy từ `sefstars.txt` (ICRS J2000 cộng chuyển động riêng). File này thiếu hai sao nên thêm từ infobox Wikipedia tiếng Anh:
  - 35 Ari (胃宿一): Hipparcos, van Leeuwen 2007
  - θ Cnc (鬼宿一): Gaia DR3
- 羅睺, 計都: lấy theo trang 七政四餘 và 計都 trên Wikipedia (dẫn 钮卫星, 從"羅、計"到"四餘"). Có hai quy ước ngược nhau, nên CLI bắt chọn `luoji_profile`:
  - Từ cuối Đường–Tống: 羅睺 = giao điểm giáng, 計都 = giao điểm thăng.
  - 湯若望 (đời Thanh) đảo lại.
- 月孛: theo cùng trang. Đây là viễn điểm của Mặt Trăng, kế thừa nghĩa ban đầu của 計都.
- 紫氣: chặn. Trang Wikipedia chỉ nêu chu kỳ 28 năm. Engine có ghi một điểm gốc của 圖書編 (萬曆五年十二月朔 紫氣張十四度), nhưng điểm đó tính theo độ tú đời Minh, chưa quy đổi được.
- 十二次: theo trang 十二次 trên Wikipedia (星紀 ↔ 丑 ↔ 摩羯宮). KHK chia 30° nhiệt đới, 星紀 bắt đầu ở Đông chí. Bảng đời Hán đặt Đông chí ở giữa 星紀, nên ranh giới lệch nửa cung.
- Giao điểm và viễn điểm trung bình: công thức Meeus, *Astronomical Algorithms* chương 47.

### Đối chiếu
- 400 thời điểm ngẫu nhiên 1920–2080 (seed 42854), so với pyswisseph (Moshier) trong `swisseph_reference.json` (bản Python đã lưu trữ). Sai lệch lớn nhất:

  | Thiên thể | Sai lệch lớn nhất |
  |---|---|
  | Mặt Trời | 0,8" |
  | Mặt Trăng | 15" |
  | Thủy tinh | 1,6" |
  | Kim, Hỏa, Mộc, Thổ | ≤ 1,1" |
  | Giao điểm trung bình | 19" |
  | Viễn điểm trung bình | 434" (≈ 0,12°, do hai mô hình khác nhau) |

  Chiều thuận hoặc nghịch hành khớp ở mọi điểm có tốc độ trên 0,02°/ngày.
- Độ rộng tú tính ra (năm 2026) khớp đặc điểm sách cổ: 井 rộng nhất (30,4°), 鬼 hẹp (4,6°).
- Với bộ 距星 Minh–Thanh, kinh độ 參宿三 nhỏ hơn 觜宿二. Vì vậy thứ tự theo kinh độ là 參 trước 觜, và tú 參 chỉ rộng khoảng 1,2°. Output có `mansion_order_matches_canon: false` để báo điều này.

sha256 của bảng sinh ra (test kiểm):
- qizheng_daily_lon.csv.gz: be29ce795c7e5baa2502481b333bea0790b29932d21ccd740fa5f0204b945dc1
- juxing_lon.csv: 81f54e1523031417cac7820864898cdf3e1187781c98cc7faf05c929a5a6d2b5
