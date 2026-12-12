# Kỳ Môn — Thứ tự đọc một bàn

Áp dụng cho bàn Kỳ Môn chuyển bàn mà KHK lập (`system: qimen`). Chỉ dùng tín hiệu có trong output; KHK chỉ gọi tên cách, không phán tốt xấu (`not_computed.geju_verdicts`).

## Sách nói thứ tự

Tìm ngày 12/12/2026 trên zh.wikisource (bản chép, chưa đối bản ảnh). Chỉ một sách nói thứ tự thành lời; ba sách còn lại nói nội dung từng bước và không trái thứ tự ấy.

| Sách | Câu | Dùng cho bước |
|---|---|---|
| 奇門遁甲統宗 (bài phú cuối sách và lời chú) | 「观之宫内何主，次搜消息吉凶」; chú: 「先观符使两宫是何格局，有无生克，是否刑墓，然后搜寻其吉凶而详断之」 | 1, 2, 5 (khung thứ tự) |
| 奇門遁甲統宗 (phần đoán mệnh) | 「正时推占重时位，符为我兮使为配」; chú: 「天上值符宫之星仪门将为本身」; 「以正时推占，则以局内天上时干为主」 | 1 |
| 奇門寶鑑 (御定), 凡例 | 「奇门最重格局」; 「选择以奇门会合为上吉。若有门无奇犹为可用，有奇无门则当另择矣」 | 2, 4 |
| 奇門遁甲元靈經 | 「分体用以生门主之」 (bài 凡占求财); 「凡占升迁，以开门决之」; 「大抵专看生门所落之宫，分再看上下二盘格局吉凶何如」 | 3 |
| 煙波釣叟歌 | 「假令凶宿得奇門，萬事皆凶不堪使」; 「吉門偶合爾三奇，萬事開三萬事宜。更合從旁加檢點，餘宮不可有微疵」 | 4, 5 |

Các sách không lệch nhau về thứ tự, nên không cần bỏ phiếu. Điểm lệch là "mình" lấy ở đâu. 統宗 lấy ô Trực phù hoặc can giờ trên thiên bàn; hai cách này rơi cùng một ô, vì Trực phù luôn đi tới can giờ (煙波: 「值符常遣加時干」). 元靈經 đa số bài lấy can giờ làm mình (时干为本身, 时干为自己, 以时干为主), vài bài lấy can ngày (以日干为主; thi cử 日干为士子). KHK theo can giờ, cách nhiều chỗ trùng nhất.

## Thứ tự

1. **Ô Trực phù và ô Trực sử** (`zhifu.to_palace`, `zhishi.to_palace`). Ô Trực phù cũng là ô của can giờ (`zhifu.hour_stem_used`), tức "mình" khi hỏi việc ngay giờ lập bàn. Trực sử là việc, người đi cùng.
2. **Tên cách trong hai ô ấy** (`palaces[].patterns`). Chỉ đọc tên cách, chạm xem nghĩa. KHK chưa tính nhập mộ (入墓) và vượng suy của cửa, sao: nói rõ khi người dùng hỏi.
3. **Ô của việc đang hỏi (dụng thần).** Tiền bạc xem ô có Sinh môn, chức việc xem ô có Khai môn (元靈經). Việc khác: KHK chưa có bảng dụng thần, không tự đặt.
4. **Trong ô của việc:** cửa trước, rồi ba kỳ Ất, Bính, Đinh ở thiên bàn, rồi sao. Có cửa tốt lại có kỳ là tốt nhất; có cửa không kỳ vẫn dùng được; có kỳ không cửa thì chọn giờ khác (寶鑑). Sao dữ (Thiên Bồng, Thiên Nhuế) thì dù có kỳ có cửa sách vẫn dặn không dùng (煙波).
5. **Các ô còn lại** sau cùng: ô dùng đã tốt thì các ô khác cũng không được có vết xấu (煙波, 統宗 「然后搜寻其吉凶」).

## Không dùng

- 「急從神兮緩從門」 (煙波): lời chú của 統宗 hiểu "thần" là thuật 神機 (玉女反閉), không phải tám thần trên bàn. Không đưa vào hướng dẫn đọc.
- Bài 演數七要 của 元靈經 là phép khác (số), không dùng cho bàn chuyển bàn.

## Cách diễn đạt

Giống các môn khác: nói tên cách như sách gọi, không nói "chắc chắn", không đoán việc thay người hỏi. Câu Hán trích nguyên văn bản chép (統宗, 寶鑑, 元靈經 là bản giản thể).
