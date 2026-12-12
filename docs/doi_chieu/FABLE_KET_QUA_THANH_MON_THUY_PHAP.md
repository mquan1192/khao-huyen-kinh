# Kết quả Fable: thành môn, linh thần (12/12/2026)

Phiếu này trả lời 4 câu trong `FABLE_HOI_THANH_MON_THUY_PHAP.md`. Căn cứ gồm câu trích trong đề, mục 5 của `HUYEN_KHONG_THANH_MON_THUY_PHAP.md`, code KHK tại `origin/main` f7e9bae, và đoạn gốc quanh từng câu trích trong 沈氏玄空學 bản A (卷一, 卷四, 卷五; ở bản B đã kiểm hai dòng bảng 卷四 và câu 甲申甲午 của 卷五). Không dùng trí nhớ về sách. Phần tính toán chạy bằng Python trên code KHK, không sửa file nào trong repo.

Tóm tắt kết quả:

| Câu | Kết luận | KHK sửa gì |
|---|---|---|
| 1 | 卷一 và 卷五 không trái nhau ở phần chung, nhưng 卷五 là một bảng khác, chi tiết hơn; mốc chia mười năm trùng với code | Thêm ghi chú và một quy tắc nguồn trong `huyen_khong.yaml`; không đổi luật |
| 2 | Cách đọc hai tầng đúng, có câu sách đỡ trực tiếp | Không sửa code; thêm một dòng ghi chú về giới hạn |
| 3 | Lập luận về số 5 đúng 48/48 ca; ba chỗ lệch là lỗi của bảng | Giữ code; ghi chú lỗi bảng vào `huyen_khong.yaml` |
| 4 | Xếp định nghĩa đó vào phái song sơn tam hợp là hợp lý | Không sửa code; sửa cách đếm ở mục 2.1 và 2.2 của phiếu đối chiếu |

## Câu 1. Linh thần của vận 5

### (a) Hai đoạn có trái nhau không

**Kết luận:** Không trái nhau ở phần cả hai cùng nói (丑 thuộc Cấn cho mười năm đầu, 未 thuộc Khôn cho mười năm sau, cùng mốc chia mười năm), nhưng 卷五 không chỉ là bản cụ thể hóa của 卷一: nó hẹp hơn ở một chỗ và rộng hơn ở hai chỗ.

**Lý do:**
- Phần khớp: 卷一 nói "前十年寄坤，以八白为零神，后十年寄艮，以二黑为零神". 卷五 nói "上十年以戌丑为正吉零神 … 下十年以辰未为正吉零神". Theo bảng 24 sơn của KHK (`_hk_tables`: Cấn gồm 丑艮寅, Khôn gồm 未坤申), 丑 nằm trong cung Bát Bạch và 未 nằm trong cung Nhị Hắc. Thứ tự trước sau của hai đoạn cũng trùng nhau.
- Chỗ 卷五 hẹp hơn: 卷五 nêu từng sơn (丑, 未), còn 卷一 nêu cả cung. Với tám vận kia, chính 卷五 lại nêu theo cung ("如一白主运，以离宫为正吉零神，乾宫为催吉照神，艮兑两宫为吉照"). Riêng vận 5 sách đổi sang nêu sơn và tự giải thích: "因五黄运八宫寄旺于四维，故取裁不若他运之易".
- Chỗ 卷五 rộng hơn, thứ nhất: thêm 戌 (cung Càn) cho mười năm đầu và 辰 (cung Tốn) cho mười năm sau. 卷一 không nhắc hai cung này. Bốn sơn 戌 丑 辰 未 là bốn sơn địa nguyên của bốn cung góc (theo `_hk_tables`), khớp với chữ "四维" trong câu giải thích. (Suy luận từ bảng 24 sơn; sách không nói thẳng vì sao chọn bốn sơn này.)
- Chỗ 卷五 rộng hơn, thứ hai: thêm thôi cát chiếu thần 午丁 (cung Ly) và 子癸 (cung Khảm). Hai chiếu thần này không suy ra được từ 卷一. Nếu coi mười năm đầu là "vận 2" thì theo quy tắc chung của 卷五 chiếu thần phải ở Đoài ("二黑主运，以艮宫为正吉零神，兑宫为催吉照神"), nhưng sách ghi 午丁. Vì vậy không thể sinh bảng 卷五 bằng cách thay vận 5 bằng vận 2 rồi vận 8.
- Chưa đủ căn cứ: vì sao chiếu thần là 午丁 và 子癸, và 卷一 với 卷五 có cùng một người viết hay không. Muốn rõ cần thêm một sách Huyền Không khác nói về linh thần vận 5 (地理辨正疏, 宅運新案 như `PHONG_THUY_P0.md` đã nêu).

### (b) KHK có nên đổi hay thêm gì không

**Kết luận:** Giữ nguyên luật đang chạy theo 卷一; chỉ thêm ghi chú hai thuyết và câu trích 卷五, chưa đưa 戌, 辰 và chiếu thần vào kết quả tính.

**Lý do:**
- Luật hiện tại không sai so với cả hai đoạn: phương linh thần KHK trả ra (Đông Bắc rồi Tây Nam) chứa sơn 丑 và 未 của 卷五.
- Đưa 戌, 辰 và chiếu thần vào kết quả tính là thêm luật mới chỉ dựa trên một đoạn của một sách, lại chưa giải thích được phần chiếu thần. Ghi thành chú thích thì người đọc vẫn thấy đủ, mà không phải sửa nếu sau này sách thứ hai nói khác.
- Một chi tiết nhỏ khác trong kết quả của `linh_chinh(5, …)`: trường `chinh` ghi sao "Nhị Hắc" (hoặc "Bát Bạch"), trong khi 卷一 nói "惟五运以五黄为正神". Theo sách, chính thần vận 5 là Ngũ Hoàng, gửi ở Khôn rồi Cấn. Câu `giai` nói "phương Tây Nam là phương chính thần" thì đúng; chỉ có tên sao trong trường `chinh.sao` dễ gây hiểu nhầm.

**KHK cần sửa gì:**
- `knowledge/phong_thuy/huyen_khong.yaml`, mục `linh_chinh_5`: thêm vào `dich` một câu ghi chú rằng 卷五 (零神照神) nêu chi tiết hơn: mười năm đầu lấy sơn 戌 丑, chiếu thần 午 丁; mười năm sau lấy sơn 辰 未, chiếu thần 子 癸; KHK chưa tính phần này vì mới có một đoạn của một sách. Hoặc thêm một mục riêng (ví dụ `linh_chinh_5_quyen5`, `quyen: 5`, `muc: 零神照神`, `han` là câu "惟五黄主运，须分甲申甲午二旬。上十年以戌丑为正吉零神，午丁为催吉照神；下十年以辰未为正吉零神，子癸为催吉照神。"). Nếu thêm mục riêng thì phải thêm mã vào danh sách kiểm ở `phong_thuy.py` quanh dòng 937.
- `knowledge/tools/phong_thuy.py`, hàm `linh_chinh`: không đổi cách tính. Đề xuất nhỏ, tùy chủ dự án: với vận 5 thêm vào chuỗi `giai` một câu dẫn 卷五, và cân nhắc ghi rõ chính thần là Ngũ Hoàng gửi cung (hiện chỉ có cờ `gui`).
- `knowledge/tests/test_huyen_khong.py`, `test_linh_chinh_va_luu_nien`: giữ nguyên; nếu thêm mục YAML mới thì thêm một dòng kiểm mục đó có mặt.

### (c) "甲申甲午二旬" ứng với mười năm nào

**Kết luận:** Tuần Giáp Thân là 1944–1953, tuần Giáp Ngọ là 1954–1963; mốc này trùng hoàn toàn với mốc `nam_thu < 10` của KHK.

**Lý do (tính):**
- Trong vận 5 (1944–1963), năm 1944 là Giáp Thân và năm 1954 là Giáp Ngọ (tính can chi theo công thức `(năm − 4) mod 10` và `mod 12`).
- Một tuần là mười năm liền từ một năm Giáp: tuần Giáp Thân từ Giáp Thân 1944 đến Quý Tỵ 1953; tuần Giáp Ngọ từ Giáp Ngọ 1954 đến Quý Mão 1963.
- Code: `van_of(1944)` và `van_of(1953)` cho linh thần số 8; `van_of(1954)` và `van_of(1963)` cho linh thần số 2 (đã chạy). `nam_thu < VAN_YEARS // 2` với `VAN_YEARS = 20` chia đúng tại 1953 / 1954.
- Hệ quả phụ: câu 卷五 cho thấy vận 5 bắt đầu bằng một năm Giáp Thân, khớp với lịch vận của KHK (vận 5 bắt đầu năm 1944). Mỗi nguyên 60 năm bắt đầu từ Giáp Tý nên vận 5 của mọi chu kỳ 180 năm đều bắt đầu ở Giáp Thân.
- Lưu ý: KHK đổi năm ở Lập Xuân (`YEAR_NOTE`), nên mốc 1953 / 1954 cũng tính tại Lập Xuân năm 1954. Câu trích không nói tới chỗ này.

**KHK cần sửa gì:** không.

## Câu 2. Hai câu "sao nào đến thủy khẩu"

**Kết luận:** Cách đọc hai tầng là đúng và có câu sách đỡ trực tiếp; KHK đang tính riêng hai tầng, nhưng chưa xét được tầng phi tinh tại đúng chỗ có nước vì không nhận đầu vào về vị trí nước.

**Lý do:**
- Thứ tự xét trong 论向水 đặt hai việc thành hai bước riêng: "次排山向之令星，求其到山到向否 … 次别盘中零神正神之若何，次飞城门一盘运星若何".
- Câu 卷一 "山上宜上元当令之星到坐山，向上宜衰令之星到水口" đi song song với câu định nghĩa ở 论阴阳零正: "山顺者即正神，水逆者即零神". "衰令之星" ứng với linh thần, tức sao đã ra khỏi vận.
- Đoạn án trong 卷一 (dẫn 溫明遠) nói cả hai tầng trong cùng một đoạn: "正神即当元之旺神，零神即出元之衰神 … 山上排龙，要旺星排到实地高山，即为正神正位装。向上排龙，要旺星排到水里低处，即为拨水入零堂". Như vậy phương nước là phương linh thần (sao suy theo vận), còn sao đến phương ấy trên bàn hướng phải là sao vượng. Câu 卷三 ("水里排龙要当元得令之星，排到三叉水口") là vế sau. Câu 66286 trong phiếu đối chiếu ("零神方位，独取河流低洼，而水里排龙，亦忌旺星挨到高山实地") cũng gộp hai vế như thế.
- Giới hạn: câu 卷一 không tự ghi là nói về tầng nào; cách đọc dựa vào các câu cùng quyển vừa dẫn. Đây là suy luận có căn cứ, chưa phải lời sách nói thẳng.
- Về code: tầng linh chính nằm ở `linh_chinh` (gọi từ `van_of`, theo vận, không theo nhà). Tầng phi tinh nằm ở `_ban` và `phi_tinh` (trường `pham`, bảng `cung` có sao hướng của từng cung). Hai tầng không trộn vào nhau. Tuy vậy `pham` chỉ xét sao vượng tại cung tọa và cung hướng, mặc định sau lưng là núi và trước mặt là nước. `phi_tinh` chỉ nhận `huong`, `nam`, `van`, `the`, `nam_xem`, nên chưa xét được trường hợp nước ở cung khác như câu 卷三 ("若排山而偏值水，排水而却遇山 … 虽系旺山旺向，仍犯上山下水").

**KHK cần sửa gì:** Không sửa luật. Đề xuất thêm một dòng vào `ghi_chu` của `phi_tinh` (`knowledge/tools/phong_thuy.py`): đáo sơn đáo hướng chỉ đúng khi sau lưng thật có chỗ cao và trước mặt thật có nước hoặc chỗ trống; người xem tự đối chiếu bằng số sao hướng của cung có nước trong bảng `cung`. Nhận đầu vào về phương có nước là việc của bước sau, do chủ dự án quyết định.

## Câu 3. Số 5 ở cung thành môn, và các lỗi trong bảng 卷四

### (a) Lập luận "hai cách luôn cùng kết quả"

**Kết luận:** Đúng; kiểm trên 24 hướng × 9 vận, cả 48 ca có số 5 ở cung thành môn đều cho cùng kết quả âm dương, không có ca lệch.

**Lý do (tính, chạy `_ban` và `_thanh_mon` của f7e9bae):**
- 216 bàn (24 hướng × 9 vận), 432 ô thành môn. Trong đó 48 ô có số 5 của vận bàn (8 vận × 6 hướng; vận 5 không có ca nào vì số 5 ở giữa).
- Cả 48 ô: cung có số 5 là cung đối với cung của sao vận (cung số 10 − vận).
- Cả 48 ô: sơn của chính cung thành môn (cách KHK) và sơn cùng nguyên của sao vận (cách 沈氏) có cùng âm dương. Lệch: 0. Dùng được 24 ô, không dùng được 24 ô.
- Nguyên do: bốn cặp cung đối nhau có cùng kiểu âm dương theo thứ tự địa, thiên, nhân. Khảm và Ly, Chấn và Đoài: dương, âm, âm. Khôn và Cấn, Tốn và Càn: âm, dương, dương. Đã in từ `nguyen_long` trong `huyen_khong.yaml`.
- Ví dụ của chính sách cho ra đúng: vận 1, số 5 tới Ly. Hướng 辰 thì KHK xét 丙 (dương), không dùng; sách nói "若立辰向 … 应配同元之壬，壬属阳，顺行则旺气不能挨到城门". Hướng 巽 và 巳 thì KHK xét 午 và 丁 (âm), dùng được; sách nói "立巽向巳向，亦天人也，自可作城门论".
- Cùng lý do đó áp dụng cho chỗ `_ban` lấy sơn của chính nhà khi số 5 tới cung tọa hoặc cung hướng.

**KHK cần sửa gì:** không. Có thể thêm một câu vào docstring của `_thanh_mon` nói rằng cách lấy sơn của chính cung tương đương với cách "变相" của sách (48/48 ca).

### (b) Ba chỗ lệch với bảng 卷四

**Kết luận:** Cả ba chỗ là lỗi của bảng (một chỗ là dấu vết bản họ Giang chưa sửa hết, hai chỗ là lỗi chép); KHK giữ nguyên code và nên ghi chú vào `huyen_khong.yaml`.

**Lý do:**
- 壬山丙向 vận 6 (số 5 ở 辰). Đoạn gốc trước lời phê chép danh sách của họ Giang: "丙向二运未、三运辰、五七运未辰均吉". Lời phê 申笙 thêm ba chỗ: "丙向八运亦在未，六运亦在辰，九运亦在未辰", và nói "江氏于城门诀，逢五不用，实误". Dòng bảng "城门一、四、六运不用。五、七、九运未辰吉。二、八运未，三运辰吉" đã nhận hai chỗ thêm (vận 8 未, vận 9 未辰) nhưng sót vận 6 辰. Dòng này tự mâu thuẫn: vận 8 ở 未 cũng là số 5 mà bảng cho dùng, vận 6 ở 辰 cũng là số 5 mà bảng không cho. Dòng 丙山壬向 thì nhận đủ cả ba chỗ thêm của lời phê ("一、三、五运丑戌吉。四、七运戌，二、八运丑吉"). KHK cho vận 6 dùng 辰, khớp lời phê và khớp lời án "盖城门以用阴逆飞取旺为不易之定理，非特五黄为然".
- 午山子向 vận 6 và 9. Dòng bảng: "六、九运艮吉。四、七运艮，二、八运乾吉". Ở các dòng khác đã xem (8 dòng), vế đầu của bảng kể các vận dùng được cả hai cung, ví dụ dòng song song 丁山癸向: "六、九运寅亥吉。四、七运寅，二、八运亥吉". Nếu vận 6 và 9 chỉ có 艮 thì bảng đã gộp chung với "四、七运艮". Vậy vế đầu rơi mất chữ 乾. KHK cho cả 乾 và 艮 ở vận 6 và 9 (đã chạy), khớp dòng 丁山癸向 cùng cung.
- 甲山庚向 vận 7 và 9. Dòng bảng: "城门六运不用。五、九运未戌吉。一、三、四运戌，二、八、九运未吉". Vận 9 xuất hiện hai lần với hai kết quả khác nhau, vận 7 không xuất hiện. KHK: vận 7 dùng được cả 未 và 戌, vận 9 chỉ 未 (đã chạy). Đọc "五、九" thành "五、七" thì cả dòng khớp KHK và hết mâu thuẫn.
- Bản A và bản B có cùng hai dòng 壬山丙向 và 甲山庚向 (đã kiểm), nên lỗi có từ bản chung. Chưa đủ căn cứ để nói lỗi có từ bản in gốc hay từ bản số hóa đầu tiên; cần một bản in hoặc bản ảnh để chốt.

**KHK cần sửa gì:**
- `knowledge/tools/phong_thuy.py`: không.
- `knowledge/phong_thuy/huyen_khong.yaml`, mục `thanh_mon_quyet`: thêm ghi chú (trong `dich` hoặc một khóa ghi chú riêng nếu lược đồ cho phép) rằng bảng 卷四 lệch phép tính ở 4 ô, nêu rõ từng ô và căn cứ như trên; KHK theo phép tính của 卷一 và lời án, lời phê trong 卷四.
- Test: nên thêm một test ghi lại 4 ô này (壬山丙向 vận 6 dùng 辰; 午山子向 vận 6 và 9 dùng cả 乾 và 艮; 甲山庚向 vận 7 dùng cả hai, vận 9 chỉ 未) để sau này không ai "sửa" code theo bảng.

## Câu 4. 天玉經內傳 thuộc phái nào

**Kết luận:** Xếp định nghĩa linh chính của 天玉經內傳 vào phái song sơn tam hợp là hợp lý, vì chính lời chú tự ghi như vậy; nên xếp theo từng định nghĩa, không xếp cả cuốn.

**Lý do:**
- Câu trích mở bằng "此又以雙山三合言", rồi mới định nghĩa "陰陽十二支正神屬陽，八幹四維零神屬陰". Người chú tự nói đoạn này giải theo song sơn tam hợp.
- Định nghĩa này cố định theo 24 sơn và không đổi theo vận. Định nghĩa của 沈氏 ("当元之令神为正神，与正神对待者为零神") và 心眼指要 ("与时合者为顺，又名正神") thì đổi theo vận. Hai bên dùng cùng tên gọi cho hai khái niệm khác nhau, nên không thể tính là phiếu thuận hay phiếu nghịch cho nhau.
- Giới hạn: chữ "又" cho thấy sách đổi khung giải giữa các đoạn, nên chưa đủ căn cứ để xếp cả cuốn vào phái tam hợp. Câu 21742 ("支為正，幹為零") nằm ở phần 下 và không có lời tự ghi ngay trong câu; nó cùng định nghĩa nên xếp theo, nhưng đây là suy luận.

**KHK cần sửa gì:** Code và YAML: không. Phiếu đối chiếu `docs/doi_chieu/HUYEN_KHONG_THANH_MON_THUY_PHAP.md`:
- Mục 2.1 đang ghi "Nói khác: 1 sách (天玉經內傳)". Nên đổi thành "khác phái (song sơn tam hợp), không tính phiếu" cho khớp với kết luận L1 ở mục 5.
- Mục 2.2 đang tính 天玉經內傳 là một trong 3 sách đồng ý. Sách này dùng "chính thần, linh thần" theo nghĩa can chi, nên phiếu đồng ý của nó chỉ có giá trị ở phần nhắc lại câu kinh "山上龍神不下水，水裏龍神不上山". Nên ghi rõ giới hạn này, hoặc tính mục 2.2 là 2 sách cùng phái và 1 sách khác phái.

## Điều kiện và giới hạn

- Câu 1, câu 2 và câu 3 chỉ có một nguồn là 沈氏玄空學, bản số hóa giản thể. Các kết luận là "nhất quán trong một sách", chưa phải đa số sách.
- Các điểm ghi "chưa đủ căn cứ": lý do chọn chiếu thần 午丁 / 子癸 ở vận 5; tác giả của hai đoạn 卷一 và 卷五; lỗi bảng 卷四 có từ bản in hay bản số hóa; 天玉經內傳 cả cuốn thuộc phái nào.

## Kết luận

Không có điểm nào buộc đổi luật đang chạy. Các việc đề xuất đều là ghi chú và test:

1. `huyen_khong.yaml`: ghi chú thuyết 卷五 cho linh thần vận 5 (mục `linh_chinh_5` hoặc mục mới); ghi chú 4 ô lỗi của bảng 卷四 (mục `thanh_mon_quyet`).
2. `test_huyen_khong.py`: thêm test giữ 4 ô thành môn theo phép tính; giữ nguyên test linh thần vận 5.
3. `phong_thuy.py`: tùy chọn, chỉ thêm lời ghi chú (docstring `_thanh_mon`, `ghi_chu` của `phi_tinh`, chuỗi `giai` của vận 5).
4. Phiếu đối chiếu: sửa cách đếm 天玉經內傳 ở mục 2.1 và 2.2.

Định hướng: đọc thêm một sách Huyền Không thứ hai (地理辨正疏 hoặc 宅運新案) để có phiếu thứ hai cho linh thần vận 5 và phép thành môn.
