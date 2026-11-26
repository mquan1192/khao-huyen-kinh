# Đối chiếu chéo giữa các sách

File này sinh tự động từ `sources/doi_chieu.yaml` bằng `python sources/tools/doi_chieu.py --write`. Đừng sửa tay.

Ngày đọc các bản chép: 2026-11-26. Mọi câu trích chép đúng từng chữ từ bản chép trên zh.wikisource, kể cả chữ giản thể và chữ bản chép viết nhầm; kiểm lại bằng `--online`.

**Cách chọn.** Chủ nhà dặn ngày 2026-11-26: lấy kết quả trùng nhiều nhất giữa các sách; khi các sách lệch nhau nhiều thì suy luận kỹ nên dùng bản nào và ghi lý do. Mỗi sách chỉ tính một phiếu cho một cách, dù nhắc nhiều lần. Sách chép lại cả hai cách thì được ghi ở cả hai bên.

Đã đối chiếu 13 điểm trên 13 bộ sách. 7 điểm có sách chép khác nhau; 3 điểm số sách không phân định được, phải quyết bằng suy luận; 1 điểm làm thay đổi phép tính của KHK.

## Tóm tắt

| Môn | Điểm đối chiếu | Số sách theo từng cách | KHK dùng | Kết quả |
|---|---|---|---|---|
| Bát Tự | [Thiên Ất Quý Nhân (天乙貴人)](#bt_thien_at) | A: 4, B: 2 | A | Giữ nguyên |
| Bát Tự | [Can tàng trong chi (地支藏干)](#bt_tang_can) | A: 2, B: 1 | A | Giữ nguyên |
| Bát Tự | [Lộc của mười can (十干祿)](#bt_loc) | A: 5 | A | Giữ nguyên |
| Bát Tự | [Dương Nhận (羊刃, 陽刃)](#bt_duong_nhan) | A: 3, B: 3 | A | Giữ nguyên |
| Bát Tự | [Trường sinh của Thổ (戊己長生)](#bt_truong_sinh_tho) | A: 3, B: 4 | A | Giữ nguyên |
| Bát Tự | [Vòng trường sinh của can âm (陽生陰死)](#bt_am_can_nghich) | A: 3, B: 2 | A | Giữ phép tính, thêm ghi chú trong kết quả |
| Bát Tự | [Thiên Đức (天德)](#bt_thien_duc) | A: 4, B: 1 | A | Thêm mới vào phép tính |
| Bát Tự | [Nguyệt Đức (月德)](#bt_nguyet_duc) | A: 3 | A | Giữ nguyên |
| Bát Tự | [Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp)](#bt_sao_tam_hop) | A: 3 | A | Giữ nguyên |
| Bát Tự | [Tuổi vào đại vận (起運)](#bt_khoi_van) | A: 5 | A | Giữ nguyên |
| Lục Hào | [Quái thân (卦身)](#lh_quai_than) | A: 1, B: 1 | B | Giữ phép tính, thêm ghi chú trong kết quả |
| Lục Hào | [Phục thần (伏神)](#lh_phuc_than) | A: 2 | A | Giữ nguyên |
| Thất Chính Tứ Dư | [Ranh mười hai cung (過宮度數)](#tc_cung_do) | A: 2 | chưa có | Chưa làm, chờ thêm nguồn |

## Bát Tự

<a id="bt_thien_at"></a>
### Thiên Ất Quý Nhân (天乙貴人)

Câu hỏi: Can Canh và can Tân có quý nhân ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_THIEN_AT)`

**Cách A (KHK chọn): Giáp Mậu Canh ở Sửu Mùi; Tân ở Dần Ngọ.** 4 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「甲阳木、戊阳土、庚阳金，皆喜土位。」 Cùng mục chép 「六幸阴金，喜阳火生旺之地，故以马虎为贵」; chữ 幸 là bản chép nhầm chữ 辛.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷07`: 「乙與庚合所以庚用丑為貴人以丙加寅丙與辛合所以辛用寅為貴人」 Dẫn 蠡海集; sách còn giải bằng phép can đức hợp, ra cùng bảng.
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「天乙：昼贵人，未申酉亥丑子丑寅卯巳」 Mười chữ xếp theo mười can Giáp đến Quý; dòng kế là quý nhân đêm 丑子亥酉未申未午巳卯.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「甲戊庚兮是牛鄉」 Bài 晝貴人詩; câu cuối bản chép ghi 穴辛逢馬, chữ 穴 có lẽ là 六.

**Cách B: Giáp Mậu ở Sửu Mùi; Canh Tân ở Dần Ngọ.** 2 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲戊兼牛羊，乙己鼠猴乡，丙丁猪鸡位，壬癸兔蛇藏，庚辛逢马虎，此是贵人方。」 Phần đầu của chính sách này lại chép 「如甲戊庚牛羊」, tức hai chỗ không khớp nhau.
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「日贵者何？即甲戊兼牛羊之类。」 Chỉ có câu đầu, không chép hết bài nên không biết Canh xếp vào đâu.

**Kết luận (giữ nguyên).** Bốn sách theo cách A, trong đó Tam Mệnh Thông Hội và Hiệp Kỷ Biện Phương Thư giải thích từng can vì sao (can đức hợp, dương quý đi thuận, âm quý đi nghịch), ra đúng Canh ở Sửu Mùi. Cách B chỉ có một bài vè chép đủ, và chính sách chép nó cũng có chỗ viết theo cách A. KHK giữ cách A.

<a id="bt_tang_can"></a>
### Can tàng trong chi (地支藏干)

Câu hỏi: Mỗi chi chứa những can nào?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bat_tu_cli.py (HIDDEN_STEMS)`

**Cách A (KHK chọn): Tý Quý; Sửu Kỷ Quý Tân; Dần Giáp Bính Mậu; Mão Ất; Thìn Mậu Ất Quý; Tỵ Bính Mậu Canh; Ngọ Đinh Kỷ; Mùi Kỷ Đinh Ất; Thân Canh Nhâm Mậu; Dậu Tân; Tuất Mậu Tân Đinh; Hợi Nhâm Giáp.** 2 sách.

- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「子宫癸水在其中，丑癸辛金己土同；寅宫甲木兼丙戊，卯宫乙木独相逢。」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「子藏癸水是禄位，丑己三分辛及癸。」 Bài 十二支中所藏法, đủ mười hai chi, trùng bảng A.

**Cách B: Bảng can nắm lệnh theo ngày trong tháng (Mão có Giáp và Ất, Ngọ có Bính và Đinh, Dậu có Canh và Tân, Tý có Nhâm và Quý).** 1 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「二月建卯，卯中有甲木用事七日，乙木二十三日；」 Mục 论人元司事: đây là bảng chia ngày nắm lệnh của tháng, không phải bài can tàng.

**Kết luận (giữ nguyên).** Hai bài vè can tàng của Uyên Hải Tử Bình và Thần Phong Thông Khảo trùng nhau cả mười hai chi. Bảng của Tam Mệnh Thông Hội trả lời câu hỏi khác (trong tháng, can nào nắm lệnh bao nhiêu ngày), nên không tính là phiếu ngược. KHK giữ bảng A và chưa làm bảng chia ngày nắm lệnh.

<a id="bt_loc"></a>
### Lộc của mười can (十干祿)

Câu hỏi: Lộc của Mậu và Kỷ ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_LOC)`

**Cách A (KHK chọn): Giáp Dần, Ất Mão, Bính Mậu Tỵ, Đinh Kỷ Ngọ, Canh Thân, Tân Dậu, Nhâm Hợi, Quý Tý.** 5 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷五`: 「戊生寅死酉，己生酉死寅，就禄于巳午，」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲禄到寅，乙禄到卯，丙戊禄在巳，丁己禄居午，庚禄居申，辛禄居酉，壬禄居亥，癸禄居子。」
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「丙戊禄在巳、午为阳刃、子为飞刃唐符、丑为国印。」
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷02`: 「戊禄巳」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「如甲禄在寅，卯为阳刃。」 Chỉ nêu ví dụ can Giáp.

**Kết luận (giữ nguyên).** Năm sách đều chép như nhau, không có dị bản.

<a id="bt_duong_nhan"></a>
### Dương Nhận (羊刃, 陽刃)

Câu hỏi: Can âm (Ất Đinh Kỷ Tân Quý) có Nhận không?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (than_sat_targets)`

**Cách A (KHK chọn): Chỉ năm can dương có Nhận, ở chi đứng ngay sau Lộc.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「子平以甲丙戊庚壬五阳干有刃，乙丁巳辛癸五阴干无刃，」 Chữ 巳 là bản chép nhầm chữ 己.
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「此禄前一位，是惟阳位有刃，阴位无矣。」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「夫阳刃者，号天上之凶星，作人间之恶杀，以禄前一位是也；如甲禄在寅，卯为阳刃。」 Chỉ nêu ví dụ can dương.

**Cách B: Cả mười can đều có, can âm cũng lấy chi đứng sau Lộc (Ất ở Thìn, Đinh Kỷ ở Mùi, Tân ở Tuất, Quý ở Sửu), gọi là Âm Nhận.** 3 sách.

- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「乙禄到卯、辰为阴刃、戌为飞刃唐符、亥为国印。」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲禄到寅，卯为羊刃，乙禄卯，辰为羊刃。」 Bài 羊刃歌 chép lại cách cũ; phần luận của sách này theo cách A.
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「辰者，乙之正位，为阴木之极；」 Sách chép cách cũ trước, rồi nói phép Tử Bình chỉ lấy can dương.

**Kết luận (quyết bằng suy luận, giữ nguyên).** Số sách hai bên ngang nhau vì hai bộ chép lại cả hai cách. Hai bộ Tử Bình (Tam Mệnh Thông Hội, Thần Phong Thông Khảo) khi kết luận đều nói rõ phép Tử Bình chỉ lấy can dương; cách B là phép cũ và là phép của môn Thất Chính (Quả Lão Tinh Tông), tên cũng khác (Âm Nhận). KHK làm Bát Tự theo Tử Bình nên giữ cách A và ghi cách B là dị bản.

<a id="bt_truong_sinh_tho"></a>
### Trường sinh của Thổ (戊己長生)

Câu hỏi: Mậu và Kỷ khởi vòng trường sinh ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_SINH)`

**Cách A (KHK chọn): Mậu theo Bính, sinh ở Dần; Kỷ theo Đinh, sinh ở Dậu.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷五`: 「戊生寅死酉，己生酉死寅，就禄于巳午，」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「戊日生遇寅月，或寅时。」 Mục 学堂 (học đường là chỗ trường sinh của can ngày); Kỷ ghi ở Dậu.
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「六戊生寅，月令水金。」

**Cách B: Thổ đi cùng Thủy, sinh ở Thân.** 4 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「四生 火生在寅，金生在巳，水土长生居申，木生在亥。」
- Ngọc Chiếu Định Chân Kinh (玉照定真經), trang `玉照定真經 (四庫全書本)`: 「戊己土壬癸水到申」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「申金刚健月支逢，水土长生在此宫；」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「水土长生申，临官亥，丙丁壬癸人得之；」

**Kết luận (quyết bằng suy luận, giữ nguyên).** Cả ba bộ Tử Bình đều chép hai câu, nên đếm phiếu không phân định được. Suy luận: cách B nói về hành Thổ (dùng cho nạp âm và các thần sát tính theo ngũ hành), cách A nói về can Mậu, can Kỷ. Mọi sách đều chép Lộc của Mậu ở Tỵ, Kỷ ở Ngọ (mục bt_loc), mà Lộc chính là cung Lâm Quan của vòng trường sinh; vòng khởi ở Dần mới ra Lâm Quan ở Tỵ, khởi ở Thân thì ra Hợi, trái với bảng Lộc. Vòng trường sinh của KHK tính theo can ngày nên giữ cách A.

<a id="bt_am_can_nghich"></a>
### Vòng trường sinh của can âm (陽生陰死)

Câu hỏi: Can âm có đi nghịch (chỗ can dương sinh là chỗ can âm tử) không?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (truong_sinh)`

**Cách A (KHK chọn): Có. Can dương đi thuận, can âm đi nghịch.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「阳生阴死，阳死阴生，循环逆顺，变化见矣。」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「阳生阴死，阳死阴生，循环逆顺，变化见矣！」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「阳生阴死，阳死阴生，循环逆顺，变化见矣。」

**Cách B: Không nên câu nệ; xét vượng suy thì can âm đi cùng can dương.** 2 sách.

- Trích Thiên Tủy (滴天髓), trang `滴天髓/03`: 「陽順陰逆，其理固殊，陽生陰死，其論勿執。」
- Trích Thiên Tủy Xiển Vi (滴天髓闡微), trang `滴天髓闡微`: 「若论命理，则不专以顺逆为凭，」

**Kết luận (giữ phép tính, thêm ghi chú trong kết quả).** Ba sách theo cách A, hai sách (cùng một dòng Trích Thiên Tủy) bác. KHK giữ cách A để gọi tên mười hai cung, và ghi thêm lời Trích Thiên Tủy vào kết quả để người xem biết đừng lấy riêng chữ Tử, Tuyệt của can âm mà kết luận yếu.

<a id="bt_thien_duc"></a>
### Thiên Đức (天德)

Câu hỏi: Thiên Đức của mười hai tháng ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_THIEN_DUC)`

**Cách A (KHK chọn): Giêng Đinh, hai Thân (Khôn), ba Nhâm, tư Tân, năm Hợi (Càn), sáu Giáp, bảy Quý, tám Dần (Cấn), chín Bính, mười Ất, một Tỵ (Tốn), chạp Canh.** 4 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「天德贵人，正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚之例。」
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「正丁二坤宫三壬四辛同五乾六甲上七癸八寅同九丙十居乙子巽丑庚中」
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「堪輿經曰天徳者正月丁二月坤三月壬四月辛五月乾六月甲七月癸八月艮九月丙十月乙十一月巽十二月庚」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「天德合，如正月丁与壬合，二月坤与巽合，三月壬与丁合，四月辛与丙合，余照此。」 Chỉ nêu bốn tháng đầu, trùng bảng A.

**Cách B: Như A, riêng tháng một ghi chữ Tý.** 1 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「十一月生见子字，十二月生见庚字，此为天德。」 Cùng sách, chỗ khác chép 子巽 (tháng Tý ở Tốn); chữ 子 ở đây có lẽ là chép nhầm chữ 巳.

**Kết luận (thêm mới vào phép tính).** Bốn sách trùng nhau. Trước đây KHK chưa an Thiên Đức vì bản chép Tam Mệnh Thông Hội chỉ nêu bốn tháng; nay đủ căn cứ nên thêm. Bốn tháng giữa mùa sách ghi quẻ Khôn, Càn, Cấn, Tốn; Thần Phong Thông Khảo và Tinh Học Đại Thành cho biết trên lá số thì xét chi Thân, Hợi, Dần, Tỵ. Chỗ ghi Tý ở tháng một chỉ có một lần và trái với chính sách ấy, KHK không theo.

<a id="bt_nguyet_duc"></a>
### Nguyệt Đức (月德)

Câu hỏi: Nguyệt Đức của mười hai tháng ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_NGUYET_DUC)`

**Cách A (KHK chọn): Dần Ngọ Tuất ở Bính; Thân Tý Thìn ở Nhâm; Hợi Mão Mùi ở Giáp; Tỵ Dậu Sửu ở Canh.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「申子辰会酉出，庚入垣于壬；」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「寅午戌月在丙，申子辰月在壬，亥卯未月在甲，巳酉丑月在庚，此为月德。」
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰月徳者正五九月在丙二六十月在甲三七十一月在壬四八十二月在庚」

**Kết luận (giữ nguyên).** Năm sách chép như nhau, không có dị bản.

<a id="bt_sao_tam_hop"></a>
### Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp)

Câu hỏi: Dịch Mã, Hàm Trì, Kiếp Sát an theo chi năm ra sao?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_by_cuc)`

**Cách A (KHK chọn): Thân Tý Thìn có Mã ở Dần, Hàm Trì ở Dậu, Kiếp Sát ở Tỵ; ba nhóm còn lại xoay theo.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「申子辰人，马在寅」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「寅午戌生见申字,申子辰生见寅字,巳酉丑生见亥字,亥卯未生见巳字,此为驿马。」
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「咸池：主色欲，酉午卯子酉午卯子酉午卯子。」 Mười hai chữ xếp theo chi năm Tý đến Hợi; dòng Kiếp Sát là 巳寅亥申 lặp ba lần.

**Kết luận (giữ nguyên).** Năm sách chép như nhau, không có dị bản.

<a id="bt_khoi_van"></a>
### Tuổi vào đại vận (起運)

Câu hỏi: Đổi số ngày tới tiết ra tuổi vào vận thế nào?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bat_tu_cli.py (đại vận)`

**Cách A (KHK chọn): Ba ngày tính một năm.** 5 sách.

- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「折除乃三日为年；」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「古人以大运则一辰十岁，折除以三日为年者何？」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「折除三日，为一岁，」
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註), trang `珞琭子三命消息賦註 (四庫全書本)/卷上`: 「運行則一辰十嵗折除乃三日為年」
- Lý Hư Trung Mệnh Thư (李虛中命書), trang `李虛中命書 (四庫全書本)/卷下`: 「十干分之為月三日成之一年」 Cùng câu: 陽男隂女順而理隂男陽女逆而推 (dương nam âm nữ đi thuận, âm nam dương nữ đi nghịch), trùng cách KHK đang tính.

**Kết luận (giữ nguyên).** Năm sách chép như nhau, không có dị bản.

## Lục Hào

<a id="lh_quai_than"></a>
### Quái thân (卦身)

Câu hỏi: Có tính quái thân không, và dùng nó ra sao?

Chỗ tính trong KHK: `skills/khk-luc-hao/scripts/luc_hao_cli.py (quai_than)`

**Cách A: Có. Hào Thế dương thì đếm từ Tý, hào Thế âm thì đếm từ Ngọ, đếm từ hào sơ tới hào Thế; coi quái thân như thân thứ sáu.** 1 sách.

- Hỏa Châu Lâm (火珠林), trang `火珠林`: 「曰：阳世则从子月起，阴世还当午月生，此即卦身也。」 Cùng mục: 「卦身当一亲」 (quái thân tính là một thân), và khi hào Thế gặp không vong thì xem quái thân.

**Cách B (KHK chọn): Không dùng. Thử nhiều quẻ không nghiệm, chỉ xem hào Thế.** 1 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「野鶴曰卦身亦不驗﹐亦用世爻。」

**Kết luận (quyết bằng suy luận, giữ phép tính, thêm ghi chú trong kết quả).** Mỗi bên một sách, số phiếu không phân định được. Suy luận: Tăng San Bốc Dịch soạn sau, tác giả nói rõ đã thử trên quẻ thật rồi mới bỏ, và toàn bộ phép an quẻ của KHK theo sách này. Vì vậy KHK vẫn không dùng quái thân để luận, nhưng nay in thêm quái thân tính theo Hỏa Châu Lâm như một dữ kiện, kèm lời Tăng San Bốc Dịch. Phép tính đã kiểm: với mười hai quẻ tiêu tức (Càn, Cấu, Độn, Bĩ, Quan, Bác, Khôn, Phục, Lâm, Thái, Đại Tráng, Quải) quái thân ra đúng tháng của quẻ.

<a id="lh_phuc_than"></a>
### Phục thần (伏神)

Câu hỏi: Khi dụng thần không hiện trên quẻ thì tìm ở đâu?

Chỗ tính trong KHK: `skills/khk-luc-hao/scripts/luc_hao_cli.py (useful.fushen)`

**Cách A (KHK chọn): Tìm ở quẻ đầu của cung (quẻ thuần); hào ấy nằm phục dưới hào cùng vị trí của quẻ đang xem.** 2 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「則本宮首卦尋之﹐因本宮首卦﹐父子財官六親俱全之故耳」
- Hỏa Châu Lâm (火珠林), trang `火珠林`: 「曰：本宫之六亲在飞象之下，为之亲王，为之伏神。」

**Kết luận (giữ nguyên).** Hai sách chép như nhau, không có dị bản.

## Thất Chính Tứ Dư

<a id="tc_cung_do"></a>
### Ranh mười hai cung (過宮度數)

Câu hỏi: Mười hai cung chia theo mốc nào?

Chỗ tính trong KHK: `skills/khk-tam-thuc/scripts/khk_qizheng.py (ci_of)`

**Cách A (KHK chọn): Chia theo độ của hai mươi tám tú. Thìn từ Chẩn 10, Mão từ Đê 1, Dần từ Vĩ 3, Sửu từ Đẩu 4, Tý từ Nữ 2, Hợi từ Nguy 12, Tuất từ Khuê 1, Dậu từ Vị 3, Thân từ Tất 6, Mùi từ Tỉnh 8, Ngọ từ Liễu 3, Tỵ từ Trương 15.** 2 sách.

- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「斗四、牛、女丑宫真。」 Bài 度数所在, đủ mười hai cung.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「氐一過卯尾三寅　斗三度兮丑中陳女至一度方過子　危十二度亥中陳奎一入戌胃三酉」 Bài 約二十八宿過宫度數歌. Bốn mốc lệch đúng một độ so với bài kia (Đẩu 3, Nữ 1, Trương 14, Chẩn 9) vì cách đếm: qua hết độ thứ ba tức là vào độ thứ tư. Sách tự ghi đây là số ước lược.

**Kết luận (chưa làm, chờ thêm nguồn).** Hai sách Thất Chính đều gắn ranh cung vào độ của các tú, tức theo sao thật trên trời. KHK hiện mới in mười hai thứ chia đều 30° tính từ điểm Đông chí, là một hệ khác, và chưa in cung theo cách của sách. Chưa đổi ngay vì độ trong sách là độ cổ (vòng trời 365,25 độ) đo theo xích đạo và theo sao mốc đời Nguyên Minh, còn KHK đang đo theo hoàng đạo; quy đổi sai một hai độ là sang cung khác. Việc cần làm: dựng bảng quy đổi có ca kiểm rồi mới in thêm cung theo sách, giữ mười hai thứ hiện có làm lớp tham khảo.

## Sách đã dùng để đối chiếu

- Trích Thiên Tủy (滴天髓): 1 điểm
- Trích Thiên Tủy Xiển Vi (滴天髓闡微): 1 điểm
- Quả Lão Tinh Tông (果老星宗): 5 điểm
- Hỏa Châu Lâm (火珠林): 2 điểm
- Lý Hư Trung Mệnh Thư (李虛中命書): 1 điểm
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註): 1 điểm
- Tam Mệnh Thông Hội (三命通會): 10 điểm
- Thần Phong Thông Khảo (神峰通考): 10 điểm
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書): 3 điểm
- Tinh Học Đại Thành (星學大成): 4 điểm
- Uyên Hải Tử Bình (淵海子平): 7 điểm
- Ngọc Chiếu Định Chân Kinh (玉照定真經): 1 điểm
- Tăng San Bốc Dịch (增刪卜易): 2 điểm

## Môn chưa đối chiếu chéo được

Các môn dưới đây mới có một sách có bản công khai, nên chưa có gì để so.

- Tử Vi: chỉ có Tử Vi Đẩu Số Toàn Thư (紫微斗數全書). 紫微斗數全集 và 紫微斗數捷覽 chưa có bản công khai.
- Mai Hoa: chỉ có Mai Hoa Dịch Số (梅花易數). Sổ nguồn chỉ có một sách cho môn này.
- Chọn ngày: chỉ có Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書). Sổ nguồn chỉ có một sách cho môn này; bảng Thiên Đức, Nguyệt Đức, Thiên Ất của sách đã được dùng làm phiếu ở phần Bát Tự.
- Thái Ất: chỉ có Thái Ất Kim Kính Thức Kinh (太乙金鏡式經). Sổ nguồn chỉ có một sách cho môn này.
- Hướng nhà: chỉ có Dương Trạch Thập Thư (陽宅十書). 八宅明鏡 chưa có bản công khai; 地理辨正 thuộc phái khác.

## Sách có bản công khai nhưng chưa góp được vào phép tính

- Cùng Thông Bảo Giám (窮通寶鑑): Sách luận dụng thần điều hậu cho từng can ngày theo từng tháng. KHK không tự định dụng thần (engine chặn QIONGTONG_CLIMATE_V1), nên sách chưa có bảng tính nào để đối chiếu. Việc tiếp theo: trích thành thẻ lời sách theo can ngày và mùa sinh.
- Bốc Phệ Chính Tông (卜筮正宗): Bản công khai mới có bài tựa; mười bốn quyển chưa có chữ, nên chưa đọc được quy tắc nào.
- Địa Lý Biện Chính (地理辨正): Sách thuộc phái Huyền Không. Bản công khai mới chép tới quyển 2 (Thanh Nang Kinh, Thanh Nang Tự); quyển 3 đến 5 chỉ có tên bài. Phần đã chép không có đoạn nào nói về cung mệnh hay tám sao du niên của Bát Trạch, và KHK chưa có môn Huyền Không, nên chưa có điểm chung để đối chiếu.

## Sách chưa có bản công khai

Chưa đọc được nên không tính phiếu, chỉ giữ tên trong sổ nguồn.

- Tử Bình Chân Thuyên (子平真詮)
- Tử Vi Đẩu Số Toàn Tập (紫微斗數全集)
- Tử Vi Đẩu Số Tiệp Lãm (1581) (新刻纂集紫微斗數捷覽)
- Bát Trạch Minh Kính (八宅明鏡)
