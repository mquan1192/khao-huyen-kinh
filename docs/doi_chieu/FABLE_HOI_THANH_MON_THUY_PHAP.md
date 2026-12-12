# Gói hỏi Fable: thành môn, linh thần (Huyền Không)

Lập ngày 11/12/2026, chạy trong hạn mức gói Max (không gọi API). Nguồn chi tiết: `doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md`, mục 5.
Câu trích là nguyên văn từ `corpus/`, đã bỏ khoảng trắng. 沈氏玄空學 là bản giản thể trên mạng (diancangwang), đã so khớp với bản thứ hai (shicihui).
Code KHK nói tới ở đây: `knowledge/tools/phong_thuy.py` (`_thanh_mon`, `linh_chinh`) và `knowledge/phong_thuy/huyen_khong.yaml`, tại `origin/main` f7e9bae.

**Yêu cầu chung**
- Chỉ dựa vào câu trích ở đây và các file vừa nêu, không dùng trí nhớ về sách.
- Mỗi câu hỏi trả lời theo khung: **Kết luận** (một câu) · **Lý do** (dẫn câu trích) · **KHK cần sửa gì** (tên file, mục; hoặc "không").
- Chỗ nào không đủ căn cứ thì ghi "chưa đủ căn cứ" và nói cần thêm gì.

## Câu 1 (chính). Linh thần của vận 5: 卷一 và 卷五 nói khác nhau

沈氏 卷一, 论阴阳零正:
> 惟五运以五黄为正神，零神之辨最难，因戊己无定位，五黄中前十年寄坤，以八白为零神，后十年寄艮，以二黑为零神也。或问：山顺水逆，是排山当用顺，

沈氏 卷五, 零神照神:
> 凡水之宫位与运合十者为正吉零神，合生成者为催吉照神，故一二三四之运须收九八七六之水为正吉零神，六七八九之水为催吉照神。反之，六七八九之运以四三二一之水
> 惟五黄主运，须分甲申甲午二旬。上十年以戌丑为正吉零神，午丁为催吉照神；下十年以辰未为正吉零神，子癸为催吉照神。因五黄运八宫寄旺于四维，故取裁不若他运之易。凡配水与零神相合，其效益神，城门亦如之。##零神方位源出先天卦序山用顺，水用

KHK hiện theo 卷一: mười năm đầu linh thần là Bát Bạch (Cấn), mười năm sau là Nhị Hắc (Khôn). Có test `test_linh_chinh_va_luu_nien` cho chỗ này.
Hỏi:
- (a) Hai đoạn có thật trái nhau không? Hay 卷五 chỉ cụ thể hóa thành sơn: 丑 thuộc Cấn, 未 thuộc Khôn; còn 戌 và 辰 là phần thêm?
- (b) KHK có nên đổi hay thêm gì không? Ví dụ thêm 戌 và 辰, thêm "thôi cát chiếu thần", hoặc ghi chú hai thuyết.
- (c) "甲申甲午二旬" ứng với mười năm nào của vận 5 (1944–1963)?

## Câu 2 (xác nhận). Hai câu "sao nào đến thủy khẩu" trong 沈氏

卷一, 论向水, thứ tự xét:
> 先观山洋堂局完美，次将令星与蒋氏元旦盘即五运五黄入中之盘。互相对照，求其生克若何，俗所谓小玄空者即指此。次排山向之令星，求其到山到向否。华氏天心正运各图即如此。次别盘中零神正神之若何，次飞城门一盘运星若何，因城门亦随运变迁者也。次以立向消水之用，辨正其可兼不可兼之故，然后用分金定其收山出煞，则大致不差

Cũng trong 论向水:
> 地人三元之局，次则排定上中下三元之运，然后宜兼贪或兼辅。但贪辅者，向上来去之水，非向上之字也。且向上之星与山上之星不同。如一白运，山上宜上元当令之星到坐山，向上宜衰令之星到水口为吉。每运皆然也。凡一九两运，立向最难

卷三, án 徐姓祖墓:
> 有之曰：阴阳相见两为难，一山一水何足言。玄空大卦山上排龙要当元得令之星，排到实地高山，水里排龙要当元得令之星，排到三叉水口。形气两合，方为阴阳相见。若排山而偏值水，排水而却遇山，形气两背，是为阴阳相乘，虽系旺山旺向，仍犯上山下水，其颠倒错乱不问可知矣。##伊姓祖墓##癸山丁向五运扦此地巽方

Em đọc là hai tầng, không trái nhau. Câu 卷一 thuộc tầng linh chính / nguyên đán bàn: phương nước nhận sao suy, tức linh thần. Câu 卷三 thuộc tầng phi tinh: sao hướng đương vận phải tới chỗ ngã ba nước.
Hỏi: cách đọc này có đúng không? Phần đánh giá nước của KHK có đang tách được hai tầng này không?

## Câu 3 (xác nhận). Số 5 ở cung thành môn, và các lỗi trong bảng 卷四

卷四, lời án:
> 向旁天盘遇五黄，江氏原版不分阴阳，概作城门。盖其意以为与本元之气已通，可弗复论阳顺阴逆。而瓞民先生则以不分阴阳为非，一一为之改正，间尝推原其故，而深信阴阳之不容或混。何也？试举一运之辰巽巳三向以例其余。天盘一白入中，五黄到离，此五黄即变相之坎一，亦即流行之壬子癸，子为天元，癸为人元，均属阴逆行，立巽向巳向，亦天人也，自可作城门论。若立辰向，辰乃地元，应配同元之壬，壬属阳，顺行则旺气不能挨到城门矣。味乎此则阴阳之当分也明甚。蒋杜陵谓此气无异中宫之气，以同元可用，其意亦不外辨山向与中宫同元之阴阳以定取舍耳。盖城门以用阴逆飞取旺为不易之定理，非特五黄为然，余字亦莫不然也。恐初学不明其所以然，特为剖晰言之，俾举一反三，并以知先生改正

卷四, lời phê:
> 申笙诗批曰：丙向八运亦在未，六运亦在辰，九运亦在未辰。壬向一运亦在丑戌，四运亦在戌，二运亦在丑。江氏于城门诀，逢五不用，实误。山向有犯反伏吟者，一

Bảng 卷四, 壬山丙向:
> 城门一、四、六运不用。五、七、九运未辰吉。二、八运未，三运辰吉。一、九运犯反伏吟

Em đã chạy `_thanh_mon` của KHK cho 24 hướng × 9 vận và so với bảng 卷四: 211 ô, lệch 4 ô.
- 壬山丙向 vận 6, số 5 ở 辰: bảng ghi không dùng; KHK và lời phê 申笙 ("六运亦在辰") cho là dùng được.
- 午山子向 vận 6 và 9: bảng chỉ ghi 艮. Dòng song song 丁山癸向 ghi "六、九运寅亥吉"; KHK cho cả 乾 và 艮.
- 甲山庚向: bảng ghi "五、九运未戌吉。一、三、四运戌，二、八、九运未吉". Bảng thiếu vận 7 và có vận 9 hai lần; KHK cho vận 9 chỉ có 未.

Cách lấy sơn khi số 5 ở thành môn: 沈氏 nói số 5 là "变相" của sao vận; KHK lấy sơn của chính cung thành môn. Em cho rằng hai cách luôn cùng kết quả: số 5 luôn rơi vào cung đối với cung của sao vận, và hai cung đối nhau có cùng kiểu âm dương (cung chính: 地+ 天− 人−; cung góc: 地− 天+ 人+).
Hỏi:
- (a) Lập luận này có đúng không?
- (b) Ba chỗ trên có nên coi là lỗi chép hoặc dấu vết của bản họ Giang (KHK giữ nguyên code) không? Có nên ghi chú vào `huyen_khong.yaml` không?

## Câu 4 (xác nhận). 天玉經內傳 thuộc phái nào

> 此又以雙山三合言，陰陽十二支正神屬陽，八幹四維零神屬陰，立向不可不知。支神不可作正向，必發水入於

Em xếp định nghĩa linh chính của 天玉經內傳 (can là linh, chi là chính, cố định theo 24 sơn) vào phái song sơn tam hợp. Vì vậy em không tính sách này là "nói khác" khi bỏ phiếu trong phái Huyền Không.
Hỏi: cách xếp này có hợp lý không?
