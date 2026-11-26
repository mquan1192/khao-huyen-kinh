# Đối chiếu chéo giữa các sách

File này sinh tự động từ `sources/doi_chieu.yaml` bằng `python sources/tools/doi_chieu.py --write`. Đừng sửa tay.

Ngày đọc các bản chép: 2026-11-26. Mọi câu trích chép đúng từng chữ từ bản chép trên zh.wikisource, kể cả chữ giản thể và chữ bản chép viết nhầm; kiểm lại bằng `--online`.

**Cách chọn.** Chủ nhà dặn ngày 2026-11-26: lấy kết quả trùng nhiều nhất giữa các sách; khi các sách lệch nhau nhiều thì suy luận kỹ nên dùng bản nào và ghi lý do. Mỗi sách chỉ tính một phiếu cho một cách, dù nhắc nhiều lần. Sách chép lại cả hai cách thì được ghi ở cả hai bên.

Đã đối chiếu 19 điểm trên 27 bộ sách. 7 điểm có sách chép khác nhau; 2 điểm số sách không phân định được, phải quyết bằng suy luận; 3 điểm làm thay đổi phép tính của KHK.

## Tóm tắt

| Môn | Điểm đối chiếu | Số sách theo từng cách | KHK dùng | Kết quả |
|---|---|---|---|---|
| Bát Tự | [Thiên Ất Quý Nhân (天乙貴人)](#bt_thien_at) | A: 8, B: 4 | A | Giữ nguyên |
| Bát Tự | [Can tàng trong chi (地支藏干)](#bt_tang_can) | A: 2, B: 1 | A | Giữ nguyên |
| Bát Tự | [Lộc của mười can (十干祿)](#bt_loc) | A: 9 | A | Giữ nguyên |
| Bát Tự | [Dương Nhận (羊刃, 陽刃)](#bt_duong_nhan) | A: 3, B: 3, C: 2 | A | Giữ nguyên |
| Bát Tự | [Trường sinh của Thổ (戊己長生)](#bt_truong_sinh_tho) | A: 3, B: 6, C: 2 | A | Giữ nguyên |
| Bát Tự | [Vòng trường sinh của can âm (陽生陰死)](#bt_am_can_nghich) | A: 3, B: 2 | A | Giữ phép tính, thêm ghi chú trong kết quả |
| Bát Tự | [Thiên Đức (天德)](#bt_thien_duc) | A: 7, B: 1 | A | Thêm mới vào phép tính |
| Bát Tự | [Nguyệt Đức (月德)](#bt_nguyet_duc) | A: 6 | A | Giữ nguyên |
| Bát Tự | [Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp)](#bt_sao_tam_hop) | A: 5 | A | Giữ nguyên |
| Bát Tự | [Tuổi vào đại vận (起運)](#bt_khoi_van) | A: 6 | A | Giữ nguyên |
| Lục Hào | [Quái thân (卦身)](#lh_quai_than) | A: 3, B: 1 | A | Thêm mới vào phép tính |
| Lục Hào | [Phục thần (伏神)](#lh_phuc_than) | A: 3 | A | Giữ nguyên |
| Chọn ngày | [Thiên Xá (天赦)](#tn_thien_xa) | A: 4 | A | Giữ nguyên |
| Chọn ngày | [Thiên Ân (天恩)](#tn_thien_an) | A: 3 | A | Giữ nguyên |
| Chọn ngày | [Mẫu Thương (母倉)](#tn_mau_thuong) | A: 3 | A | Giữ nguyên |
| Kỳ Môn | [Số cục theo tiết khí (陰陽遁局)](#km_cuc_tiet_khi) | A: 3 | A | Giữ nguyên |
| Thái Ất | [Thái Ất đi cung (太乙行宮)](#ta_hanh_cung) | A: 2 | A | Giữ nguyên |
| Thất Chính Tứ Dư | [Ranh mười hai cung (過宮度數)](#tc_cung_do) | A: 4 | A | Thêm mới vào phép tính |
| Hướng nhà | [Bài Đại Du Niên (大遊年歌)](#pt_dai_du_nien) | A: 2 | A | Giữ nguyên |

## Bát Tự

<a id="bt_thien_at"></a>
### Thiên Ất Quý Nhân (天乙貴人)

Câu hỏi: Can Canh và can Tân có quý nhân ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_THIEN_AT)`

**Cách A (KHK chọn): Giáp Mậu Canh ở Sửu Mùi; Tân ở Dần Ngọ.** 8 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「甲阳木、戊阳土、庚阳金，皆喜土位。」 Cùng mục chép 「六幸阴金，喜阳火生旺之地，故以马虎为贵」; chữ 幸 là bản chép nhầm chữ 辛.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷07`: 「乙與庚合所以庚用丑為貴人以丙加寅丙與辛合所以辛用寅為貴人」 Dẫn 蠡海集; sách còn giải bằng phép can đức hợp, ra cùng bảng.
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「天乙：昼贵人，未申酉亥丑子丑寅卯巳」 Mười chữ xếp theo mười can Giáp đến Quý; dòng kế là quý nhân đêm 丑子亥酉未申未午巳卯.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「甲戊庚兮是牛鄉」 Bài 晝貴人詩; câu cuối bản chép ghi 穴辛逢馬, chữ 穴 có lẽ là 六.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「甲戊庚牛羊，乙庚鼠猴鄉，丙丁豬雞位，壬癸兔蛇藏，六辛逢馬虎，此是貴人強。」 Mục 天乙貴神. Bản chép ghi 乙庚, có lẽ là 乙己.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷5`: 「天乙貴人歌曰甲戊庚牛羊乙巳鼠猴鄉丙丁豬鷄位」 Bản chép ghi 乙巳, tức 乙己; câu cuối 六辛逢馬虎.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「用甲戊庚者，取三奇之意也。占六壬課用此。」 Sách này chép cả hai bài và chia việc: bài này dùng cho Lục Nhâm.
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/74`: 「六辛逢马虎」

**Cách B: Giáp Mậu ở Sửu Mùi; Canh Tân ở Dần Ngọ.** 4 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲戊兼牛羊，乙己鼠猴乡，丙丁猪鸡位，壬癸兔蛇藏，庚辛逢马虎，此是贵人方。」 Phần đầu của chính sách này lại chép 「如甲戊庚牛羊」, tức hai chỗ không khớp nhau.
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「日贵者何？即甲戊兼牛羊之类。」 Chỉ có câu đầu, không chép hết bài nên không biết Canh xếp vào đâu.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「甲戊兼牛羊，乙巳鼠猴鄉，丙丁豬雞位，壬癸蛇免藏，庚辛逢馬虎，此是貴人方。凡占周易卦，用此貴人。」 Bài thứ hai, sách dặn dùng khi bói quẻ Dịch.
- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「壬癸兔蛇藏﹐庚辛逢馬虎﹐此是貴人方。」 星煞章 第三十三, sách bói quẻ Dịch.

**Kết luận (giữ nguyên).** Tám sách theo cách A, bốn sách có chép cách B (Ngọc Hạp Ký chép cả hai). Tam Mệnh Thông Hội và Hiệp Kỷ Biện Phương Thư giải thích từng can vì sao (can đức hợp, dương quý đi thuận, âm quý đi nghịch), ra đúng Canh ở Sửu Mùi. Ngọc Hạp Ký còn chia việc: cách A dùng cho Lục Nhâm, cách B dùng khi bói quẻ Dịch, và Tăng San Bốc Dịch (sách bói quẻ) đúng là chép cách B; riêng Dịch Lâm Bổ Di cũng là sách bói quẻ mà chép cách A. Bát Tự của KHK giữ cách A. Skill Lục Hào hiện không tính quý nhân nên không bị ảnh hưởng.

Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên chưa tính phiếu): 選擇紀要/上編 (chép cả hai bài); 事林廣記/續集/卷11 (bài 六辛逢馬虎, cách A); 祛疑説 (bài 庚辛逢馬虎, cách B); 説郛 (四庫全書本)/卷073上 (cách B); 御定子史精華 (四庫全書本)/卷116 (cách B).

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

**Cách A (KHK chọn): Giáp Dần, Ất Mão, Bính Mậu Tỵ, Đinh Kỷ Ngọ, Canh Thân, Tân Dậu, Nhâm Hợi, Quý Tý.** 9 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷五`: 「戊生寅死酉，己生酉死寅，就禄于巳午，」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲禄到寅，乙禄到卯，丙戊禄在巳，丁己禄居午，庚禄居申，辛禄居酉，壬禄居亥，癸禄居子。」
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「丙戊禄在巳、午为阳刃、子为飞刃唐符、丑为国印。」
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷02`: 「戊禄巳」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「如甲禄在寅，卯为阳刃。」 Chỉ nêu ví dụ can Giáp.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「甲禄在寅，命得寅以坐之，遇丑以向之，逢申以破之，见卯以背之」 Cùng sách: 「戊己之人，寄旺於丙丁」.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷5`: 「如甲禄在寅乙禄在卯甲辰旬寅卯空」 Mục 無禄日.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「甲祿在寅，乙祿在卯」
- Tam Mệnh Chỉ Mê Phú (三命指迷賦), trang `三命指迷賦 (四庫全書本)/卷上`: 「禄者甲禄在寅」

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản.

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

**Cách C: Âm Nhận là chi đứng ngay trước Lộc (người Giáp gặp Sửu), khác hẳn với Nhận đứng sau Lộc.** 2 sách.

- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「禄后一辰曰阴刃，男得之妨妻族亲，女得之，妨夫族亲」 Cùng sách: 「羊刃者，禄前一辰是也」, không nói riêng can dương hay can âm.
- Tam Mệnh Chỉ Mê Phú (三命指迷賦), trang `三命指迷賦 (四庫全書本)`: 「隂刃妨夫者禄後一辰名隂刃也」 Lời chú: người Giáp gặp Sửu.

**Kết luận (quyết bằng suy luận, giữ nguyên).** Số sách hai bên A và B ngang nhau vì hai bộ chép lại cả hai cách. Hai bộ Tử Bình (Tam Mệnh Thông Hội, Thần Phong Thông Khảo) khi kết luận đều nói rõ phép Tử Bình chỉ lấy can dương; cách B là phép cũ và là phép của môn Thất Chính (Quả Lão Tinh Tông), tên cũng khác (Âm Nhận). Hai sách đời Tống (Ngũ Hành Tinh Kỷ, Tam Mệnh Chỉ Mê Phú) lại dùng tên Âm Nhận cho chi đứng trước Lộc, tức một thần sát khác, không phải Nhận của can âm. KHK làm Bát Tự theo Tử Bình nên giữ cách A và ghi cách B, C là dị bản.

<a id="bt_truong_sinh_tho"></a>
### Trường sinh của Thổ (戊己長生)

Câu hỏi: Mậu và Kỷ khởi vòng trường sinh ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_SINH)`

**Cách A (KHK chọn): Mậu theo Bính, sinh ở Dần; Kỷ theo Đinh, sinh ở Dậu.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷五`: 「戊生寅死酉，己生酉死寅，就禄于巳午，」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「戊日生遇寅月，或寅时。」 Mục 学堂 (học đường là chỗ trường sinh của can ngày); Kỷ ghi ở Dậu.
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「六戊生寅，月令水金。」

**Cách B: Thổ đi cùng Thủy, sinh ở Thân.** 6 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「四生 火生在寅，金生在巳，水土长生居申，木生在亥。」
- Ngọc Chiếu Định Chân Kinh (玉照定真經), trang `玉照定真經 (四庫全書本)`: 「戊己土壬癸水到申」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「申金刚健月支逢，水土长生在此宫；」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「水土长生申，临官亥，丙丁壬癸人得之；」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「水土生申，陰陽家之說也，土生於巳，醫家之說也」 Dẫn Lý Hư Trung thư; nói về hành Thổ.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「如宫姓屬土長生於申則巳年氣絶」 Nói về họ thuộc hành Thổ (ngũ tính), không nói về can Mậu Kỷ.

**Cách C: Thổ sinh ở Tỵ (thuyết của nhà y; có sách chia thể sinh ở Tỵ, dụng sinh ở Thân).** 2 sách.

- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「體生於巳，乘父母之祿，用生於申，繼父母之位而生也。」 Thể của Thổ sinh ở Tỵ, dụng của Thổ sinh ở Thân.
- Ngũ Hành Đại Nghĩa (五行大義), trang `五行大義/1`: 「土王四季。本生於巳。」 Sách đời Tùy. Quyển 2 lại chép Thổ 「寄行於寅。生於卯」, và chia riêng cho Thổ ở Thìn Tuất Sửu Mùi.

**Kết luận (quyết bằng suy luận, giữ nguyên).** Đếm phiếu thì cách B nhiều nhất (sáu sách), cách A ba sách, cách C hai sách; KHK vẫn giữ cách A, quyết bằng suy luận. Lý do: các câu của cách B và C nói về hành Thổ (dùng cho nạp âm, ngũ tính, thần sát tính theo ngũ hành), không nói về can Mậu, can Kỷ; ba bộ Tử Bình chép cả hai câu, mỗi câu dùng cho một việc. Mọi sách đều chép Lộc của Mậu ở Tỵ, Kỷ ở Ngọ (mục bt_loc, chín sách không lệch), mà Lộc chính là cung Lâm Quan của vòng trường sinh; vòng khởi ở Dần mới ra Lâm Quan ở Tỵ, khởi ở Thân thì ra Hợi, trái với bảng Lộc. Vòng trường sinh của KHK tính theo can ngày nên giữ cách A. Nếu sau này KHK tính trường sinh theo nạp âm thì phải dùng cách B.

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

**Cách A (KHK chọn): Giêng Đinh, hai Thân (Khôn), ba Nhâm, tư Tân, năm Hợi (Càn), sáu Giáp, bảy Quý, tám Dần (Cấn), chín Bính, mười Ất, một Tỵ (Tốn), chạp Canh.** 7 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「天德贵人，正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚之例。」
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「正丁二坤宫三壬四辛同五乾六甲上七癸八寅同九丙十居乙子巽丑庚中」
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「堪輿經曰天徳者正月丁二月坤三月壬四月辛五月乾六月甲七月癸八月艮九月丙十月乙十一月巽十二月庚」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「天德合，如正月丁与壬合，二月坤与巽合，三月壬与丁合，四月辛与丙合，余照此。」 Chỉ nêu bốn tháng đầu, trùng bảng A.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「正丁二坤宮，三壬四辛同，五亥六是甲，七癸八艮宮，九丙十乙處，子巳必有功，庚居丑月內」 Dẫn 神白經. Ghi thẳng tháng năm là Hợi, tháng một là Tỵ, đúng cách KHK đổi Càn ra Hợi, Tốn ra Tỵ.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「堪輿經曰天德者正月丁二月坤三月壬四月辛五月乾六月甲七月癸八月艮九月丙十月乙十一月巽十二月庚」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「正丁二坤宮，三壬四辛同，五乾六甲上，七癸八艮中，九丙十居乙，子巽五在庚。」 Chữ 五 ở câu cuối là bản chép nhầm chữ 丑.

**Cách B: Như A, riêng tháng một ghi chữ Tý.** 1 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「十一月生见子字，十二月生见庚字，此为天德。」 Cùng sách, chỗ khác chép 子巽 (tháng Tý ở Tốn); chữ 子 ở đây có lẽ là chép nhầm chữ 巳.

**Kết luận (thêm mới vào phép tính).** Bảy sách trùng nhau. Trước đây KHK chưa an Thiên Đức vì bản chép Tam Mệnh Thông Hội chỉ nêu bốn tháng; nay đủ căn cứ nên thêm. Bốn tháng giữa mùa sách ghi quẻ Khôn, Càn, Cấn, Tốn; Thần Phong Thông Khảo và Tinh Học Đại Thành cho biết trên lá số thì xét chi Thân, Hợi, Dần, Tỵ; Ngũ Hành Tinh Kỷ ghi thẳng Hợi và Tỵ. Chỗ ghi Tý ở tháng một chỉ có một lần và trái với chính sách ấy, KHK không theo.

<a id="bt_nguyet_duc"></a>
### Nguyệt Đức (月德)

Câu hỏi: Nguyệt Đức của mười hai tháng ở đâu?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_NGUYET_DUC)`

**Cách A (KHK chọn): Dần Ngọ Tuất ở Bính; Thân Tý Thìn ở Nhâm; Hợi Mão Mùi ở Giáp; Tỵ Dậu Sửu ở Canh.** 6 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「申子辰会酉出，庚入垣于壬；」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「寅午戌月在丙，申子辰月在壬，亥卯未月在甲，巳酉丑月在庚，此为月德。」
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰月徳者正五九月在丙二六十月在甲三七十一月在壬四八十二月在庚」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「正五九月在丙二六十月在甲三七十一月在壬四八十二月在庚」
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰月德者正五九月在丙二六十月在甲三七十一月在壬四八十二月在庚」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「寅午戌月丙為德。亥卯未局甲旺時，申子辰逢壬水是，巳酉醜庚金生輝。」

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản.

<a id="bt_sao_tam_hop"></a>
### Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp)

Câu hỏi: Dịch Mã, Hàm Trì, Kiếp Sát an theo chi năm ra sao?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bo_sung.py (_by_cuc)`

**Cách A (KHK chọn): Thân Tý Thìn có Mã ở Dần, Hàm Trì ở Dậu, Kiếp Sát ở Tỵ; ba nhóm còn lại xoay theo.** 5 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「申子辰人，马在寅」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「寅午戌生见申字,申子辰生见寅字,巳酉丑生见亥字,亥卯未生见巳字,此为驿马。」
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「咸池：主色欲，酉午卯子酉午卯子酉午卯子。」 Mười hai chữ xếp theo chi năm Tý đến Hợi; dòng Kiếp Sát là 巳寅亥申 lặp ba lần.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「申子辰馬在寅」
- Tam Mệnh Chỉ Mê Phú (三命指迷賦), trang `三命指迷賦 (四庫全書本)/卷上`: 「馬者如寅午戌馬在申」

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản.

<a id="bt_khoi_van"></a>
### Tuổi vào đại vận (起運)

Câu hỏi: Đổi số ngày tới tiết ra tuổi vào vận thế nào?

Chỗ tính trong KHK: `skills/khk-bat-tu/scripts/bat_tu_cli.py (đại vận)`

**Cách A (KHK chọn): Ba ngày tính một năm.** 6 sách.

- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「折除乃三日为年；」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「古人以大运则一辰十岁，折除以三日为年者何？」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「折除三日，为一岁，」
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註), trang `珞琭子三命消息賦註 (四庫全書本)/卷上`: 「運行則一辰十嵗折除乃三日為年」
- Lý Hư Trung Mệnh Thư (李虛中命書), trang `李虛中命書 (四庫全書本)/卷下`: 「十干分之為月三日成之一年」 Cùng câu: 陽男隂女順而理隂男陽女逆而推 (dương nam âm nữ đi thuận, âm nam dương nữ đi nghịch), trùng cách KHK đang tính.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「運行則一辰十歲，折除乃三日為年」 Chép lại câu của Lạc Lộc Tử rồi chú.

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản.

## Lục Hào

<a id="lh_quai_than"></a>
### Quái thân (卦身)

Câu hỏi: Có tính quái thân không, và dùng nó ra sao?

Chỗ tính trong KHK: `skills/khk-luc-hao/scripts/luc_hao_cli.py (quai_than)`

**Cách A (KHK chọn): Có. Hào Thế dương thì đếm từ Tý, hào Thế âm thì đếm từ Ngọ, đếm từ hào sơ tới hào Thế; coi quái thân như thân thứ sáu.** 3 sách.

- Hỏa Châu Lâm (火珠林), trang `火珠林`: 「曰：阳世则从子月起，阴世还当午月生，此即卦身也。」 Cùng mục: 「卦身当一亲」 (quái thân tính là một thân), và khi hào Thế gặp không vong thì xem quái thân.
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/1`: 「卦之身，月卦是也。世之身，子午持世身居初之類是也。凡卦身之身，用之爲重。」 Ví dụ của sách: quẻ Cách là quẻ tháng hai, lấy hào sơ Mão làm thân, khớp phép đếm của Hỏa Châu Lâm.
- Hoàng Kim Sách (黃金策), trang `黄金策`: 「世與卦身，以和為貴」 Sách dùng quái thân trong lời đoán, không chép phép tính.

**Cách B: Không dùng. Thử nhiều quẻ không nghiệm, chỉ xem hào Thế.** 1 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「野鶴曰卦身亦不驗﹐亦用世爻。」

**Kết luận (thêm mới vào phép tính).** Ba sách dùng quái thân (Hỏa Châu Lâm chép phép tính, Dịch Lâm Bổ Di gọi là nguyệt quái và cho là quan trọng, Hoàng Kim Sách dùng trong lời đoán); riêng Tăng San Bốc Dịch thử rồi bỏ. Theo số đông, KHK tính và in quái thân theo phép của Hỏa Châu Lâm, kèm lời Tăng San Bốc Dịch để người xem biết có sách không dùng; KHK không tự luận từ quái thân. Phép tính đã kiểm: mười hai quẻ tiêu tức ra đúng tháng của quẻ, và quẻ Cách ra Mão như ví dụ của Dịch Lâm Bổ Di.

<a id="lh_phuc_than"></a>
### Phục thần (伏神)

Câu hỏi: Khi dụng thần không hiện trên quẻ thì tìm ở đâu?

Chỗ tính trong KHK: `skills/khk-luc-hao/scripts/luc_hao_cli.py (useful.fushen)`

**Cách A (KHK chọn): Tìm ở quẻ đầu của cung (quẻ thuần); hào ấy nằm phục dưới hào cùng vị trí của quẻ đang xem.** 3 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「則本宮首卦尋之﹐因本宮首卦﹐父子財官六親俱全之故耳」
- Hỏa Châu Lâm (火珠林), trang `火珠林`: 「曰：本宫之六亲在飞象之下，为之亲王，为之伏神。」
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/1`: 「如六爻不见主象者却取伏神推之」 Ví dụ của sách: 「只有本宫戊午火爲財，又伏在亥水之下」.

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản.

## Chọn ngày

<a id="tn_thien_xa"></a>
### Thiên Xá (天赦)

Câu hỏi: Ngày Thiên Xá là những ngày nào?

Chỗ tính trong KHK: `artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml (天赦)`

**Cách A (KHK chọn): Mùa xuân ngày Mậu Dần, mùa hạ ngày Giáp Ngọ, mùa thu ngày Mậu Thân, mùa đông ngày Giáp Tý.** 4 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰春戊寅夏甲午秋戊申冬甲子是也」
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰春戊寅夏甲午秋戊申冬甲子是也」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「天赦吉日春戊寅，夏甲午，秋戊申，冬甲子。」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「春戊寅夏甲午秋戊申冬甲子」 Mục 天赦日.

**Kết luận (giữ nguyên).** Bốn sách chép giống nhau từng chữ. KHK giữ nguyên.

<a id="tn_thien_an"></a>
### Thiên Ân (天恩)

Câu hỏi: Ngày Thiên Ân là những ngày nào?

Chỗ tính trong KHK: `artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml (天恩)`

**Cách A (KHK chọn): Mười lăm ngày. Giáp Tý tới Mậu Thìn, Kỷ Mão tới Quý Mùi, Kỷ Dậu tới Quý Sửu.** 3 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰常以甲子至戊辰巳卯至癸未巳酉至癸丑凡一十五日」 Bản Tứ Khố viết 巳 thay 己.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「天恩吉日甲子，乙丑，丙寅，丁卯，戊辰，已卯，庚辰，辛巳，壬午，癸未，已酉．庚戌，辛亥，壬子，癸醜。」 Bản chép viết 已 thay 己, 醜 thay 丑.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰常以甲子至戊辰己夘至癸未己酉至癸丑凡一十五日」

**Kết luận (giữ nguyên).** Các sách chép cùng mười lăm ngày. KHK giữ nguyên.

<a id="tn_mau_thuong"></a>
### Mẫu Thương (母倉)

Câu hỏi: Ngày Mẫu Thương theo mùa là những chi nào?

Chỗ tính trong KHK: `artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml (母倉)`

**Cách A (KHK chọn): Xuân Hợi Tý, hạ Dần Mão, thu Thìn Tuất Sửu Mùi, đông Thân Dậu.** 3 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰春亥子夏寅卯秋辰戌丑未冬申酉土王後巳午」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「母倉吉日春亥子，夏寅卯，秋辰戊醜未，冬申酉。土王用事後巳午日。」 Bản chép viết 戊 thay 戌, 醜 thay 丑.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰春亥子夏寅卯秋辰戌丑未冬申酉土王後己午」

**Kết luận (giữ nguyên).** Các sách chép cùng một bảng. Cả ba còn thêm ngày Tỵ, Ngọ sau khi Thổ vượng (mười tám ngày cuối mỗi mùa); phần này engine của KHK ghi là tính theo ngữ cảnh.

## Kỳ Môn

<a id="km_cuc_tiet_khi"></a>
### Số cục theo tiết khí (陰陽遁局)

Câu hỏi: Mỗi tiết khí dùng ba cục nào cho thượng, trung, hạ nguyên?

Chỗ tính trong KHK: `artifact/ENGINE/CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py (JU_TABLE)`

**Cách A (KHK chọn): Đông chí và Kinh trập 1 7 4, Tiểu hàn 2 8 5, Đại hàn và Xuân phân 3 9 6, Lập xuân 8 5 2 ... Hạ chí và Bạch lộ 9 3 6, Tiểu thử 8 2 5 ... Đại tuyết 4 7 1.** 3 sách.

- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷九`: 「坎冬至一七四小寒二八五大寒三九六」 Sách binh thư đời Đường, bảng đủ hai mươi bốn tiết xếp theo tám cung. Bản chép viết 驚螫, 霜隆.
- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「冬至惊蜇一七四，夏至白露九三六，小寒二八五相随，小暑八二五之间。大寒春分三九六，大暑秋分七一四，芒种六三九是仪，立秋二五八循环。谷雨小满五二八，霜降小雪五八二，立春八五二相宜，大雪四七一相关。清明立夏四一七，处暑排来一四七，雨水九六三为奇，立冬寒露六九三。」 Bài 阴阳二遁顺逆起例, đủ hai mươi bốn tiết.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「冬至驚蟄一七四小寒二八五為次大寒春分三九六立春八五二為局雨水九六三無失清明立夏四一七穀雨小滿五二八芒種六三九為法」 陽遁歌; 隂遁歌 chép tiếp ngay sau.

**Kết luận (giữ nguyên).** Ba sách cách nhau cả nghìn năm (Đường, Minh, Thanh) chép cùng một bảng, trùng cả hai mươi bốn tiết với bảng KHK đang dùng (test so từng ô). KHK giữ nguyên. Cách xử lý khi tiết khí và ngày đầu nguyên lệch nhau (siêu thần, tiếp khí, đặt nhuận) các sách nói khác nhau, chưa đưa vào bảng này.

Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên chưa tính phiếu): 易學象數論/遁甲發凡.

## Thái Ất

<a id="ta_hanh_cung"></a>
### Thái Ất đi cung (太乙行宮)

Câu hỏi: Thái Ất ở mỗi cung mấy năm, có vào cung giữa không?

Chỗ tính trong KHK: `skills/khk-tam-thuc/scripts/khk_taiyi.py (taiyi_palace)`

**Cách A (KHK chọn): Mỗi cung ba năm, đi tám cung, không vào cung giữa, hai mươi bốn năm một vòng.** 2 sách.

- Thái Ất Kim Kính Thức Kinh (太乙金鏡式經), trang `太乙金鏡式經 (四庫全書本)/卷01`: 「以太乙小周法二十四除之又不盡以三約之為宫數不滿為入宫以來年數其宫數命起一宫順行八宫不遊中五」
- Thái Ất Bí Thư (太乙秘書), trang `太乙秘書`: 「盖三年一宫，二十七年一周天，但不游中宫，寄在七宫，故二十四年一周天耳。」 Sách này bỏ bội số 288 trước khi chia 24, Kim Kính bỏ 360 rồi 72; cả ba số đều chia hết cho 24 nên ra cùng cung.

**Kết luận (giữ nguyên).** Hai sách chép cùng phép. KHK giữ nguyên.

## Thất Chính Tứ Dư

<a id="tc_cung_do"></a>
### Ranh mười hai cung (過宮度數)

Câu hỏi: Mười hai cung chia theo mốc nào?

Chỗ tính trong KHK: `skills/khk-tam-thuc/scripts/khk_qizheng.py (ci_of)`

**Cách A (KHK chọn): Chia theo độ của hai mươi tám tú. Thìn từ Chẩn 10, Mão từ Đê 1, Dần từ Vĩ 3, Sửu từ Đẩu 4, Tý từ Nữ 2, Hợi từ Nguy 12, Tuất từ Khuê 1, Dậu từ Vị 3, Thân từ Tất 6, Mùi từ Tỉnh 8, Ngọ từ Liễu 3, Tỵ từ Trương 15.** 4 sách.

- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「斗四、牛、女丑宫真。」 Bài 度数所在, đủ mười hai cung.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「氐一過卯尾三寅　斗三度兮丑中陳女至一度方過子　危十二度亥中陳奎一入戌胃三酉」 Bài 約二十八宿過宫度數歌. Bốn mốc lệch đúng một độ so với bài kia (Đẩu 3, Nữ 1, Trương 14, Chẩn 9) vì cách đếm: qua hết độ thứ ba tức là vào độ thứ tư. Sách tự ghi đây là số ước lược.
- Tinh Mệnh Tổng Quát (星命總括), trang `星命總括 (四庫全書本)`: 「軫十度過辰至角初度始為得辰上九度」 Cùng sách: 「尾三度屬卯火為主餘度寅以木為主」.
- Nguyên Sử (Lịch chí, Thụ Thời lịch kinh) (元史), trang `元史/卷054`: 「斗，三度七十六分八十五秒。入星紀之次，辰在丑。」 Bảng 黃道十二次宿度 của Thụ Thời lịch, đủ mười hai ranh tới phần giây; các sách Thất Chính chép tròn lại bảng này.

**Kết luận (thêm mới vào phép tính).** Bốn sách đều gắn ranh cung vào độ của các tú. Số gốc là bảng 黃道十二次宿度 của Thụ Thời lịch trong Nguyên Sử (tới phần giây); ba sách Thất Chính chép tròn lại nên lệch nhau đúng một độ ở vài ranh (Đẩu 3,77 thành Đẩu 3 hoặc Đẩu 4). Đã kiểm với sao thật: lấy vị trí hai mươi tám sao mốc năm 1281, đo theo cách của Thụ Thời lịch thì bề rộng các tú khớp bảng 黃道宿度 của sách trong 0,35 độ, và mười hai ranh cách đều nhau 30° theo xích kinh (lệch dưới 0,25°), đúng như sách chia đều mười hai thứ trên xích đạo. KHK nay in thêm cung_sach cho từng thiên thể theo bảng Nguyên Sử, ranh trôi theo tuế sai vì gắn với sao (nay lệch khoảng 14° so với mười hai thứ chia từ Đông chí, vẫn in song song). Sát ranh dưới 0,8° thì đánh dấu, vì các sách chép tròn có thể xếp sang cung bên.

Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên chưa tính phiếu): 古今律厯考 (四庫全書本)/卷36; 欽定續文獻通考 (四庫全書本)/卷211; 高麗史/卷五十一.

## Hướng nhà

<a id="pt_dai_du_nien"></a>
### Bài Đại Du Niên (大遊年歌)

Câu hỏi: Tám sao du niên xếp vào tám hướng theo bài nào?

Chỗ tính trong KHK: `web/bat_trach.py (YOU_NIAN)`

**Cách A (KHK chọn): Càn lục thiên ngũ họa tuyệt diên sinh; Khảm ngũ thiên sinh diên tuyệt họa lục; sáu câu còn lại xoay theo.** 2 sách.

- Dương Trạch Thập Thư (陽宅十書), trang `Page:Gujin Tushu Jicheng, Volume 476 (1700-1725).djvu/81`: 「乾六天五禍絕延生」 Trang ảnh đã chép chữ của 欽定古今圖書集成 藝術典 第676卷; bảy câu kia ở cùng trang.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「乾六天五禍絕延生，巽天五六禍生絕延，坎五天生延絕禍六，離六五絕延禍生天。艮六絕禍生延天五，坤天延絕生禍五六，震延生禍絕五天六，兌生禍延絕六五天。」

**Kết luận (giữ nguyên).** Hai sách chép tám câu giống nhau từng chữ, trùng bảng KHK đang dùng (test so từng câu). KHK giữ nguyên.

## Sách đã dùng để đối chiếu

- Trích Thiên Tủy (滴天髓): 1 điểm
- Trích Thiên Tủy Xiển Vi (滴天髓闡微): 1 điểm
- Quả Lão Tinh Tông (果老星宗): 5 điểm
- Hoàng Kim Sách (黃金策): 1 điểm
- Hỏa Châu Lâm (火珠林): 2 điểm
- Lý Hư Trung Mệnh Thư (李虛中命書): 1 điểm
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註): 1 điểm
- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗): 1 điểm
- Tam Mệnh Thông Hội (三命通會): 10 điểm
- Tam Mệnh Chỉ Mê Phú (三命指迷賦): 3 điểm
- Thần Phong Thông Khảo (神峰通考): 10 điểm
- Thái Bạch Âm Kinh (太白陰經): 1 điểm
- Thái Ất Kim Kính Thức Kinh (太乙金鏡式經): 1 điểm
- Thái Ất Bí Thư (太乙秘書): 1 điểm
- Ngũ Hành Đại Nghĩa (五行大義): 1 điểm
- Ngũ Hành Tinh Kỷ (五行精紀): 9 điểm
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書): 7 điểm
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原): 8 điểm
- Tinh Mệnh Tổng Quát (星命總括): 1 điểm
- Tinh Học Đại Thành (星學大成): 4 điểm
- Dương Trạch Thập Thư (陽宅十書): 1 điểm
- Dịch Lâm Bổ Di (易林補遺): 3 điểm
- Uyên Hải Tử Bình (淵海子平): 7 điểm
- Nguyên Sử (Lịch chí, Thụ Thời lịch kinh) (元史): 1 điểm
- Ngọc Hạp Ký (玉匣記): 8 điểm
- Ngọc Chiếu Định Chân Kinh (玉照定真經): 1 điểm
- Tăng San Bốc Dịch (增刪卜易): 3 điểm

## Môn chưa đối chiếu chéo được

Các môn dưới đây mới có một sách có bản công khai, nên chưa có gì để so.

- Tử Vi: chỉ có Tử Vi Đẩu Số Toàn Thư (紫微斗數全書). 紫微斗數全集 và 紫微斗數捷覽 chưa có bản công khai.
- Mai Hoa: chỉ có Mai Hoa Dịch Số (梅花易數). Sổ nguồn chỉ có một sách cho môn này.

## Sách có bản công khai nhưng chưa góp được vào phép tính

- Cùng Thông Bảo Giám (窮通寶鑑): Sách luận dụng thần điều hậu cho từng can ngày theo từng tháng. KHK không tự định dụng thần (engine chặn QIONGTONG_CLIMATE_V1), nên sách không có bảng tính nào để bỏ phiếu. Đã trích câu mở đầu của từng can ngày theo từng tháng sinh thành 106 thẻ lời sách (knowledge/cards.yaml, kind dieu_hau), hiện trong Sổ vận mệnh.
- Bốc Phệ Chính Tông (卜筮正宗): Bản công khai mới có bài tựa; mười bốn quyển chưa có chữ, nên chưa đọc được quy tắc nào.
- Địa Lý Biện Chính (地理辨正): Sách thuộc phái Huyền Không. Bản công khai mới chép tới quyển 2 (Thanh Nang Kinh, Thanh Nang Tự); quyển 3 đến 5 chỉ có tên bài. Phần đã chép không có đoạn nào nói về cung mệnh hay tám sao du niên của Bát Trạch, và KHK chưa có môn Huyền Không, nên chưa có điểm chung để đối chiếu.

## Sách nền đã đọc mà chưa có điểm chung với phép tính

- 星命溯源: Sách Thất Chính; chép miếu vượng của sao theo độ tú và các bài phú, không chép bảng ranh mười hai cung.
- 演禽通纂: Môn diễn cầm (xem theo hai mươi tám con vật); KHK không có môn này.
- 卜法詳考: Phép bói mai rùa và cỏ thi; không phải phép nạp giáp của Lục Hào.
- 京氏易傳: Gốc của tám cung và nạp giáp; sách luận từng quẻ, không chép quái thân hay phục thần thành quy tắc để so.
- 黃帝宅經: Chia nhà theo hai mươi bốn lộ âm dương; không có cung mệnh và tám sao du niên của Bát Trạch.
- 紫微斗數: Bản Tục Đạo Tạng là một hệ sao khác hẳn với Tử Vi Đẩu Số Toàn Thư mà KHK theo, không so từng điểm được.
- 天步真原: Trang công khai mới có lời đề yếu, chưa có chính văn.
- 靈臺秘苑: Sách chiêm tinh xem điềm; có độ của các sao nhưng không chia mười hai cung cho lá số.

Các sách còn lại trong thư mục là kinh, sử, sách nền về Dịch và lịch pháp, sách phong thủy hình thế. Chưa đọc từng trang. Với ba điểm (Thiên Ất, số cục Kỳ Môn, ranh mười hai cung) đã tìm câu then chốt trên toàn bộ zh.wikisource và ghi các trang tìm được ngay dưới điểm đó; các điểm khác chưa tìm toàn văn được vì máy tìm của Wikisource giới hạn tần suất.

## Sách chưa có bản công khai

Chưa đọc được nên không tính phiếu, chỉ giữ tên trong sổ nguồn.

- Tử Bình Chân Thuyên (子平真詮)
- Tử Vi Đẩu Số Toàn Tập (紫微斗數全集)
- Tử Vi Đẩu Số Tiệp Lãm (1581) (新刻纂集紫微斗數捷覽)
- Bát Trạch Minh Kính (八宅明鏡)
