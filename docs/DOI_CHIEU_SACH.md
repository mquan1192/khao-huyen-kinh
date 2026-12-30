# Đối chiếu chéo giữa các sách

File này sinh tự động từ `du-lieu/so-nguon/doi_chieu.yaml` bằng `cargo run -q -p khk-cong-cu -- sinh` (trong `rust/`). Đừng sửa tay.

Ngày đọc các bản chép: 2026-12-30. Mọi câu trích chép đúng từng chữ từ bản chép trên zh.wikisource, kể cả chữ giản thể và chữ bản chép viết nhầm; kiểm lại bằng `--online`. Câu trích từ một hàng bảng của Wikisource bỏ ký hiệu bảng `|`. Phiếu có trang bắt đầu bằng `archive.org/` là chép tay từ ảnh bản khắc (không có bản chữ để máy kiểm); ghi chú của phiếu nói tờ nào.

**Cách chọn.** Chủ nhà dặn ngày 2026-11-26: lấy kết quả trùng nhiều nhất giữa các sách; khi các sách lệch nhau nhiều thì suy luận kỹ nên dùng bản nào và ghi lý do. Mỗi sách chỉ tính một phiếu cho một cách, dù nhắc nhiều lần. Sách chép lại cả hai cách thì được ghi ở cả hai bên.

Đã đối chiếu 62 điểm trên 58 bộ sách. 21 điểm có sách chép khác nhau; 9 điểm số sách không phân định được, phải quyết bằng suy luận; 18 điểm làm thay đổi phép tính của KHK.

## Tóm tắt

| Môn | Điểm đối chiếu | Số sách theo từng cách | KHK dùng | Kết quả |
|---|---|---|---|---|
| Bát Tự | [Thiên Ất Quý Nhân (天乙貴人)](#bt_thien_at) | A: 17, B: 7 | A | Giữ nguyên |
| Bát Tự | [Can tàng trong chi (地支藏干)](#bt_tang_can) | A: 2, B: 1 | A | Giữ nguyên |
| Bát Tự | [Lộc của mười can (十干祿)](#bt_loc) | A: 15 | A | Giữ nguyên |
| Bát Tự | [Dương Nhận (羊刃, 陽刃)](#bt_duong_nhan) | A: 3, B: 13, C: 2, D: 1 | A | Giữ nguyên |
| Bát Tự | [Trường sinh của Thổ (戊己長生)](#bt_truong_sinh_tho) | A: 3, B: 10, C: 2 | A | Giữ nguyên |
| Bát Tự | [Vòng trường sinh của can âm (陽生陰死)](#bt_am_can_nghich) | A: 4, B: 2 | A | Giữ phép tính, thêm ghi chú trong kết quả |
| Bát Tự | [Thiên Đức (天德)](#bt_thien_duc) | A: 15, B: 1 | A | Thêm mới vào phép tính |
| Bát Tự | [Nguyệt Đức (月德)](#bt_nguyet_duc) | A: 12 | A | Giữ nguyên |
| Bát Tự | [Nguyệt Đức Hợp (月德合)](#bt_nguyet_duc_hop) | A: 9 | A | Thêm mới vào phép tính |
| Bát Tự | [Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp)](#bt_sao_tam_hop) | A: 10 | A | Giữ nguyên |
| Bát Tự | [Tuổi vào đại vận (起運)](#bt_khoi_van) | A: 7 | A | Giữ nguyên |
| Bát Tự | [Nạp âm sáu mươi Giáp Tý (納音)](#bt_nap_am) | A: 11 | A | Giữ nguyên |
| Bát Tự | [Cô Thần, Quả Tú (孤辰, 寡宿)](#bt_co_than_qua_tu) | A: 10 | A | Giữ nguyên |
| Bát Tự | [Tiểu vận (小運)](#bt_tieu_van) | A: 8, B: 1 | chưa có | Chưa làm, chờ thêm nguồn |
| Bát Tự | [Ranh năm và ranh tháng (立春, 節)](#bt_ranh_nam) | A: 11 | A | Giữ nguyên |
| Tử Vi | [Thiên Khôi, Thiên Việt (天魁, 天鉞)](#tv_khoi_viet) | T: 1, K: 1 | K | Đổi phép tính |
| Tử Vi | [Tứ hóa của can Canh (庚年四化)](#tv_tu_hoa) | T: 1, K: 1 | T | Giữ nguyên |
| Tử Vi | [Mệnh chủ, Thân chủ (命主, 身主)](#tv_menh_chu) | A: 1 | A | Giữ nguyên |
| Lục Hào | [Quái thân (卦身)](#lh_quai_than) | A: 4, B: 1 | A | Thêm mới vào phép tính |
| Lục Hào | [Phục thần (伏神)](#lh_phuc_than) | A: 4 | A | Giữ nguyên |
| Lục Hào | [Tiến thần, thoái thần (進神, 退神)](#lh_tien_thoai) | A: 1, B: 1 | A | Giữ nguyên |
| Lục Hào | [Phản ngâm (反吟)](#lh_phan_ngam) | A: 2 | A | Giữ nguyên |
| Lục Hào | [Phục ngâm (伏吟)](#lh_phuc_ngam) | A: 1 | A | Giữ nguyên |
| Lục Hào | [Nạp giáp (納甲)](#lh_nap_giap) | A: 8 | A | Giữ nguyên |
| Lục Hào | [Lục thú (六獸)](#lh_luc_thu) | A: 3 | A | Giữ nguyên |
| Chọn ngày | [Thiên Xá (天赦)](#tn_thien_xa) | A: 8 | A | Giữ nguyên |
| Chọn ngày | [Thiên Ân (天恩)](#tn_thien_an) | A: 4 | A | Giữ nguyên |
| Chọn ngày | [Mẫu Thương (母倉)](#tn_mau_thuong) | A: 4 | A | Giữ nguyên |
| Chọn ngày | [Cửu Khảm, Cửu Tiêu (九坎, 九焦)](#tn_cuu_kham) | A: 5 | A | Đổi phép tính |
| Chọn ngày | [Thiên Hỏa (天火)](#tn_thien_hoa) | A: 3, B: 2, C: 1 | A | Đổi phép tính |
| Chọn ngày | [Trùng nhật (重日)](#tn_trung_nhat) | A: 3 | A | Đổi phép tính |
| Chọn ngày | [Phục nhật (復日)](#tn_phuc_nhat) | A: 1, B: 2 | A | Giữ nguyên |
| Chọn ngày | [Tam Sát (三煞)](#tn_tam_sat) | A: 5 | A | Giữ nguyên |
| Chọn ngày | [Hoàng đạo, hắc đạo (黃道黑道)](#tn_hoang_dao) | A: 5 | A | Giữ nguyên |
| Chọn ngày | [Nguyệt Yếm (月厭)](#tn_nguyet_yem) | A: 5 | A | Giữ nguyên |
| Chọn ngày | [Nguyệt Ân, Tứ Tướng, Thời Đức (月恩, 四相, 時德)](#tn_nguyet_an) | A: 4 | A | Giữ nguyên |
| Kỳ Môn | [Số cục theo tiết khí (陰陽遁局)](#km_cuc_tiet_khi) | A: 4 | A | Giữ nguyên |
| Kỳ Môn | [Lục nghi kích hình (六儀擊刑)](#km_luc_nghi_kich_hinh) | A: 5 | A | Thêm mới vào phép tính |
| Kỳ Môn | [Tên tám thần (八神)](#km_bat_than) | A: 3, B: 2 | A | Giữ phép tính, thêm ghi chú trong kết quả |
| Kỳ Môn | [Cung giữa gửi ở đâu (中五寄宮)](#km_trung_ngu) | A: 4 | A | Giữ nguyên |
| Kỳ Môn | [Cung gốc của chín sao, tám cửa (九星, 八門)](#km_cuu_tinh_bat_mon) | A: 7 | A | Giữ nguyên |
| Kỳ Môn | [Siêu thần, tiếp khí, đặt nhuận (超神接氣置閏)](#km_sieu_than) | A: 5 | A | Đổi phép tính |
| Kỳ Môn | [Thứ tự đọc một bàn Kỳ Môn](#km_thu_tu_doc) | A: 2 | A | Thêm mới vào phép tính |
| Kỳ Môn | [Người hỏi ứng với can nào](#km_minh_la_can_nao) | A: 2, B: 1 | A | Thêm mới vào phép tính |
| Kỳ Môn | [Cửa và ba kỳ cùng ô](#km_ky_mon_hoi_hop) | A: 2 | A | Thêm mới vào phép tính |
| Lục Nhâm | [Phép thiệp hại (涉害)](#ln_thiep_hai) | A: 5, B: 3 | A | Thêm mới vào phép tính |
| Lục Nhâm | [Quý nhân ngày và đêm trong Lục Nhâm](#ln_quy_nhan) | A: 4, B: 1, C: 3 | A | Thêm mới vào phép tính |
| Lục Nhâm | [Chiều xếp mười hai thiên tướng](#ln_thuan_nghich) | A: 4 | A | Thêm mới vào phép tính |
| Lục Nhâm | [Ngày đổi nguyệt tướng](#ln_nguyet_tuong) | A: 5, B: 2, C: 2 | A | Thêm mới vào phép tính |
| Lục Nhâm | [Ranh ngày và đêm khi chọn quý nhân](#ln_ngay_dem) | A: 3, B: 1, C: 1 | A | Thêm mới vào phép tính |
| Thái Ất | [Thái Ất đi cung (太乙行宮)](#ta_hanh_cung) | A: 2 | A | Giữ nguyên |
| Thái Ất | [Tích niên Thái Ất (太乙積年)](#ta_tich_nien) | A: 2 | A | Giữ nguyên |
| Thái Ất | [Thiên Mục, chủ toán, khách toán (天目, 主算, 客算)](#ta_thien_muc) | A: 2 | A | Giữ nguyên |
| Thất Chính Tứ Dư | [Ranh mười hai cung (過宮度數)](#tc_cung_do) | A: 4 | A | Thêm mới vào phép tính |
| Thất Chính Tứ Dư | [Phân dã (分野)](#tc_phan_da) | A: 4 | chưa có | Chưa làm, chờ thêm nguồn |
| Hướng nhà | [Bài Đại Du Niên (大遊年歌)](#pt_dai_du_nien) | A: 8 | A | Giữ nguyên |
| Hướng nhà | [Mệnh quái Bát Trạch (命卦)](#pt_menh_quai) | A: 8, B: 5 | A | Giữ nguyên |
| Hướng nhà | [Hai mươi bốn sơn (二十四山)](#pt_24_son) | A: 9 | A | Giữ nguyên |
| Hướng nhà | [Chỗ đặt bếp (竈座, 火門)](#pt_bep) | A: 3, B: 1 | A | Giữ nguyên |
| Hướng nhà | [Tam nguyên và năm mốc (三元)](#pt_tam_nguyen) | A: 6 | A | Giữ nguyên |
| Hướng nhà | [Sao năm và đường bay (年家九星)](#pt_sao_nam) | A: 4 | A | Giữ nguyên |
| Hướng nhà | [Vòng 24 sơn dùng để định hướng (正針, 縫針, 中針)](#pt_kim) | A: 2 | A | Giữ nguyên |

## Bát Tự

<a id="bt_thien_at"></a>
### Thiên Ất Quý Nhân (天乙貴人)

Câu hỏi: Can Canh và can Tân có quý nhân ở đâu?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (THIEN_AT)`

**Cách A (KHK chọn): Giáp Mậu Canh ở Sửu Mùi; Tân ở Dần Ngọ.** 17 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「甲阳木、戊阳土、庚阳金，皆喜土位。」 Cùng mục chép 「六幸阴金，喜阳火生旺之地，故以马虎为贵」; chữ 幸 là bản chép nhầm chữ 辛.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷07`: 「乙與庚合所以庚用丑為貴人以丙加寅丙與辛合所以辛用寅為貴人」 Dẫn 蠡海集; sách còn giải bằng phép can đức hợp, ra cùng bảng.
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「天乙：昼贵人，未申酉亥丑子丑寅卯巳」 Mười chữ xếp theo mười can Giáp đến Quý; dòng kế là quý nhân đêm 丑子亥酉未申未午巳卯.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「甲戊庚兮是牛鄉」 Bài 晝貴人詩; câu cuối bản chép ghi 穴辛逢馬, chữ 穴 có lẽ là 六.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「甲戊庚牛羊，乙庚鼠猴鄉，丙丁豬雞位，壬癸兔蛇藏，六辛逢馬虎，此是貴人強。」 Mục 天乙貴神. Bản chép ghi 乙庚, có lẽ là 乙己.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷5`: 「天乙貴人歌曰甲戊庚牛羊乙巳鼠猴鄉丙丁豬鷄位」 Bản chép ghi 乙巳, tức 乙己; câu cuối 六辛逢馬虎.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「用甲戊庚者，取三奇之意也。占六壬課用此。」 Sách này chép cả hai bài và chia việc: bài này dùng cho Lục Nhâm.
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/74`: 「六辛逢马虎」
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「甲戊庚牛羊，乙己鼠猴鄕。丙丁猪鷄位，壬癸蛇兎藏。六辛逢馬虎，盡是貴人方。」 Cùng mục chép bài cũ 「甲戊兼牛羊，庚辛逢馬虎」 rồi nói 「訛錯已久」 (sai đã lâu), đời Thuận Trị khảo lại thì lấy bài này.
- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全 (四庫全書本)/卷06`: 「甲戊庚日干上丑例為貴人臨身」 Gián tiếp: ba ngày Giáp, Mậu, Canh cùng lấy Sửu làm quý nhân, tức Canh đi với Giáp Mậu.
- Tưu Cát Bảo Kính Đồ (諏吉寶鏡圖), trang `archive.org/20260504_20260504_0354, tờ 178`: 「甲戊庚牛羊 乙己鼠猴鄉 丙丁猪鷄位 壬癸蛇兔藏 六辛逢馬虎 此是貴人方」 Chép tay từ ảnh. Chữ nhỏ đầu bài ghi 甲戊庚取三奇也. Cùng sách ở tờ 158 chép cách B.
- Ngự Định Lục Nhâm Trực Chỉ (御定六壬直指), trang `archive.org/20260504_20260504_1528, tờ 17`: 「甲戊庚牛羊。乙己鼠猴鄉。丙丁猪鷄位。壬癸蛇兎藏。六辛逢馬虎。天乙貴人方」 Chép tay từ ảnh. Sách Lục Nhâm.
- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `archive.org/20260506_20260506_1217, tờ 74`: 「甲戊庚牛羊 乙己鼠猴鄉 六辛逢馬虎 壬癸兔蛇藏 丙丁猪鷄位 此是貴人方」 Chép tay từ ảnh. Bài an Thiên Khôi, Thiên Việt trong bản khắc Tử Vi Toàn Thư, quyển 3.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 124, 125`: 「甲戊庚牛羊 乙己鼠候鄉 丙丁猪鷄位 壬癸兔蛇藏 六辛見虎馬」 Chép tay từ ảnh. Tờ 127, 128 bác cách B: 「近輩以庚辛見寅午為貴人大謬也」.
- Tam Thế Tướng (三世相), trang `archive.org/20260506_20260506_1143, tờ 27`: 「庚丑未 辛午寅」 Chép tay từ ảnh. Bảng 玉堂, mỗi can hai chi.
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 69, 70`: 「甲戊庚牛羊 乙己鼠猴鄉 丙丁猪雞位 壬癸兔蛇藏 六辛逢馬虎」 Chép tay từ ảnh. Chú ở lề trên, bài vắt sang tờ sau.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 269`: 「甲牛戊庚是羊林」 Chép tay từ ảnh. Mục 補起陰陽貴人訣, nửa bài quý nhân đêm; nửa bài ngày là 「甲羊戊庚是牛塲」. Tân ở Dần và Ngọ.

**Cách B: Giáp Mậu ở Sửu Mùi; Canh Tân ở Dần Ngọ.** 7 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲戊兼牛羊，乙己鼠猴乡，丙丁猪鸡位，壬癸兔蛇藏，庚辛逢马虎，此是贵人方。」 Phần đầu của chính sách này lại chép 「如甲戊庚牛羊」, tức hai chỗ không khớp nhau.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「甲戊兼牛羊，乙巳鼠猴鄉，丙丁豬雞位，壬癸蛇免藏，庚辛逢馬虎，此是貴人方。凡占周易卦，用此貴人。」 Bài thứ hai, sách dặn dùng khi bói quẻ Dịch.
- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「壬癸兔蛇藏﹐庚辛逢馬虎﹐此是貴人方。」 星煞章 第三十三, sách bói quẻ Dịch.
- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/20260507_20260507_0428, tờ 22`: 「甲戊兼牛羊，乙己鼠猴鄉，丙丁猪雞位，壬癸兔蛇藏，庚辛逢馬虎，此是貴人方」 Chép tay từ ảnh bản khắc 1787. Sách bói quẻ Dịch.
- Tưu Cát Bảo Kính Đồ (諏吉寶鏡圖), trang `archive.org/20260504_20260504_0354, tờ 158`: 「甲戊兼牛羊 乙己鼠猴鄉 丙丁猪鷄位 壬癸蛇兔藏 庚辛逢馬虎 此是貴人方」 Chép tay từ ảnh. Cùng sách ở tờ 178 chép cách A.
- Dương Trạch Đại Thành (陽宅大成), trang `archive.org/20260507_20260507_2304, tờ 1053`: 「惟甲戊兼牛羊庚辛逢虎馬爲准」 Chép tay từ ảnh. Tác giả nói đã thử nhiều lần và bác câu 甲戊庚牛羊.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 8`: 「甲戊兼牛羊 乙己鼠猴鄉 丙丁猪鷄位 壬癸兔蛇藏 庚辛逢馬虎」 Chép tay từ ảnh. Bản khắc 1600 chép đủ bài; bản chép Wikisource chỉ có câu đầu.

**Kết luận (giữ nguyên).** Mười sách theo cách A, bốn sách có chép cách B (Ngọc Hạp Ký chép cả hai). Tam Mệnh Thông Hội và Hiệp Kỷ Biện Phương Thư giải thích từng can vì sao (can đức hợp, dương quý đi thuận, âm quý đi nghịch), ra đúng Canh ở Sửu Mùi. Ngọc Hạp Ký còn chia việc: cách A dùng cho Lục Nhâm, cách B dùng khi bói quẻ Dịch, và Tăng San Bốc Dịch (sách bói quẻ) đúng là chép cách B; riêng Dịch Lâm Bổ Di cũng là sách bói quẻ mà chép cách A. Bát Tự của KHK giữ cách A. Skill Lục Hào hiện không tính quý nhân nên không bị ảnh hưởng. Bổ sung 19/12/2026: Tuyển Trạch Kỷ Yếu (sách chọn ngày Triều Tiên, 1867) chép cách A và nói thẳng bài 「甲戊兼牛羊，庚辛逢馬虎」 đã sai từ lâu; Lục Nhâm Đại Toàn cho ba ngày Giáp, Mậu, Canh cùng lấy Sửu làm quý nhân. Bổ sung 22/12/2026 (chín bộ sách ảnh): thêm ba phiếu cho cách A, hai phiếu cho cách B; 諏吉寶鏡圖 chép cả hai bài ở hai chỗ. Đa số vẫn là cách A. Bổ sung 30/12/2026: bản khắc 淵海子平 chép đủ bài cách B, thay cho phiếu cũ chỉ có câu đầu. Bốn sách mới (三車一覽, 三世相, 羅經解定, 羅經頂門針) theo cách A; 三車一覽 nói thẳng cách B là sai. Đa số vẫn là cách A.

Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên chưa tính phiếu): 事林廣記/續集/卷11 (bài 六辛逢馬虎, cách A); 祛疑説 (bài 庚辛逢馬虎, cách B); 説郛 (四庫全書本)/卷073上 (cách B); 御定子史精華 (四庫全書本)/卷116 (cách B).

<a id="bt_tang_can"></a>
### Can tàng trong chi (地支藏干)

Câu hỏi: Mỗi chi chứa những can nào?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/lib.rs (HIDDEN_STEMS)`

**Cách A (KHK chọn): Tý Quý; Sửu Kỷ Quý Tân; Dần Giáp Bính Mậu; Mão Ất; Thìn Mậu Ất Quý; Tỵ Bính Mậu Canh; Ngọ Đinh Kỷ; Mùi Kỷ Đinh Ất; Thân Canh Nhâm Mậu; Dậu Tân; Tuất Mậu Tân Đinh; Hợi Nhâm Giáp.** 2 sách.

- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「子宫癸水在其中，丑癸辛金己土同；寅宫甲木兼丙戊，卯宫乙木独相逢。」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「子藏癸水是禄位，丑己三分辛及癸。」 Bài 十二支中所藏法, đủ mười hai chi, trùng bảng A.

**Cách B: Bảng can nắm lệnh theo ngày trong tháng (Mão có Giáp và Ất, Ngọ có Bính và Đinh, Dậu có Canh và Tân, Tý có Nhâm và Quý).** 1 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「二月建卯，卯中有甲木用事七日，乙木二十三日；」 Mục 论人元司事: đây là bảng chia ngày nắm lệnh của tháng, không phải bài can tàng.

**Kết luận (giữ nguyên).** Hai bài vè can tàng của Uyên Hải Tử Bình và Thần Phong Thông Khảo trùng nhau cả mười hai chi. Bảng của Tam Mệnh Thông Hội trả lời câu hỏi khác (trong tháng, can nào nắm lệnh bao nhiêu ngày), nên không tính là phiếu ngược. KHK giữ bảng A và chưa làm bảng chia ngày nắm lệnh.

<a id="bt_loc"></a>
### Lộc của mười can (十干祿)

Câu hỏi: Lộc của Mậu và Kỷ ở đâu?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (LOC)`

**Cách A (KHK chọn): Giáp Dần, Ất Mão, Bính Mậu Tỵ, Đinh Kỷ Ngọ, Canh Thân, Tân Dậu, Nhâm Hợi, Quý Tý.** 15 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷五`: 「戊生寅死酉，己生酉死寅，就禄于巳午，」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲禄到寅，乙禄到卯，丙戊禄在巳，丁己禄居午，庚禄居申，辛禄居酉，壬禄居亥，癸禄居子。」
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「丙戊禄在巳、午为阳刃、子为飞刃唐符、丑为国印。」
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷02`: 「戊禄巳」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「甲禄在寅，命得寅以坐之，遇丑以向之，逢申以破之，见卯以背之」 Cùng sách: 「戊己之人，寄旺於丙丁」.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷5`: 「如甲禄在寅乙禄在卯甲辰旬寅卯空」 Mục 無禄日.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「甲祿在寅，乙祿在卯」
- Tam Mệnh Chỉ Mê Phú (三命指迷賦), trang `三命指迷賦 (四庫全書本)/卷上`: 「禄者甲禄在寅」
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「甲寅乙卯祿盈豐。丙戊祿巳丁己午。庚申辛酉喜相逢。壬亥癸子偏相優。」
- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全 (四庫全書本)/卷01`: 「日禄寅夘己午己午申酉亥子」 Hàng 日祿 của bảng thần sát mười can, Giáp đến Quý; bản chép viết 巳 thành 己.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 118`: 「甲祿在寅 乙祿在卯 丙戊祿在巳 丁己祿居午 庚祿居申 辛祿居酉 壬祿在亥 癸祿在子」 Chép tay từ ảnh.
- Tam Thế Tướng (三世相), trang `archive.org/20260506_20260506_1143, tờ 27`: 「戊土巳 己月午」 Chép tay từ ảnh. Bảng 祿勳, xếp đủ mười can.
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 69`: 「丙戊在巳丁己午」 Chép tay từ ảnh. Chú ở lề trên, đủ mười can.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 9`: 「丙戊祿在巳 丁己祿居午」 Chép tay từ ảnh. Đủ mười can.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 269`: 「丙戊祿巳丁己午」 Chép tay từ ảnh. Mục 補起祿訣, đủ mười can.

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, Lục Nhâm Đại Toàn, cùng cách đã chọn. Bổ sung 30/12/2026: thêm phiếu của bốn sách mới; phiếu 淵海子平 nay lấy từ bản khắc 1600, đủ mười can.

<a id="bt_duong_nhan"></a>
### Dương Nhận (羊刃, 陽刃)

Câu hỏi: Can âm (Ất Đinh Kỷ Tân Quý) có Nhận không?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (cac_sao)`

**Cách A (KHK chọn): Chỉ năm can dương có Nhận, ở chi đứng ngay sau Lộc.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「子平以甲丙戊庚壬五阳干有刃，乙丁巳辛癸五阴干无刃，」 Chữ 巳 là bản chép nhầm chữ 己.
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「此禄前一位，是惟阳位有刃，阴位无矣。」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「夫阳刃者，号天上之凶星，作人间之恶杀，以禄前一位是也；如甲禄在寅，卯为阳刃。」 Chỉ nêu ví dụ can dương.

**Cách B: Cả mười can đều có, can âm cũng lấy chi đứng sau Lộc (Ất ở Thìn, Đinh Kỷ ở Mùi, Tân ở Tuất, Quý ở Sửu; 辰未未戌丑), có sách gọi là Âm Nhận.** 13 sách.

- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「乙禄到卯、辰为阴刃、戌为飞刃唐符、亥为国印。」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「甲禄到寅，卯为羊刃，乙禄卯，辰为羊刃。」 Bài 羊刃歌 chép lại cách cũ; phần luận của sách này theo cách A.
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「辰者，乙之正位，为阴木之极；」 Sách chép cách cũ trước, rồi nói phép Tử Bình chỉ lấy can dương.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷23`: 「丁刃在未加戌亥徒流加寅惡死」
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/74`: 「羊刃煞起例：甲日在卯，乙日在辰，丙戊日在午，丁己日在未，庚日在酉，辛日在戌，壬日在子，癸日在丑」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「卯者甲之正位，为阳木这极，辰者乙是正位，为阴木之极」
- Lý Hư Trung Mệnh Thư (李虛中命書), trang `李虛中命書 (四庫全書本)/卷上`: 「丁未退神羊刃貴神〔一云半吉〕己未羊刃貴神」
- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `紫微斗數全書/卷二`: 「此二星随禄存安之，前安擎羊禄后安陀罗。假如癸禄在子，丑宫安擎羊，亥宫安陀罗，余仿此。」
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷34`: 「本年禄前一位為羊刃對衝為飛刃名李廣箭凶然惟八干山有之」
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「甲刃在卯乙刃辰。丙戊午上丁己未。庚刃在酉辛刃戌。壬子癸丑細推究。」 Mục 天干刃位, ghi 「祿前一位是」.
- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全 (四庫全書本)/卷01`: 「羊刃夘辰午未午未酉戌子丑」 Hàng 羊刃 của bảng mười can, Giáp đến Quý.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 10`: 「乙生人 羊刃在辰飛刃在戌」 Chép tay từ ảnh. Bảng 陽刃飛刃 đủ mười can. Tờ 52 của cùng sách lại chép 「甲丙戊庚壬五陽有刃 乙丁己辛癸五陰無刃」.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 186, 187`: 「乙生人羊刃在辰飛刃在戌」 Chép tay từ ảnh. Bảng đủ mười can.

**Cách C: Âm Nhận là chi đứng ngay trước Lộc (người Giáp gặp Sửu), khác hẳn với Nhận đứng sau Lộc.** 2 sách.

- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「禄后一辰曰阴刃，男得之妨妻族亲，女得之，妨夫族亲」 Cùng sách: 「羊刃者，禄前一辰是也」, không nói riêng can dương hay can âm.
- Tam Mệnh Chỉ Mê Phú (三命指迷賦), trang `三命指迷賦 (四庫全書本)`: 「隂刃妨夫者禄後一辰名隂刃也」 Lời chú: người Giáp gặp Sửu.

**Cách D: Can âm có Nhận ở chi đứng ngay trước Lộc, tức đế vượng tính nghịch (Ất ở Dần, Đinh ở Tỵ, Tân ở Thân, Quý ở Hợi; 寅巳申亥).** 1 sách.

- Trích Thiên Tủy Xiển Vi (滴天髓闡微), trang `滴天髓闡微`: 「如春之甲用卯刃，乙用寅刃；夏之丙用午刃丁用巳刃，秋之庚用酉刃，辛用申刃，冬之用子刃，癸用亥刃是也。」

**Kết luận (quyết bằng suy luận, giữ nguyên).** Đếm lại trên kho sách local ngày 2026-11-26: 3 sách chỉ cho can dương có Nhận (ba bộ Tử Bình), 9 sách cho cả mười can đều có Nhận ở chi sau Lộc (bảy sách có trong sổ nguồn ghi ở trên, cùng 星命溯源 chưa có trong sổ nguồn; Tam Mệnh Thông Hội và Thần Phong Thông Khảo chép cả hai cách), 1 sách (Trích Thiên Tủy Xiển Vi) đặt Nhận can âm ở chi trước Lộc. Trong chín sách ấy chỉ Thần Phong Thông Khảo là sách Bát Tự; còn lại thuộc Thất Chính, Tử Vi, trạch nhật, lục hào và mệnh thư cổ pháp. Đếm thô thì cách B nhiều sách nhất, nên đây là chỗ chọn bằng suy luận: chủ nhà quyết ngày 2026-11-26 giữ mặc định dòng Tử Bình, luận Bát Tự chỉ dùng Nhận can dương; Nhận can âm (hai vị trí dị bản 辰未未戌丑 và 寅巳申亥) chỉ là dòng tham khảo, không tính điểm, không đưa vào lời giải. Hai sách đời Tống (Ngũ Hành Tinh Kỷ, Tam Mệnh Chỉ Mê Phú) dùng tên Âm Nhận cho chi đứng trước Lộc của can dương, tức một thần sát khác. Bổ sung 19/12/2026: Tuyển Trạch Kỷ Yếu (sách chọn ngày) và Lục Nhâm Đại Toàn cũng chép mười can đều có Nhận ở chi sau Lộc, nên cách B nay có 11 sách. Cả hai đều ngoài dòng Tử Bình, nên quyết định trên không đổi. Bổ sung 30/12/2026: 淵海子平 bản khắc chép cả hai cách: tờ 10 có bảng Nhận cho mười can, tờ 52 nói rõ năm can âm không có Nhận. 三車一覽 (đời Tống) theo cách B. Cách B nay có 13 sách. Chỗ luận Nhận của 淵海子平 vẫn theo cách A, nên quyết định ngày 26/11/2026 giữ nguyên.

<a id="bt_truong_sinh_tho"></a>
### Trường sinh của Thổ (戊己長生)

Câu hỏi: Mậu và Kỷ khởi vòng trường sinh ở đâu?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (SINH)`

**Cách A (KHK chọn): Mậu theo Bính, sinh ở Dần; Kỷ theo Đinh, sinh ở Dậu.** 3 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷五`: 「戊生寅死酉，己生酉死寅，就禄于巳午，」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「戊日生遇寅月，或寅时。」 Mục 学堂 (học đường là chỗ trường sinh của can ngày); Kỷ ghi ở Dậu.
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「六戊生寅，月令水金。」

**Cách B: Thổ đi cùng Thủy, sinh ở Thân.** 10 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「四生 火生在寅，金生在巳，水土长生居申，木生在亥。」
- Ngọc Chiếu Định Chân Kinh (玉照定真經), trang `玉照定真經 (四庫全書本)`: 「戊己土壬癸水到申」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「申金刚健月支逢，水土长生在此宫；」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「水土长生申，临官亥，丙丁壬癸人得之；」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「水土生申，陰陽家之說也，土生於巳，醫家之說也」 Dẫn Lý Hư Trung thư; nói về hành Thổ.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「如宫姓屬土長生於申則巳年氣絶」 Nói về họ thuộc hành Thổ (ngũ tính), không nói về can Mậu Kỷ.
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「水ㆍ土生」 Bảng 長生訣: ô Thân ghi Thủy, Thổ sinh; ô Dần ghi Hỏa sinh, tức Thổ không đi theo Hỏa.
- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/2_20260507_202605, tờ 9`: 「火生于寅也金生于巳也水土生于申也木生于亥也」 Chép tay từ ảnh bản khắc 1787. Mục 四生逐位論; nói về hành Thổ của hào.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 61`: 「水土共生在申」 Chép tay từ ảnh.
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 69`: 「納音屬土長生在坤申」 Chép tay từ ảnh. Nói về hành nạp âm của phân kim, không nói về can.

**Cách C: Thổ sinh ở Tỵ (thuyết của nhà y; có sách chia thể sinh ở Tỵ, dụng sinh ở Thân).** 2 sách.

- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「體生於巳，乘父母之祿，用生於申，繼父母之位而生也。」 Thể của Thổ sinh ở Tỵ, dụng của Thổ sinh ở Thân.
- Ngũ Hành Đại Nghĩa (五行大義), trang `五行大義/1`: 「土王四季。本生於巳。」 Sách đời Tùy. Quyển 2 lại chép Thổ 「寄行於寅。生於卯」, và chia riêng cho Thổ ở Thìn Tuất Sửu Mùi.

**Kết luận (quyết bằng suy luận, giữ nguyên).** Đếm phiếu thì cách B nhiều nhất (sáu sách), cách A ba sách, cách C hai sách; KHK vẫn giữ cách A, quyết bằng suy luận. Lý do: các câu của cách B và C nói về hành Thổ (dùng cho nạp âm, ngũ tính, thần sát tính theo ngũ hành), không nói về can Mậu, can Kỷ; ba bộ Tử Bình chép cả hai câu, mỗi câu dùng cho một việc. Mọi sách đều chép Lộc của Mậu ở Tỵ, Kỷ ở Ngọ (mục bt_loc, chín sách không lệch), mà Lộc chính là cung Lâm Quan của vòng trường sinh; vòng khởi ở Dần mới ra Lâm Quan ở Tỵ, khởi ở Thân thì ra Hợi, trái với bảng Lộc. Vòng trường sinh của KHK tính theo can ngày nên giữ cách A. Nếu sau này KHK tính trường sinh theo nạp âm thì phải dùng cách B. Bổ sung 19/12/2026: Tuyển Trạch Kỷ Yếu chép bảng trường sinh theo hành, Thổ sinh ở Thân như cách B. Đó vẫn là bảng theo hành, không nói can Mậu, can Kỷ, nên lý do trên không đổi. Bổ sung 30/12/2026: thêm hai phiếu cho cách B, đều nói về hành Thổ. Bản khắc 淵海子平 (tờ 6, 94) xếp Mậu sinh ở Dần, Kỷ sinh ở Dậu khi nói về can, khớp với lý do trên.

<a id="bt_am_can_nghich"></a>
### Vòng trường sinh của can âm (陽生陰死)

Câu hỏi: Can âm có đi nghịch (chỗ can dương sinh là chỗ can âm tử) không?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (truong_sinh)`

**Cách A (KHK chọn): Có. Can dương đi thuận, can âm đi nghịch.** 4 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「阳生阴死，阳死阴生，循环逆顺，变化见矣。」
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「阳生阴死，阳死阴生，循环逆顺，变化见矣！」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「阳生阴死，阳死阴生，循环逆顺，变化见矣。」
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「乙ㆍ丁ㆍ己ㆍ辛ㆍ癸陰干，起長生逆行」 Mục 天干正祿 dẫn 《五行論》; bảng 長生訣 cũng ghi 「陽死處陰生；陰死處陽生」.

**Cách B: Không nên câu nệ; xét vượng suy thì can âm đi cùng can dương.** 2 sách.

- Trích Thiên Tủy (滴天髓), trang `滴天髓/03`: 「若專執生死推斷，則誤矣」 Lời chú trong bản chép. Câu 「陽順陰逆，其理固殊，陽生陰死，其論勿執」 ghi ở bản trước không có trong trang 滴天髓/03 (revision 844351) cũng như trong 滴天髓闡微; chưa xác định được sách chứa câu ấy nên thay bằng câu có thật cùng ý.
- Trích Thiên Tủy Xiển Vi (滴天髓闡微), trang `滴天髓闡微`: 「若论命理，则不专以顺逆为凭，」

**Kết luận (giữ phép tính, thêm ghi chú trong kết quả).** Ba sách theo cách A, hai sách (cùng một dòng Trích Thiên Tủy) bác. KHK giữ cách A để gọi tên mười hai cung, và ghi thêm lời Trích Thiên Tủy vào kết quả để người xem biết đừng lấy riêng chữ Tử, Tuyệt của can âm mà kết luận yếu. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, cùng cách đã chọn.

<a id="bt_thien_duc"></a>
### Thiên Đức (天德)

Câu hỏi: Thiên Đức của mười hai tháng ở đâu?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (THIEN_DUC)`

**Cách A (KHK chọn): Giêng Đinh, hai Thân (Khôn), ba Nhâm, tư Tân, năm Hợi (Càn), sáu Giáp, bảy Quý, tám Dần (Cấn), chín Bính, mười Ất, một Tỵ (Tốn), chạp Canh.** 15 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「天德贵人，正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚之例。」
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「正丁二坤宫三壬四辛同五乾六甲上七癸八寅同九丙十居乙子巽丑庚中」
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「堪輿經曰天徳者正月丁二月坤三月壬四月辛五月乾六月甲七月癸八月艮九月丙十月乙十一月巽十二月庚」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「天德合，如正月丁与壬合，二月坤与巽合，三月壬与丁合，四月辛与丙合，余照此。」 Chỉ nêu bốn tháng đầu, trùng bảng A.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「正丁二坤宮，三壬四辛同，五亥六是甲，七癸八艮宮，九丙十乙處，子巳必有功，庚居丑月內」 Dẫn 神白經. Ghi thẳng tháng năm là Hợi, tháng một là Tỵ, đúng cách KHK đổi Càn ra Hợi, Tốn ra Tỵ.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「堪輿經曰天德者正月丁二月坤三月壬四月辛五月乾六月甲七月癸八月艮九月丙十月乙十一月巽十二月庚」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「正丁二坤宮，三壬四辛同，五乾六甲上，七癸八艮中，九丙十居乙，子巽五在庚。」 Chữ 五 ở câu cuối là bản chép nhầm chữ 丑.
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「正丁二坤宮。三壬四辛同。五乾六甲上。七癸八艮逢。九丙十居乙。子巽丑庚中。」
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「丁申壬辛亥甲癸寅丙乙巳庚」 Hàng 天德 của bảng 日吉, tháng Giêng tới tháng Chạp; bốn quẻ Khôn, Càn, Cấn, Tốn ghi bằng chi 申, 亥, 寅, 巳.
- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全 (四庫全書本)/卷01`: 「丁坤壬辛亥甲癸寅丙乙己庚」 Mục 天徳 ở quyển 1; chữ 己 là 巳 (Tốn) chép lẫn.
- Dương Trạch Ái Chúng Thiên (陽宅愛眾篇), trang `archive.org/20260507_20260507_0930, tờ 207`: 「正丁二坤宮 三壬四辛同 五乾六甲上 七癸八艮中 九丙十居乙 子巽丑在庚」 Chép tay từ ảnh.
- Ngọc Đường Thông Thư (玉堂通書), trang `archive.org/20260504_20260504_0158, tờ 407`: 「正丁二申三壬逢四辛五亥六甲同七癸八寅九丙十月乙十一仲冬巳日窮十二月尋庚日是」 Chép tay từ ảnh. Ghi thẳng chi 申, 亥, 寅, 巳 và dùng để chọn ngày.
- Ngũ Yếu Kỳ Thư (五要奇書), trang `archive.org/20260506_20260506_1047, tờ 32`: 「天德 正丁 二坤 三壬 四辛 五乾 六甲 七癸 八艮 九丙 十乙 十一巽 十二庚」 Chép tay từ ảnh. Tập 郭氏元經; dùng cho phương vị, ghi quẻ.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 150`: 「正丁二坤宮 三壬四辛同 五乾六是甲 七癸八艮宮 九丙十乙取 子巽必有功 庚尋丑月內」 Chép tay từ ảnh. Tờ 151 ghi quẻ nằm trong chi: 艮 ở Dần, 巽 ở Tỵ, 坤 ở Thân, 乾 ở Hợi.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 8`: 「正丁二坤宮 三壬四辛同 五乾六甲上 七癸八艮逢 九丙十居乙 子巽丑庚中」 Chép tay từ ảnh.

**Cách B: Như A, riêng tháng một ghi chữ Tý.** 1 sách.

- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「十一月生见子字，十二月生见庚字，此为天德。」 Cùng sách, chỗ khác chép 子巽 (tháng Tý ở Tốn); chữ 子 ở đây có lẽ là chép nhầm chữ 巳.

**Kết luận (thêm mới vào phép tính).** Mười sách trùng nhau (19/12/2026 thêm hai sách chọn ngày Triều Tiên và Lục Nhâm Đại Toàn). Trước đây KHK chưa an Thiên Đức vì bản chép Tam Mệnh Thông Hội chỉ nêu bốn tháng; nay đủ căn cứ nên thêm. Bốn tháng giữa mùa sách ghi quẻ Khôn, Càn, Cấn, Tốn; Thần Phong Thông Khảo và Tinh Học Đại Thành cho biết trên lá số thì xét chi Thân, Hợi, Dần, Tỵ; Ngũ Hành Tinh Kỷ ghi thẳng Hợi và Tỵ. Chỗ ghi Tý ở tháng một chỉ có một lần và trái với chính sách ấy, KHK không theo. Bổ sung 22/12/2026 (chín bộ sách ảnh): thêm ba phiếu cùng bảng. Với chọn ngày, các sách còn lệch ở tháng 2, 5, 8, 11: 玉堂通書 đổi quẻ ra chi và lấy làm ngày tốt như KHK, còn 諏吉寶鏡圖 không ghi ngày Thiên Đức nào ở bốn tháng đó. Bổ sung 30/12/2026: thêm hai phiếu. 三車一覽 giải thích vì sao quẻ Khôn, Càn, Cấn, Tốn nằm trong chi Thân, Hợi, Dần, Tỵ, đúng cách KHK đang đổi quẻ ra chi. Sách này còn đòi Thiên Đức phải gặp ở trụ ngày mới tính; KHK chỉ nêu vị trí.

<a id="bt_nguyet_duc"></a>
### Nguyệt Đức (月德)

Câu hỏi: Nguyệt Đức của mười hai tháng ở đâu?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (NGUYET_DUC)`

**Cách A (KHK chọn): Dần Ngọ Tuất ở Bính; Thân Tý Thìn ở Nhâm; Hợi Mão Mùi ở Giáp; Tỵ Dậu Sửu ở Canh.** 12 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「申子辰会酉出，庚入垣于壬；」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「寅午戌月在丙，申子辰月在壬，亥卯未月在甲，巳酉丑月在庚，此为月德。」
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰月徳者正五九月在丙二六十月在甲三七十一月在壬四八十二月在庚」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「正五九月在丙二六十月在甲三七十一月在壬四八十二月在庚」
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰月德者正五九月在丙二六十月在甲三七十一月在壬四八十二月在庚」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「寅午戌月丙為德。亥卯未局甲旺時，申子辰逢壬水是，巳酉醜庚金生輝。」
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「正五九月在丙方。二六十月甲上當。三七十一向壬走。四八十二入庚鄕。」
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「丙甲壬庚丙甲壬庚丙甲壬庚」 Hàng 月德 của bảng 日吉, tháng Giêng tới tháng Chạp.
- Ngũ Yếu Kỳ Thư (五要奇書), trang `archive.org/20260506_20260506_1047, tờ 34`: 「月德 正丙 二甲 三壬 四庚 五丙 六甲 七壬 八庚 九丙 十甲 十一壬 十二庚」 Chép tay từ ảnh. Tập 郭氏元經.
- Ngọc Đường Thông Thư (玉堂通書), trang `archive.org/20260504_20260504_0158, tờ 222`: 「丙甲壬庚丙甲壬庚丙甲壬庚」 Chép tay từ ảnh. Hàng 月德 của bảng cát thần, tháng Giêng tới tháng Chạp.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 153`: 「寅午戌月在丙 申子辰月在壬 巳酉丑月在庚 亥卯未月在甲」 Chép tay từ ảnh.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 8`: 「寅午戌月在丙 申子辰月在壬 亥卯未月在申」 Chép tay từ ảnh. Chữ 申 cuối là 甲 khắc nhầm; dòng sau ghi 「從寅上起丙甲壬庚」.

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, Tuyển Trạch Yếu Lược, cùng cách đã chọn. Bổ sung 30/12/2026: thêm hai phiếu, cùng bảng.

<a id="bt_nguyet_duc_hop"></a>
### Nguyệt Đức Hợp (月德合)

Câu hỏi: Nguyệt Đức Hợp của mười hai tháng ở can nào?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (NGUYET_DUC_HOP)`

**Cách A (KHK chọn): Dần Ngọ Tuất ở Tân; Thân Tý Thìn ở Đinh; Hợi Mão Mùi ở Kỷ; Tỵ Dậu Sửu ở Ất.** 9 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「月备合，如正月丙与辛合，二月甲与己合，三月壬与丁合，四月庚与乙合，余照此。」 月备合 là chữ chép nhầm của 月德合.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「正月丁为天德，丙为月德，辛为月合，壬为月空。」 Nguyệt Đức Hợp gọi là 月合.
- Ngọc Chiếu Định Chân Kinh (玉照定真經), trang `玉照定真經 (四庫全書本)`: 「寅午戌丙辛月合月德亥夘未甲巳德合申子辰丁壬徳合巳酉丑乙庚徳合」 巳 (亥夘未甲巳德合) đúng là 己; 夘 là 卯.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰月德合者正五九月在辛二六十月在巳三七十一月在丁四八十二月在乙」 巳 đúng là 己.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰月徳合者正五九月在辛二六十月在巳三七十一月在丁四八十二月在乙」 Chép lại 星厯考原, cùng dẫn 厯例; 巳 đúng là 己.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「正月辛，二月己，三月丁，四月乙，五月辛，六月已，七月丁，」 已 đúng là 己.
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「月德合辛巳丁乙辛巳丁乙辛巳丁乙」 Hàng 月德合 của bảng tháng; bản chép viết 己 thành 巳.
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「辛己丁己辛己丁乙辛己丁乙」 Hàng 月德合 của bảng 日吉. Tháng Tư chép 己, các tháng Tám, Chạp cùng nhóm đều là 乙, có lẽ chép nhầm một chữ.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 8`: 「從寅上起辛己丁乙逐位順數」 Chép tay từ ảnh.

**Kết luận (thêm mới vào phép tính).** Đối chiếu trên kho local ngày 2026-11-26: sáu sách cùng một bảng, không có dị bản; các chữ 巳, 已 thay 己 là chép nhầm. Đây là can ngũ hợp với Nguyệt Đức (丙辛, 壬丁, 甲己, 庚乙). KHK đã thêm vào phần bổ sung Bát Tự, chỉ nêu vị trí, không phán cát hung. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, Tuyển Trạch Yếu Lược, cùng cách đã chọn. Bổ sung 30/12/2026: thêm phiếu của bản khắc 淵海子平, cùng bảng.

<a id="bt_sao_tam_hop"></a>
### Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp)

Câu hỏi: Dịch Mã, Hàm Trì, Kiếp Sát an theo chi năm ra sao?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (cuc)`

**Cách A (KHK chọn): Thân Tý Thìn có Mã ở Dần, Hàm Trì ở Dậu, Kiếp Sát ở Tỵ; ba nhóm còn lại xoay theo.** 10 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「申子辰人，马在寅」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「寅午戌生见申字,申子辰生见寅字,巳酉丑生见亥字,亥卯未生见巳字,此为驿马。」
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「咸池：主色欲，酉午卯子酉午卯子酉午卯子。」 Mười hai chữ xếp theo chi năm Tý đến Hợi; dòng Kiếp Sát là 巳寅亥申 lặp ba lần.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「申子辰馬在寅」
- Tam Mệnh Chỉ Mê Phú (三命指迷賦), trang `三命指迷賦 (四庫全書本)/卷上`: 「馬者如寅午戌馬在申」
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「寅午戌馬在申。亥卯未馬在巳。申子辰馬在寅。巳酉丑馬在亥。」 Chỉ chép Dịch Mã.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 155`: 「申子辰馬在寅 寅午戌馬在申 巳酉丑馬在亥 亥卯未馬在巳」 Chép tay từ ảnh. Kiếp Sát ở tờ 167 cũng cùng bảng: 「申子辰生人 巳為劫殺」.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 9`: 「申子辰馬居寅 寅午戌馬居申 巳酉丑馬在亥 亥卯未馬坐巳」 Chép tay từ ảnh.
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 69`: 「申子辰馬在寅」 Chép tay từ ảnh. Chú ở lề trên, đủ bốn nhóm. Chỉ chép Dịch Mã.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 269`: 「申子辰馬居寅」 Chép tay từ ảnh. Mục 補起馬訣, đủ bốn nhóm. Chỉ chép Dịch Mã.

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, cùng cách đã chọn. Bổ sung 30/12/2026: thêm bốn phiếu, cùng bảng.

<a id="bt_khoi_van"></a>
### Tuổi vào đại vận (起運)

Câu hỏi: Đổi số ngày tới tiết ra tuổi vào vận thế nào?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/engine.rs (start_age, progress)`

**Cách A (KHK chọn): Ba ngày tính một năm.** 7 sách.

- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「折除乃三日为年；」
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「古人以大运则一辰十岁，折除以三日为年者何？」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「折除三日，为一岁，」
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註), trang `珞琭子三命消息賦註 (四庫全書本)/卷上`: 「運行則一辰十嵗折除乃三日為年」
- Lý Hư Trung Mệnh Thư (李虛中命書), trang `李虛中命書 (四庫全書本)/卷下`: 「十干分之為月三日成之一年」 Cùng câu: 陽男隂女順而理隂男陽女逆而推 (dương nam âm nữ đi thuận, âm nam dương nữ đi nghịch), trùng cách KHK đang tính.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「運行則一辰十歲，折除乃三日為年」 Chép lại câu của Lạc Lộc Tử rồi chú.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 43`: 「三日為一年」 Chép tay từ ảnh. Ví dụ: 17 ngày thành 5 tuổi 8 tháng, 13 ngày thành 4 tuổi 4 tháng, tức giữ phần lẻ.

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản. Bổ sung 30/12/2026: 三車一覽 (tờ 43) giữ phần lẻ khi chia ba, đúng cách KHK đang tính. Bản khắc 淵海子平 (tờ 3) chép lối làm tròn: dư hai ngày thì tính thêm một tuổi, dư một ngày thì bỏ; cùng tờ lại có phép tính mỗi giờ là mười ngày. Chỗ khác nhau là cách làm tròn, không phải tỉ lệ ba ngày một năm. KHK giữ phần lẻ.

<a id="bt_nap_am"></a>
### Nạp âm sáu mươi Giáp Tý (納音)

Câu hỏi: Ba mươi cặp can chi ứng với hành nạp âm nào; có cặp nào các sách chép khác hành không?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (nap_am); rust/crates/khk-tu-vi/src/dong_co.rs (NAP_AM)`

**Cách A (KHK chọn): Một bảng ba mươi cặp, cùng một dãy hành ở mọi sách (甲子乙丑 Kim ... 壬戌癸亥 Thủy).** 11 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷一`: 「甲午乙未则气已成，物质自坚实，混于沙而别于沙，居于火而炼于火，乃曰沙中金也」 Đủ 30 cặp, hành khớp bảng chuẩn.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「甲午乙未砂中金」 Bảng đủ 30 cặp đầu quyển 1, hành khớp.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷01`: 「甲申乙酉井泉水者金臨官申帝旺酉金既生旺則水由以生然方生之際力量未洪故曰井泉水也」 Đủ 30 cặp, hành khớp.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷1`: 「〔甲午乙未〕金　〔丙申丁酉〕火　〔戊戌己亥〕木　〔庚子辛丑〕土　〔壬寅癸卯〕金」 Chỉ chép hành của 30 cặp, cố ý không chép 30 tên
- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `紫微斗數全書/卷二`: 「甲午乙未沙中金，丙申丁酉山下火」 Đủ 30 cặp, hành khớp.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷29`: 「金　沙中劒鋒兩般金　若居震上莫相侵外有四金須忌火」 Không có bảng 30 cặp
- Hỏa Châu Lâm (火珠林), trang `火珠林`: 「出刀伤人者，壬申乃剑锋金也」 Chứng cứ một phần: 壬申 剑锋金, 壬午 杨柳木, 辛亥 钗钏金, đều khớp.
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「且如甲子乙丑，纳音是金即金也，余同此推」 Không chép bảng
- Lý Hư Trung Mệnh Thư (李虛中命書), trang `李虛中命書 (四庫全書本)/卷中`: 「庚申石榴木夏旺故喜戊午」 Chứng cứ một phần: 庚申 石榴木, khớp.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「如甲子日立春，屬海中金」 Chứng cứ một phần
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 46`: 「甲子乙丑海中金丙寅丁卯爐中火戊辰己巳大林木」 Chép tay từ ảnh. Đủ 30 cặp.

**Kết luận (giữ nguyên).** Đối chiếu trên kho local ngày 2026-11-26: chín nguồn có đủ bảng, không cặp nào lệch hành. Khác tên chỉ ở hai cặp (沙中金 hay 砂石金; 井泉水 hay 泉中水), hành giữ nguyên. Hai bảng của KHK (Bát Tự và Tử Vi) trùng hành 60/60. Bổ sung 30/12/2026: thêm phiếu của 羅經解定, đủ bảng.

<a id="bt_co_than_qua_tu"></a>
### Cô Thần, Quả Tú (孤辰, 寡宿)

Câu hỏi: Cô Thần, Quả Tú tính theo chi năm, ba chi một phương, ở chi nào?

Chỗ tính trong KHK: `rust/crates/khk-bat-tu/src/bo_sung.rs (cac_sao); rust/crates/khk-tu-vi/src/sao_phu.rs (CO_THAN, QUA_TU)`

**Cách A (KHK chọn): Theo chi năm: 亥子丑 Cô 寅 Quả 戌; 寅卯辰 Cô 巳 Quả 丑; 巳午未 Cô 申 Quả 辰; 申酉戌 Cô 亥 Quả 未.** 10 sách.

- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「申酉戌，孤亥、寡未亥子醜，孤寅、寡戌（三命纂局）」 Dẫn 三命纂局.
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「如亥子丑逐方三位，进前一辰见寅为孤，退后一辰见戌为寡」 Câu quy tắc trùng lời 燭神經 mà 五行精紀 dẫn
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「孤神解曰：子丑寅卯辰巳午未申酉戌亥，寅寅巳巳巳申申申亥亥亥寅」 Bảng 12 chi
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷03`: 「寅卯辰人怕巳丑巳午未人畏申辰申酉戌人嫌亥未亥子丑人寅戌嗔」 Ca quyết chung với 張果星宗, 神峰通考.
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「寅卯辰人怕己丑，巳午未人畏申辰。申酉戌人嫌亥未，亥子丑人寅戌嗔。」 Chữ nhầm: 己丑 đúng là 巳丑.
- Tam Mệnh Chỉ Mê Phú (三命指迷賦), trang `三命指迷賦 (四庫全書本)`: 「如寅卯辰生人見巳為孤神見丑為寡宿命逢二殺必主妨害六親損尅骨肉矣」 Bản chú đề 岳珂 補注
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註), trang `珞琭子三命消息賦註 (四庫全書本)/卷下`: 「嵗星者太嵗也不可在孤神之上假令寅卯辰人遇太嵗在巳是也」 徐子平 chú
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷36`: 「合婚者乃謂亥子丑年正月生男命為孤辰主妨妻九月生女命為寡宿主妨夫」 Thuật lại lệ hợp hôn của thuật sĩ rồi bác bỏ
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 192`: 「亥子丑生人 寅為孤辰 戌為寡宿」 Chép tay từ ảnh.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 12`: 「寅卯辰人怕巳丑 巳午未人畏申辰」 Chép tay từ ảnh. Dòng 申酉戌 in mờ, không dùng làm chứng.

**Kết luận (giữ nguyên).** Đối chiếu trên kho local ngày 2026-11-26: bảy sách độc lập cùng một bảng; hai chỗ trông lệch là chữ chép nhầm. Hai nơi tính trong KHK (bo_sung.rs và sao_phu.rs) nhất quán. Bổ sung 30/12/2026: thêm hai phiếu. 三世相 (tờ 31) lại tính theo mùa sinh và giờ sinh; đó là phép khác, chỉ có một sách, không vào bảng phiếu.

<a id="bt_tieu_van"></a>
### Tiểu vận (小運)

Câu hỏi: Tiểu vận khởi từ đâu cho nam và nữ?

Chỗ tính trong KHK: `KHK chưa có (không thấy 小運/tieu_van trong repo)`

**Cách A (KHK chọn): Nam 1 tuổi khởi 丙寅 đi thuận, nữ 1 tuổi khởi 壬申 đi nghịch, mỗi năm 1 vị trí.** 8 sách.

- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「故男一歲順起於丙寅，陰生於午，至申三陰成矣，故女命逆行，一歲起壬申。」 Dẫn 閻東叟書
- Lý Hư Trung Mệnh Thư (李虛中命書), trang `李虛中命書 (四庫全書本)/卷下`: 「小運天左地右陽備於寅隂備於申故男一嵗起於寅女一嵗起於申」 Chú: 甲子年男起丙寅女起壬申.
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註), trang `珞琭子三命消息賦註 (四庫全書本)/卷下`: 「寅為三陽化起泰卦故小運起丙寅申為三隂生處否卦女小運起壬申」 Chú giải
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷03`: 「凡小運不論隂陽二命男一嵗起丙寅順行女一嵗起壬申逆行一宫」
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「古人以男起丙寅，女起壬申，以是定逐年祸福」 Tác giả chỉ thuật lại cách cổ rồi chê
- Đại Lục Nhâm Bí Bản (大六壬秘本), trang `archive.org/20260504_20260504_1247, tờ 81`: 「年者男一歲起丙寅順行 女一歲起壬申逆行」 Chép tay từ ảnh. Sách Lục Nhâm, gọi là 行年. Tờ 121 đến 122 kể thêm bốn cách khởi khác của các sách rồi giữ Dần cho nam, Thân cho nữ.
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論), trang `archive.org/20260506_20260506_1822, tờ 44`: 「男順行 一歲丙寅 … 女逆行 一歲壬申」 Chép tay từ ảnh. Bảng theo từng mốc mười tuổi.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 3`: 「男一歲起丙寅順行二歲丁卯」 Chép tay từ ảnh. Đoạn sau: 「女一歲起壬申逆行二歲辛未」.

**Cách B: Khởi từ trụ giờ sinh, năm dương thuận, năm âm nghịch theo cách đi đại vận, mỗi năm 1 vị trí.** 1 sách.

- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 3, 4`: 「小運順逆由時生而行之順逆亦以年定」 Chép tay từ ảnh. Sách dẫn từ 秘書.

**Kết luận (chưa làm, chờ thêm nguồn).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 5 sách độc lập theo cách chọn; các cách hoặc hệ khác trong kho: B (1 sách), C (1 sách), không đưa vào bảng phiếu vì nói việc khác hoặc không đủ phiếu có trong sổ nguồn. KHK chưa theo cách này (chưa tính hoặc đang dùng phép khác); chỉ ghi nhận, chưa đổi phép tính. Độ tin: vua. Bổ sung 30/12/2026: 三車一覽 và bản khắc 淵海子平 theo cách A, cách A nay có tám sách. 淵海子平 chép thêm cách B từ một cuốn gọi là 秘書 và nói thử nhiều lần thấy đúng. KHK vẫn chưa tính tiểu vận; nếu làm thì theo cách A và ghi cách B là dị bản.

<a id="bt_ranh_nam"></a>
### Ranh năm và ranh tháng (立春, 節)

Câu hỏi: Lập mệnh Bát Tự thì tháng tính theo tiết hay theo sóc, năm đổi ở Lập Xuân hay mồng một?

Chỗ tính trong KHK: `rust/crates/khk-lich/src/lib.rs (four_pillars, lap_xuan_truoc)`

**Cách A (KHK chọn): Theo tiết khí: tháng đổi ở 12 tiết, Lập Xuân mở tháng Dần; năm đi theo tháng Dần nên đổi ở Lập Xuân (giao xuân).** 11 sách.

- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷二`: 「假如甲子阳男十二月二十四日已时生，是月也二十九日申时立春，阳男数以未来之日」 Ví dụ khởi đại vận: đếm tới Lập Xuân là "tiết sắp tới", tức tháng đổi ở tiết.
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「如甲子年，甲己之年丙作首，正月逢丙寅，初一立春后一日生男，折除三日，为一岁」 Tháng Giêng 丙寅 gắn với Lập Xuân, can tháng độn theo can năm.
- Trích Thiên Tủy Xiển Vi (滴天髓闡微), trang `滴天髓闡微`: 「如寅月生人，立春后七日前，皆值戊土用事」 Nguyên chú của 滴天髓: tháng Dần đếm ngày từ Lập Xuân.
- Trích Thiên Tủy (滴天髓), trang `滴天髓/17`: 「如寅月生人，立春後七日前，皆值戊土用事」 Bản gốc của câu trên
- Uyên Hải Tử Bình (淵海子平), trang `淵海子平`: 「立春念三丙火用，餘日甲木旺提纲」 Ca quyết nhân nguyên: tháng Dần tính từ Lập Xuân.
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註), trang `珞琭子三命消息賦註 (四庫全書本)/卷下`: 「假令隂命男三月下旬生得節氣深八嵗運乙酉年庚辰月乙丑日辛巳時」 Tháng và số vận tính theo tiết khí nông sâu.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷03`: 「只論立春驚蟄清明立夏芒種小暑立秋白露寒露立冬大雪小寒論節不論氣」 Mục khởi đại vận (phần bát tự trong sách Thất Chính): chỉ tính 12 tiết, không tính trung khí.
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「並以立春為始，看立春在甚時」 Phép tính tiết của 12 tháng khởi từ Lập Xuân: tháng theo tiết.
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「当分节前、气后以定四时寒暑」 Thất Chính định mùa và lệnh tinh theo tiết khí
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「立春節之前，乃新舊歲官交承之時」 Trạch nhật: thần sát năm đổi ở Lập Xuân.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷34`: 「謂之歳官交承如已過立春後年月凶神方位已定不可修作」 Trạch nhật: qua Lập Xuân thì thần sát năm mới đã định.

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (tra và đọc văn bản gốc): 8 sách độc lập theo cách chọn; các cách hoặc hệ khác trong kho: B (4 sách), C (2 sách), không đưa vào bảng phiếu vì nói việc khác hoặc không đủ phiếu có trong sổ nguồn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: vua.

## Tử Vi

<a id="tv_khoi_viet"></a>
### Thiên Khôi, Thiên Việt (天魁, 天鉞)

Câu hỏi: Can Bính, Đinh có Khôi Việt ở Hợi Dậu hay Hợi Tuất?

Chỗ tính trong KHK: `rust/crates/khk-tu-vi/src/dong_co.rs (KHOI_VIET)`

**Cách T: Bản chép mạng của Toàn Thư: Bính Đinh ở Hợi Tuất (猪狗); Tân ghi Dần trước Ngọ (虎马).** 1 sách.

- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `紫微斗數全書/卷二`: 「甲戊庚牛羊，乙己鼠猴乡，六辛逢虎马，壬癸免蛇藏，丙丁猪狗位，此是贵人方。」 免 là 兔 chép nhầm

**Cách K (KHK chọn): Bản khắc của Toàn Thư: Bính Đinh ở Hợi Dậu (猪鷄); Tân ghi Ngọ trước Dần (馬虎).** 1 sách.

- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `archive.org/20260506_20260506_1217, tờ 74`: 「甲戊庚牛羊 乙己鼠猴鄉 六辛逢馬虎 壬癸兔蛇藏 丙丁猪鷄位 此是貴人方」 Chép tay từ ảnh. Bản 南陽堂, quyển 3. Mọi lá số mẫu tuổi Bính, Đinh trong sách đều đặt Khôi ở Hợi, Việt ở Dậu; tuổi Tân Khôi ở Ngọ, Việt ở Dần.

**Kết luận (quyết bằng suy luận, đổi phép tính).** Hai bản của cùng một sách lệch nhau. Bản khắc có bài vè và 114 lá số mẫu cùng nói Hợi Dậu, trùng bảng Thiên Ất của mười ba sách môn khác; chữ 狗 chỉ có ở bản chép mạng, nên nhiều khả năng là chép nhầm chữ 鷄 (suy luận). Trước 22/12/2026 KHK dùng bản chép mạng; chủ dự án duyệt đổi theo bản khắc ngày 22/12/2026.

<a id="tv_tu_hoa"></a>
### Tứ hóa của can Canh (庚年四化)

Câu hỏi: Năm Canh, Hóa Khoa và Hóa Kỵ ở sao nào?

Chỗ tính trong KHK: `rust/crates/khk-tu-vi/src/dong_co.rs (TU_HOA)`

**Cách T (KHK chọn): Bản chép mạng của Toàn Thư: Khoa ở Thái Âm, Kỵ ở Thiên Đồng (日武陰同).** 1 sách.

- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `紫微斗數全書/卷二`: 「庚日武阴同为首」

**Cách K: Bản khắc của Toàn Thư: Khoa ở Thiên Đồng, Kỵ ở Thiên Tướng (日武同相).** 1 sách.

- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `archive.org/20260506_20260506_1217, tờ 75`: 「庚日武同相為首」 Chép tay từ ảnh. Bản 南陽堂, quyển 3. Các lá số mẫu tuổi Canh trong sách cũng ghi 天同科, 天相忌.

**Kết luận (quyết bằng suy luận, giữ nguyên).** Chín can còn lại hai bản chép giống nhau và khớp bảng KHK. Riêng can Canh, bản khắc nhất quán giữa bài vè và lá số mẫu, còn bản chép mạng không có lá số nào để kiểm. Sách Việt lại hay dùng cách thứ ba (Đồng Khoa, Âm Kỵ), xem skills/khk-tu-vi/references/boundaries.md. Chưa cách nào đủ sách để thắng, nên chủ dự án chốt ngày 22/12/2026: giữ bảng đang dùng, lá số tuổi Canh ghi rõ cả ba cách. Có thêm sách Tử Vi cổ thì xét lại.

<a id="tv_menh_chu"></a>
### Mệnh chủ, Thân chủ (命主, 身主)

Câu hỏi: Sao Mệnh chủ và Thân chủ theo chi nào?

Chỗ tính trong KHK: `rust/crates/khk-tu-vi/src/sao_phu.rs (MENH_CHU, THAN_CHU, than_chu)`

**Cách A (KHK chọn): Mệnh chủ: 子貪狼, 丑亥巨門, 寅戌祿存, 卯酉文曲, 辰申廉貞, 巳未武曲, 午破軍. Thân chủ: 子午火/鈴, 丑未天相, 寅申天梁, 卯酉天同, 辰戌文昌, 巳亥天機.** 1 sách.

- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書), trang `紫微斗數全書/卷二`: 「贪狼子宫，巨门丑亥宫，禄存寅戌宫，文曲卯酉宫，廉真申辰宫，武曲巳未宫，破军午宫」 Mệnh chủ theo chi cung Mệnh

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 1 sách độc lập theo cách chọn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: vua. Bổ sung 22/12/2026 (chín bộ sách ảnh): bản khắc Toàn Thư (tờ 79, 80) chép cùng bảng.

## Lục Hào

<a id="lh_quai_than"></a>
### Quái thân (卦身)

Câu hỏi: Có tính quái thân không, và dùng nó ra sao?

Chỗ tính trong KHK: `rust/crates/khk-cli/src/luc_hao.rs (quai_than)`

**Cách A (KHK chọn): Có. Hào Thế dương thì đếm từ Tý, hào Thế âm thì đếm từ Ngọ, đếm từ hào sơ tới hào Thế; coi quái thân như thân thứ sáu.** 4 sách.

- Hỏa Châu Lâm (火珠林), trang `火珠林`: 「曰：阳世则从子月起，阴世还当午月生，此即卦身也。」 Cùng mục: 「卦身当一亲」 (quái thân tính là một thân), và khi hào Thế gặp không vong thì xem quái thân.
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/1`: 「卦之身，月卦是也。世之身，子午持世身居初之類是也。凡卦身之身，用之爲重。」 Ví dụ của sách: quẻ Cách là quẻ tháng hai, lấy hào sơ Mão làm thân, khớp phép đếm của Hỏa Châu Lâm.
- Hoàng Kim Sách (黃金策), trang `黄金策`: 「世與卦身，以和為貴」 Sách dùng quái thân trong lời đoán, không chép phép tính.
- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/20260507_20260507_0428, tờ 21`: 「陰世則從五月起，陽世還從子月生。欲得識其卦中意，從初數至世方真。」 Chép tay từ ảnh bản khắc 1787.

**Cách B: Không dùng. Thử nhiều quẻ không nghiệm, chỉ xem hào Thế.** 1 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「野鶴曰卦身亦不驗﹐亦用世爻。」

**Kết luận (thêm mới vào phép tính).** Ba sách dùng quái thân (Hỏa Châu Lâm chép phép tính, Dịch Lâm Bổ Di gọi là nguyệt quái và cho là quan trọng, Hoàng Kim Sách dùng trong lời đoán); riêng Tăng San Bốc Dịch thử rồi bỏ. Theo số đông, KHK tính và in quái thân theo phép của Hỏa Châu Lâm, kèm lời Tăng San Bốc Dịch để người xem biết có sách không dùng; KHK không tự luận từ quái thân. Phép tính đã kiểm: mười hai quẻ tiêu tức ra đúng tháng của quẻ, và quẻ Cách ra Mão như ví dụ của Dịch Lâm Bổ Di.

<a id="lh_phuc_than"></a>
### Phục thần (伏神)

Câu hỏi: Khi dụng thần không hiện trên quẻ thì tìm ở đâu?

Chỗ tính trong KHK: `rust/crates/khk-cli/src/luc_hao.rs (build); rust/crates/khk-dich/src/lib.rs (fushen_locate)`

**Cách A (KHK chọn): Tìm ở quẻ đầu của cung (quẻ thuần); hào ấy nằm phục dưới hào cùng vị trí của quẻ đang xem.** 4 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「則本宮首卦尋之﹐因本宮首卦﹐父子財官六親俱全之故耳」
- Hỏa Châu Lâm (火珠林), trang `火珠林`: 「曰：本宫之六亲在飞象之下，为之亲王，为之伏神。」
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/1`: 「如六爻不见主象者却取伏神推之」 Ví dụ của sách: 「只有本宫戊午火爲財，又伏在亥水之下」. Sách còn một thuyết khác về phi phục: 「陽伏陰而陰伏陽」, quẻ dương phục quẻ âm; Bốc Phệ Chính Tông bác thuyết này.
- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/2_20260507_202605, tờ 8`: 「令以乾卦爲法他宮他卦皆是以本宮首卦爲下七卦之伏神也」 Chép tay từ ảnh bản khắc 1787. Tờ 17 bác thuyết phục thần của Dịch Lâm Bổ Di.

**Kết luận (giữ nguyên).** Các sách đã đọc đều chép như nhau, không có dị bản.

<a id="lh_tien_thoai"></a>
### Tiến thần, thoái thần (進神, 退神)

Câu hỏi: Những cặp hào nào hóa tiến, những cặp nào hóa thoái?

Chỗ tính trong KHK: `rust/crates/khk-dich/src/luc_hao_sau.rs`

**Cách A (KHK chọn): Bảy cặp tiến (亥子, 寅卯, 巳午, 申酉, 丑辰, 辰未, 未戌); thoái là chiều ngược lại.** 1 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「亥化子﹐寅化卯﹐巳化午﹐申化酉﹐丑化辰﹐辰化未﹐未化戌。」

**Cách B: Thêm cặp thứ tám, 戌 hóa 丑 là tiến, 丑 hóa 戌 là thoái.** 1 sách.

- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/2_20260507_202605, tờ 14`: 「凡卦中亥變子丑變辰寅變卯辰變未巳變午未變戌申變酉戌變丑乃進神也進神者吉凶倍增其勢也」 Chép tay từ ảnh bản khắc 1787.

**Kết luận (quyết bằng suy luận, giữ nguyên).** Mỗi cách một sách, chỉ khác cặp Tuất với Sửu; bảy cặp kia trùng nhau. Dữ liệu KHK ghi bảy cặp chung vì đó là phần cả hai sách cùng nhận, cặp Tuất với Sửu ghi là dị bản. Dịch Lâm Bổ Di có nói tiến độ, thoái độ nhưng chỉ nêu ví dụ, không kể đủ cặp, nên không tính phiếu.

<a id="lh_phan_ngam"></a>
### Phản ngâm (反吟)

Câu hỏi: Quẻ hóa thế nào thì gọi là phản ngâm?

Chỗ tính trong KHK: `rust/crates/khk-dich/src/luc_hao_sau.rs`

**Cách A (KHK chọn): Quẻ phản ngâm khi hóa sang quẻ đối cung; hào phản ngâm khi địa chi hóa ra xung với chính nó.** 2 sách.

- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/2_20260507_202605, tờ 10`: 「反吟卦有二有卦之反吟有爻之反吟卦之反吟卦變相冲也爻之反吟爻變相冲也」 Chép tay từ ảnh bản khắc 1787; tờ 11 nêu ví dụ Quy Muội hóa Tùy.
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/1`: 「爻犯者，巳變亥、亥變巳之類，巽之坤、鼎之豫卦是也。」 Phần hào phản ngâm.

**Kết luận (giữ nguyên).** Hai sách nói như nhau. Tăng San Bốc Dịch lấy Càn hóa Khôn làm ví dụ quẻ phản ngâm, khác bảng đối cung của hai sách này; KHK theo bảng đối cung và ghi chỗ khác.

<a id="lh_phuc_ngam"></a>
### Phục ngâm (伏吟)

Câu hỏi: Quẻ hóa thế nào thì gọi là phục ngâm?

Chỗ tính trong KHK: `rust/crates/khk-dich/src/luc_hao_sau.rs`

**Cách A (KHK chọn): Quẻ trong hoặc quẻ ngoài đổi giữa Càn và Chấn, hào động mà địa chi hóa ra vẫn như cũ.** 1 sách.

- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/2_20260507_202605, tờ 11`: 「伏吟卦有三乾卦變震震變乾无妄變大壯大壯變无妄此子寅辰復化子寅辰午申戌復化午申戌內外卦之伏吟一也」 Chép tay từ ảnh bản khắc 1787.

**Kết luận (giữ nguyên).** Mới có một sách nói rõ phép tính. Tăng San Bốc Dịch chỉ nói ý nghĩa (「內伏吟我心不遂，外伏吟他忌不安。」). Dịch Lâm Bổ Di còn gọi tám quẻ thuần là phục ngâm, KHK không theo nghĩa đó.

<a id="lh_nap_giap"></a>
### Nạp giáp (納甲)

Câu hỏi: Tám quẻ nạp can nào, và nạp chi từng hào thế nào?

Chỗ tính trong KHK: `rust/crates/khk-dich/src/lib.rs (najia)`

**Cách A (KHK chọn): 乾 nạp 甲壬, 坤 乙癸, 震 庚, 巽 辛, 坎 戊, 離 己, 艮 丙, 兌 丁; chi theo bảng 渾天甲子.** 8 sách.

- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷1`: 「乾納甲壬坤納乙癸乾坤包括始終之義也其餘六卦則自下而上法畫卦者之自下而上也震巽隂陽起於下故震納庚巽納辛坎離隂陽交於中故坎納戊離納己艮兌隂陽極於上故艮納丙兌納丁」 Đủ 8 quẻ nạp can.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷01`: 「考原曰乾納甲壬坤納乙癸乾坤包括始終之義也其餘六卦則自下而上」 Dẫn nguyên 考原 (có ghi 考原曰)
- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「乾內甲外壬，三男丙戊庚；坤內乙外癸，三女丁己辛。」 Nạp can: 乾甲壬 坤乙癸, 艮丙 坎戊 震庚, 兌丁 離己 巽辛.
- Độn Giáp Diễn Nghĩa (遁甲演義), trang `遁甲演義 (四庫全書本)/卷3`: 「易稱乾納甲壬乾為天天道上升以甲數至壬其數九」 Chỉ nói 乾坤 (甲壬, 乙癸)
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷一`: 「纳音与《易》纳甲同法：乾纳甲、坤纳癸」 Giản thể, chỉ nói lược 乾甲 坤癸 (không đủ 壬/乙).
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「乾金甲子外壬午。」 Mục 渾天納甲裝卦訣, đủ tám quẻ; quẻ Khôn ghi 「坤土乙未外癸丑」.
- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/20260507_20260507_0428, tờ 20`: 「乾金甲子外壬午」 Chép tay từ ảnh bản khắc 1787. Bài đủ tám quẻ, như Tăng San Bốc Dịch.
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 36`: 「乾納甲坤納乙山澤通氣故艮納丙兌納丁」 Chép tay từ ảnh. Đoạn tiếp: Khảm Mậu, Ly Kỷ, Chấn Canh, Tốn Tân; quẻ ngoài của Càn nạp Nhâm, của Khôn nạp Quý. Chỉ nói nạp can.

**Kết luận (giữ nguyên).** Đối chiếu trên kho local ngày 2026-11-26: mười sách độc lập cùng một bảng, chỉ có chữ chép nhầm. Bảng KHK khớp từng ô. Địa chi hào hai, hào ba chỉ Tăng San Bốc Dịch nêu trực tiếp. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, cùng cách đã chọn. Bổ sung 30/12/2026: thêm phiếu của 羅經解定.

<a id="lh_luc_thu"></a>
### Lục thú (六獸)

Câu hỏi: Lục thú khởi từ con nào theo can ngày?

Chỗ tính trong KHK: `rust/crates/khk-dich/src/lib.rs (six_spirits)`

**Cách A (KHK chọn): 甲乙青龍, 丙丁朱雀, 戊勾陳, 己螣蛇, 庚辛白虎, 壬癸玄武; chạy từ hào sơ lên thượng.** 3 sách.

- Tăng San Bốc Dịch (增刪卜易), trang `增刪卜易`: 「甲乙起靑龍，丙丁起朱雀，戊日起勾陳，己日起螣蛇，庚辛起白虎，壬癸起元武。」 Đủ 6 cặp can ngày
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/1`: 「甲乙爲青龙，其神属木名东方春季得令，應甲乙寅卯之日所主」 Chỉ nêu 甲乙 = 青龍 (giản thể)
- Bốc Phệ Chính Tông (卜筮正宗), trang `archive.org/20260507_20260507_0428, tờ 20`: 「甲乙起青龍。丙丁起朱雀。戊日起勾陳。己日起螣蛇。庚辛起白虎。壬癸起玄武。」 Chép tay từ ảnh bản khắc 1787.

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 2 sách độc lập theo cách chọn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: vua.

## Chọn ngày

<a id="tn_thien_xa"></a>
### Thiên Xá (天赦)

Câu hỏi: Ngày Thiên Xá là những ngày nào?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (天赦)`

**Cách A (KHK chọn): Mùa xuân ngày Mậu Dần, mùa hạ ngày Giáp Ngọ, mùa thu ngày Mậu Thân, mùa đông ngày Giáp Tý.** 8 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰春戊寅夏甲午秋戊申冬甲子是也」
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰春戊寅夏甲午秋戊申冬甲子是也」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「天赦吉日春戊寅，夏甲午，秋戊申，冬甲子。」
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「春戊寅夏甲午秋戊申冬甲子」 Mục 天赦日.
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「戊寅甲午戊申甲子」 Hàng 天赦, bốn cột xuân, hạ, thu, đông.
- Đổng Công Tuyển Trạch Nhật Yếu Lãm (董公選擇日要覽), trang `董公選擇日要覽`: 「戊寅天赦用之卻吉」 Tháng Giêng, ngày Khai Dần. Các tháng Năm, Bảy, Mười Một chép 甲午天赦, 戊申天赦, 甲子天赦.
- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全 (四庫全書本)/卷01`: 「春戊寅夏甲午」 Bảng chép dồn cột: nửa sau 「秋戊申冬甲子」 nằm cách mấy chữ trong cùng mục 天赦.
- Uyên Hải Tử Bình (淵海子平), trang `archive.org/20260506_20260506_1149, tờ 9`: 「春戊寅 夏甲午 秋戊申 冬甲子」 Chép tay từ ảnh.

**Kết luận (giữ nguyên).** Bảy sách chép giống nhau; Lục Nhâm Đại Toàn chép dồn cột nhưng đủ bốn ngày, Đổng Công Tuyển Trạch ghi bốn ngày ở bốn tháng giữa mùa. KHK giữ nguyên. Bổ sung 30/12/2026: thêm phiếu của bản khắc 淵海子平, cùng bảng.

<a id="tn_thien_an"></a>
### Thiên Ân (天恩)

Câu hỏi: Ngày Thiên Ân là những ngày nào?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (天恩)`

**Cách A (KHK chọn): Mười lăm ngày. Giáp Tý tới Mậu Thìn, Kỷ Mão tới Quý Mùi, Kỷ Dậu tới Quý Sửu.** 4 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰常以甲子至戊辰巳卯至癸未巳酉至癸丑凡一十五日」 Bản Tứ Khố viết 巳 thay 己.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「天恩吉日甲子，乙丑，丙寅，丁卯，戊辰，已卯，庚辰，辛巳，壬午，癸未，已酉．庚戌，辛亥，壬子，癸醜。」 Bản chép viết 已 thay 己, 醜 thay 丑.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰常以甲子至戊辰己夘至癸未己酉至癸丑凡一十五日」
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「甲子，乙丑，丙寅，丁卯，戊辰，己卯，庚辰，辛巳，壬午，癸未，己酉，庚戌，辛亥，壬子，癸丑。」

**Kết luận (giữ nguyên).** Các sách chép cùng mười lăm ngày. KHK giữ nguyên. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Yếu Lược, cùng cách đã chọn.

<a id="tn_mau_thuong"></a>
### Mẫu Thương (母倉)

Câu hỏi: Ngày Mẫu Thương theo mùa là những chi nào?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (母倉)`

**Cách A (KHK chọn): Xuân Hợi Tý, hạ Dần Mão, thu Thìn Tuất Sửu Mùi, đông Thân Dậu.** 4 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰春亥子夏寅卯秋辰戌丑未冬申酉土王後巳午」
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「母倉吉日春亥子，夏寅卯，秋辰戊醜未，冬申酉。土王用事後巳午日。」 Bản chép viết 戊 thay 戌, 醜 thay 丑.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「厯例曰春亥子夏寅卯秋辰戌丑未冬申酉土王後己午」
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「亥子寅卯辰戌丑未申酉」 Hàng 母倉, bốn cột xuân, hạ, thu, đông; sau tiết thổ vượng dùng ngày 巳, 午.

**Kết luận (giữ nguyên).** Các sách chép cùng một bảng. Cả ba còn thêm ngày Tỵ, Ngọ sau khi Thổ vượng (mười tám ngày cuối mỗi mùa); phần này engine của KHK ghi là tính theo ngữ cảnh. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Yếu Lược, cùng cách đã chọn.

<a id="tn_cuu_kham"></a>
### Cửu Khảm, Cửu Tiêu (九坎, 九焦)

Câu hỏi: Cửu Khảm và Cửu Tiêu ở chi nào trong từng tháng?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (九坎, 九焦)`

**Cách A (KHK chọn): Tháng Giêng tới tháng Chạp lần lượt Thìn, Sửu, Tuất, Mùi, Mão, Tý, Dậu, Ngọ, Dần, Hợi, Thân, Tỵ.** 5 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「九坎者正月在辰逆行四季五月在卯逆行四仲九月在寅逆行四孟」
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷4`: 「正月在辰逆行四季五月在卯逆行四仲九月在寅逆行四孟」 Câu này chép ở cả mục 九坎 và mục 九焦.
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「辰丑戌未卯子酉午寅亥申巳」 Hàng 九空; hai hàng 九焦 và 九坎 ghi 九空同 (giống Cửu Không).
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「辰丑戌未卯子酉午寅亥申巳」 Hàng 九焦, chua thêm 九坎.
- Ngọc Đường Thông Thư (玉堂通書), trang `archive.org/20260504_20260504_0158, tờ 226`: 「辰丑戌未卯子酉午寅亥申巳」 Chép tay từ ảnh. Hàng 焦坎 của bảng ngày kỵ cày cấy, tháng Giêng tới tháng Chạp.

**Kết luận (đổi phép tính).** Bốn sách chép cùng một bảng. Bảng cũ của KHK (辰子申未卯亥戌午寅丑酉巳) lệch ở các tháng Hai, Ba, Sáu, Bảy, Mười, Mười Một mà không sách nào chép như vậy, nên đã sửa ngày 22/12/2026. Ảnh hưởng các việc 鼓鑄, 補垣塞穴, 取魚, 乘船渡水, 栽種.

<a id="tn_thien_hoa"></a>
### Thiên Hỏa (天火)

Câu hỏi: Thiên Hỏa từ tháng Giêng ở Tý rồi đi thuận hay đi nghịch?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (天火)`

**Cách A (KHK chọn): Đi nghịch. Bốn tháng một vòng Tý, Dậu, Ngọ, Mão, trùng với Tai Sát.** 3 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷06`: 「是故天火亦應逆行四仲」 Sách dẫn câu cũ 天火者正月在子順行四仲 rồi bác, gộp Thiên Hỏa vào Tai Sát; quyển 10 xếp 天火 dưới 災煞, kiêng 苫葢.
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「天火子酉午卯子酉午卯子酉午卯」 Hàng 月災殺 của cùng bảng cũng chua 天火.
- Tưu Cát Bảo Kính Đồ (諏吉寶鏡圖), trang `archive.org/20260504_20260504_0354, tờ 8`: 「災煞 天火」 Chép tay từ ảnh. Ô tháng Giêng của ngày 甲子. Xét cả 60 ngày trong 12 tháng, 59 trên 60 ngày Thiên Hỏa trùng cách A.

**Cách B: Đi thuận. Bốn tháng một vòng Tý, Mão, Ngọ, Dậu.** 2 sách.

- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷4`: 「天火者正月在子順行四仲」
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「天獄同。忌造盖屋，作竈，裁衣。」 Hàng 天火; hàng 天獄 chép 子卯午酉 cho mỗi bốn tháng.

**Cách C: Bốn tháng một vòng Tý, Ngọ, Mão, Dậu.** 1 sách.

- Ngọc Đường Thông Thư (玉堂通書), trang `archive.org/20260504_20260504_0158, tờ 226`: 「子午卯酉子午卯酉子午卯酉」 Chép tay từ ảnh. Hàng 天火狼藉 của bảng ngày kỵ cày cấy.

**Kết luận (quyết bằng suy luận, đổi phép tính).** Hai sách mỗi bên. KHK lấy phép nên kiêng của Hiệp Kỷ Biện Phương Thư, mà sách này bàn riêng việc thuận nghịch rồi kết luận đi nghịch, nên bảng phải theo kết luận đó. Tinh Lịch Khảo Nguyên là sách soạn trước, được Hiệp Kỷ dẫn lại và sửa. Bảng cũ của KHK theo cách B, đã sửa ngày 22/12/2026. Chỉ ảnh hưởng việc 苫蓋 (lợp mái). Bổ sung 22/12/2026 (chín bộ sách ảnh): 諏吉寶鏡圖 theo cách A, 玉堂通書 chép một thứ tự thứ ba, chưa thấy sách khác có.

<a id="tn_trung_nhat"></a>
### Trùng nhật (重日)

Câu hỏi: Trùng nhật là riêng ngày Kỷ Hợi hay mọi ngày Tỵ và ngày Hợi?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (重日)`

**Cách A (KHK chọn): Mọi ngày chi Tỵ và chi Hợi, mười ngày trong vòng sáu mươi.** 3 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰重日者己亥二日也」 Chữ 己 là 巳 chép lẫn: sách viết 二日 (hai ngày), câu sau của 曹震圭 giải riêng 亥 là cực âm, 巳 là cực dương.
- Ngọc Đường Thông Thư (玉堂通書), trang `archive.org/20260504_20260504_0158, tờ 107`: 「重日卽巳亥日」 Chép tay từ ảnh. Chú dưới bảng ngày tốt lập trại.
- Tưu Cát Bảo Kính Đồ (諏吉寶鏡圖), trang `archive.org/20260504_20260504_0354, tờ 18`: 「重日」 Chép tay từ ảnh. Ô tháng Giêng của ngày 己巳. Mười ngày Tỵ, Hợi đều ghi 重日 ở đủ mười hai tháng (120 trên 120 ô), các ngày khác không ghi.

**Kết luận (đổi phép tính).** Ba sách cùng một cách. Trước 22/12/2026 KHK lấy hai chữ 己亥 của bản chép Tứ Khố làm một ngày can chi nên chỉ có ngày Kỷ Hợi. Chủ dự án duyệt sửa theo sách ngày 22/12/2026.

<a id="tn_phuc_nhat"></a>
### Phục nhật (復日)

Câu hỏi: Mỗi tháng có một hay hai can là Phục nhật?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (復日)`

**Cách A (KHK chọn): Hai can mỗi tháng: tháng 1 và 7 Giáp Canh, 2 và 8 Ất Tân, 4 và 10 Bính Nhâm, 5 và 11 Đinh Quý, 3, 6, 9, 12 Mậu Kỷ.** 1 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「歴例曰復日者正七月甲庚二八月乙辛四十月丙壬」

**Cách B: Một can mỗi tháng: tháng 1 Giáp, 2 Ất, 4 Bính, 5 Đinh, 7 Canh, 8 Tân, 10 Nhâm, 11 Quý; bốn tháng cuối mùa ở Mậu hoặc Kỷ.** 2 sách.

- Ngũ Yếu Kỳ Thư (五要奇書), trang `archive.org/20260506_20260506_1047, tờ 282`: 「正月甲二月乙四月丙五月丁七月庚八月辛十月壬十一月癸三六九十二月己 皆名復日」 Chép tay từ ảnh. Tập 陽明按索圖.
- Tưu Cát Bảo Kính Đồ (諏吉寶鏡圖), trang `archive.org/20260504_20260504_0354, tờ 8`: 「復日」 Chép tay từ ảnh. Ô tháng Giêng của ngày 甲子. Cả sách mỗi tháng ghi một can; tháng 3 và 9 ở Mậu, 6 và 12 ở Kỷ.

**Kết luận (quyết bằng suy luận, giữ nguyên).** Hai sách theo cách B, một sách theo cách A. KHK giữ cách A vì phép nên kiêng đang dùng là của Hiệp Kỷ Biện Phương Thư, và mọi ngày của cách B đều nằm trong cách A nên không bỏ sót ngày nào. Cách B ghi lại làm dị bản.

<a id="tn_tam_sat"></a>
### Tam Sát (三煞)

Câu hỏi: Tam Sát theo tam hợp nằm ở ba chi nào?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (劫煞, 災煞, 月煞 theo tháng); chưa có Tam Sát theo năm`

**Cách A (KHK chọn): 申子辰 sát ở 巳午未; 寅午戌 ở 亥子丑; 巳酉丑 ở 寅卯辰; 亥卯未 ở 申酉戌 (Kiếp Sát, Tai Sát, Tuế Sát).** 5 sách.

- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「申子辰：煞在南方巳午未，修西房大利，東房次吉。」 Bảng đủ 4 nhóm tam hợp (寅午戌 北 亥子醜
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷03`: 「如申子辰合水局水旺於北方南方其衝也故三煞在南方巳午未餘倣此」 Bản chính sử khảo thuyết 'xung vượng' (cách giải khác nhưng cùng vị trí).
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「如申子辰合水局水旺於北方南方其衝也故三殺在南方己午未餘倣此」 Nguồn gốc của đoạn trong 協紀
- Thần Phong Thông Khảo (神峰通考), trang `神峰通考`: 「如申子辰年生见巳字，寅午戌年生见亥字，亥卯未年生见申字，巳酉丑年生见寅字」 Dùng cho mệnh (năm sinh), chỉ riêng 劫杀: 申子辰 巳, 寅午戌 亥, 亥卯未 申, 巳酉丑 寅 - khớp 巳 đầu của 巳午未.
- Ngũ Yếu Kỳ Thư (五要奇書), trang `archive.org/20260506_20260506_1047, tờ 279`: 「申子辰殺在南方巳午未 巳酉丑殺在東寅卯辰 寅午戌殺在北亥子丑 亥卯未煞在西申酉戌」 Chép tay từ ảnh. Tập 陽明按索圖, mục 歲三殺例.

**Kết luận (giữ nguyên).** Đối chiếu trên kho local ngày 2026-11-26: ba sách độc lập cùng một bảng (Hiệp Kỷ chép lại Tinh Lịch Khảo Nguyên nên không tính riêng). Bảng theo tháng của KHK khớp; KHK chưa có Tam Sát theo năm.

<a id="tn_hoang_dao"></a>
### Hoàng đạo, hắc đạo (黃道黑道)

Câu hỏi: Thanh Long khởi ở giờ nào theo chi ngày, và thứ tự mười hai thần?

Chỗ tính trong KHK: `rust/crates/khk-web/src/ghep/xem_ngay.rs (HOANG_DAO_SEQ, hoang_dao)`

**Cách A (KHK chọn): Thứ tự 青龍 明堂 天刑 朱雀 金匱 天德 白虎 玉堂 天牢 玄武 司命 勾陳; 寅申 khởi 子, 卯酉 khởi 寅, 辰戌 khởi 辰, 巳亥 khởi 午, 子午 khởi 申, 丑未 khởi 戌.** 5 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷07`: 「考原曰黄黒二道者黄道六黑道六共十有二以配十有二辰一青龍二明堂三天刑四朱雀五金匱六天德七白虎八玉堂九天牢十元武十一司命十二勾陳其法則寅申青龍起子卯酉起寅辰戌起辰巳亥起午子午起申丑未起戌順行十二辰」 Thứ tự 12 thần + điểm khởi theo chi ngày (cho giờ).
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷5`: 「寅申青龍起子卯酉起寅辰戌起辰巳亥起午子午起申丑未起戌順行十二辰」 Nguồn gốc của đoạn 協紀
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「寅申須加子，卯酉卻居寅，辰戌龍位上，巳亥午上存，子午臨申他，醜未戌相尋。」 Cùng bảng khởi giờ theo chi ngày
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「靑龍寅ㆍ申起子，卯ㆍ酉起寅，辰ㆍ戌起辰，己ㆍ亥起午，子ㆍ午起申，丑ㆍ未起戌。」 Thứ tự mười hai thần ở cùng mục: 靑龍 明堂 天刑 朱雀 金櫃 大德 白虎 玉堂 天牢 玄武 司命 句陳 (大德 chép thay 天德).
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「靑龍黃道子寅辰午申戌子寅辰午申戌」 Hàng 靑龍黃道 theo tháng Giêng tới tháng Chạp; các hàng 明堂, 金匱, 天德黃道 kế dưới cũng khớp.

**Kết luận (giữ nguyên).** Đối chiếu trên kho local ngày 2026-11-26: hai nguồn độc lập cùng một bảng (Hiệp Kỷ chép lại Tinh Lịch Khảo Nguyên). Bảng KHK khớp; KHK ghi tên 寶光 ở chỗ sách ghi 天德. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, Tuyển Trạch Yếu Lược, cùng cách đã chọn.

<a id="tn_nguyet_yem"></a>
### Nguyệt Yếm (月厭)

Câu hỏi: Nguyệt Yếm của mười hai tháng ở chi nào?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (月厭 theo từng tháng)`

**Cách A (KHK chọn): 月厭 tháng 1 tại 戌, đi nghịch 12 chi (1戌 2酉 3申 4未 5午 6巳 7辰 8卯 9寅 10丑 11子 12亥); 厭對 = chi đối xung (tháng 1 tại 辰, đi nghịch).** 5 sách.

- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷4`: 「月厭者正月在戌逆行十二辰」 Dẫn 厯例 (和 天寶厯)
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷04`: 「月厭為隂謂之隂建正月起戌逆行十二辰」 Chép lại 考原/天寶厯, không tính độc lập
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「如正月，月厭在戌，厭對在辰，逆行十二辰」 Có bảng 12 tháng đủ (正月戌/厭對辰 ...
- Tam Mệnh Thông Hội (三命通會), trang `三命通會/卷三`: 「有月厌，正月戊，二月酉，三月申，四月未，五月午，六月巳，七月辰，八月卯，九月寅，十月丑，十一月子，十二月亥。」 Giản thể 厌
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「月厭戌酉申未午巳辰卯寅丑子亥」

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 4 sách độc lập theo cách chọn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: cao. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Yếu Lược, cùng cách đã chọn.

<a id="tn_nguyet_an"></a>
### Nguyệt Ân, Tứ Tướng, Thời Đức (月恩, 四相, 時德)

Câu hỏi: Nguyệt Ân theo tháng, Tứ Tướng và Thời Đức theo mùa ở can chi nào?

Chỗ tính trong KHK: `rust/crates/khk-trach-nhat/data/xjbf.json (月恩, 四相, 時徳)`

**Cách A (KHK chọn): 月恩 theo tháng 1..12 = 丙 丁 庚 己 戊 辛 壬 癸 庚 乙 甲 辛 (thiên can do chi tháng kiến sinh ra, dương sinh dương, âm sinh âm); 四相 xuân 丙丁, hạ 戊己, thu 壬癸, đông 甲乙; 時德 xuân 午, hạ 辰, thu 子, đông 寅.** 4 sách.

- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷3`: 「月恩者正月丙二月丁三月庚四月己五月戊六月辛七月壬八月癸九月庚十月乙十一月甲十二月辛」 dẫn 厯例
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷05`: 「月恩者正月丙二月丁三月庚四月巳五月戊六月辛七月壬八月癸九月庚十月乙十一月甲十二月辛」 chép lại 厯例 như 星厯考原
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「月恩丙丁庚己戊辛壬癸庚乙甲辛」 Hàng 月恩 của bảng tháng.
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/上`: 「丙丁庚己戊辛壬癸庚乙甲辛」 Hàng 月恩 của bảng 日吉; hàng 四相 (丙丁, 戊己, 壬癸, 甲乙) và 時德 (午, 辰, 子, 寅) cùng bảng cũng khớp.

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 1 sách độc lập theo cách chọn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: vua. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, Tuyển Trạch Yếu Lược, cùng cách đã chọn.

## Kỳ Môn

<a id="km_cuc_tiet_khi"></a>
### Số cục theo tiết khí (陰陽遁局)

Câu hỏi: Mỗi tiết khí dùng ba cục nào cho thượng, trung, hạ nguyên?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/ky_mon.rs (JU_TABLE)`

**Cách A (KHK chọn): Đông chí và Kinh trập 1 7 4, Tiểu hàn 2 8 5, Đại hàn và Xuân phân 3 9 6, Lập xuân 8 5 2 ... Hạ chí và Bạch lộ 9 3 6, Tiểu thử 8 2 5 ... Đại tuyết 4 7 1.** 4 sách.

- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷九`: 「坎冬至一七四小寒二八五大寒三九六」 Sách binh thư đời Đường, bảng đủ hai mươi bốn tiết xếp theo tám cung. Bản chép viết 驚螫, 霜隆.
- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「冬至惊蜇一七四，夏至白露九三六，小寒二八五相随，小暑八二五之间。大寒春分三九六，大暑秋分七一四，芒种六三九是仪，立秋二五八循环。谷雨小满五二八，霜降小雪五八二，立春八五二相宜，大雪四七一相关。清明立夏四一七，处暑排来一四七，雨水九六三为奇，立冬寒露六九三。」 Bài 阴阳二遁顺逆起例, đủ hai mươi bốn tiết.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「冬至驚蟄一七四小寒二八五為次大寒春分三九六立春八五二為局雨水九六三無失清明立夏四一七穀雨小滿五二八芒種六三九為法」 陽遁歌; 隂遁歌 chép tiếp ngay sau.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 260`: 「冬至驚蟄一七四」 Chép tay từ ảnh. Mục 十八局分屬總訣, đủ 24 tiết khí.

**Kết luận (giữ nguyên).** Ba sách cách nhau cả nghìn năm (Đường, Minh, Thanh) chép cùng một bảng, trùng cả hai mươi bốn tiết với bảng KHK đang dùng (test so từng ô). KHK giữ nguyên. Cách xử lý khi tiết khí và ngày đầu nguyên lệch nhau (siêu thần, tiếp khí, đặt nhuận) các sách nói khác nhau, chưa đưa vào bảng này. Bổ sung 30/12/2026: thêm phiếu của sách la bàn 羅經頂門針, cùng bảng.

Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên chưa tính phiếu): 易學象數論/遁甲發凡.

<a id="km_luc_nghi_kich_hinh"></a>
### Lục nghi kích hình (六儀擊刑)

Câu hỏi: Sáu nghi tới cung nào thì gọi là kích hình?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/ky_mon.rs (liuyi_jixing)`

**Cách A (KHK chọn): 甲子 (戊) tới cung 3, 甲戌 (己) cung 2, 甲申 (庚) cung 8, 甲午 (辛) cung 9, 甲辰 (壬) cung 4, 甲寅 (癸) cung 4.** 5 sách.

- Độn Giáp Diễn Nghĩa (遁甲演義), trang `遁甲演義 (四庫全書本)/卷2`: 「六甲地支相刑與自刑也如甲子見邜甲戌見未甲申見寅甲寅見巳為相刑甲辰見甲辰甲午見甲午為自刑」 Lời giải của chính sách, theo địa chi
- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「甲子到三宫，甲戌到二宫，甲寅到四宫，甲申到八宫，甲辰到四宫，甲午到九宫，皆为击刑。」 Bản giản thể.
- Yên Ba Điếu Tẩu Ca (煙波釣叟歌), trang `煙波釣叟歌`: 「六儀擊刑何太凶，甲子值符愁向東。戌刑未上申刑虎，寅巳辰辰午刑午。」 Ca quyết theo địa chi: 子 sang đông (卯, cung 3), 戌 gặp 未, 申 gặp 寅 (虎), 寅 gặp 巳, 辰 gặp 辰, 午 gặp 午.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「六儀擊刑何太凶甲子直符愁向東戌刑在未申刑虎寅己辰辰午刑午」 Chép bài ca, không tính phiếu riêng.
- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷九`: 「假令陽遁甲子，天蓬爲直符，加卯時爲擊刑，謂子卯刑，故也。」 Chỉ nêu một ví dụ 甲子 gặp 卯 rồi liệt kê tam hình (辰午酉亥四位自刑)

**Kết luận (thêm mới vào phép tính).** Đối chiếu trên kho local ngày 2026-11-26: sáu sách độc lập cùng một bảng; một bản trong Cổ Kim Đồ Thư Tập Thành chép 甲辰 tới cung 3, có lẽ nhầm chữ 三 với 四. KHK đã thêm điểm này vào phần Kỳ Môn, chỉ gọi tên cách khi can nghi đang làm trực phù rơi đúng cung, không phán tốt xấu.

<a id="km_bat_than"></a>
### Tên tám thần (八神)

Câu hỏi: Vị thứ năm và thứ sáu của tám thần gọi là 白虎 玄武 hay 勾陳 朱雀?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/ky_mon.rs (SPIRITS, plates)`

**Cách A (KHK chọn): 直符 螣蛇 太陰 六合 白虎 玄武 九地 九天, dương độn thuận, âm độn nghịch.** 3 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「直符螣蛇太隂六合白虎元武九地九天八神陽順隂逆以次推排」 Chính văn theo A
- Độn Giáp Diễn Nghĩa (遁甲演義), trang `遁甲演義 (四庫全書本)/卷3`: 「直符　螣蛇　太隂　六合　白虎　𤣥武　九地九天　陽遁直符宫所到之宫加活局直符順布宫星隂遁直符宫所到之宫加活局直符逆布星宫」 Dãy A, dương thuận âm nghịch
- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「白虎会休门，主天时有雨，一日即晴。」 Giản thể.

**Cách B: 直符 螣蛇 太陰 六合 勾陳 朱雀 九地 九天 (八詐門).** 2 sách.

- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「八神：一值符、二腾蛇、三太阴、四六合、五勾陈、六朱雀、七九地、八九天，此谓阳遁也。」 Giản thể.
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「一説白虎作勾陳元武作朱雀」 Chỉ là chú 一説 của sách theo A: xác nhận dị bản B có trước 1741 và đối ứng 白虎=勾陳, 玄武=朱雀.

**Kết luận (quyết bằng suy luận, giữ phép tính, thêm ghi chú trong kết quả).** Đối chiếu trên kho local ngày 2026-11-26: thứ tự, chiều thuận nghịch và bốn thần gốc khớp ở mọi sách; chỉ khác tên ở vị năm và sáu. Hiệp Kỷ quyển 35 và Độn Giáp Diễn Nghĩa quyển 3 chép 白虎 玄武; Kỳ Môn Độn Giáp Thống Tông (phần định nghĩa) chép 勾陳 朱雀, và Hiệp Kỷ ghi cách ấy là 一説. Hai bên sát nhau nên chọn bằng suy luận: KHK giữ 白虎 玄武 theo hai sách Tứ Khố và ghi 勾陳 朱雀 là dị danh.

<a id="km_trung_ngu"></a>
### Cung giữa gửi ở đâu (中五寄宮)

Câu hỏi: Cung 5 và sao Thiên Cầm gửi ở Khôn 2 hay có lúc gửi Cấn 8?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/ky_mon.rs (lodge, RING)`

**Cách A (KHK chọn): Cung 5 và Thiên Cầm luôn gửi Khôn 2, dương độn hay âm độn đều vậy.** 4 sách.

- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「甲辰在中宫，寄于坤二，天禽为符，死门为使」 giản thể
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「如陽遁一局甲子戊起坎一甲戌己在坤二甲申庚在震三甲午辛在巽四甲辰壬在中五寄坤」 陽遁
- Độn Giáp Diễn Nghĩa (遁甲演義), trang `遁甲演義 (四庫全書本)/卷2`: 「此時六庚在五宫寄二宫以直符天沖加時干」 陽遁三局
- Thái Ất Bí Thư (太乙秘書), trang `太乙秘書`: 「在五宫，旺于四季，五寄二宫也」 Thái Ất, không phải Độn Giáp

**Kết luận (giữ nguyên).** Đối chiếu trên kho local ngày 2026-11-26: bốn sách Độn Giáp độc lập cùng chép gửi Khôn 2; không sách nào chép dương độn gửi Cấn. Các câu gửi Cấn tìm thấy nói về việc khác (mệnh cung nam nữ, can Mậu Kỷ trong 陰陽不將). KHK khớp.

<a id="km_cuu_tinh_bat_mon"></a>
### Cung gốc của chín sao, tám cửa (九星, 八門)

Câu hỏi: Chín sao và tám cửa vốn ở cung nào?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/ky_mon.rs (star_of, door_of)`

**Cách A (KHK chọn): Sao: 蓬1 芮2 沖3 輔4 禽5(寄2) 心6 柱7 任8 英9. Cửa: 休1 死2 傷3 杜4 開6 驚7 生8 景9 (theo Hậu thiên: Khảm1 Khôn2 Chấn3 Tốn4 Càn6 Đoài7 Cấn8 Ly9).** 7 sách.

- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「一逢坎上一坎休，芮死还排第二流，更有冲伤居震位，巽逢杜辅数为头。」 Sách giản thể.
- Độn Giáp Diễn Nghĩa (遁甲演義), trang `遁甲演義 (四庫全書本)/卷1`: 「甲子在坎天蓬為直符休門為直使」 Thiên Bồng và Hưu cùng ở Khảm.
- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷九`: 「天蓬水常主一，天芮土常主二，天冲木常主三，天輔木常主四，天禽土常主五，天心金常主六，天柱土常主七，天任土常主八，天英火常主九。」
- Ngũ Hành Đại Nghĩa (五行大義), trang `五行大義/5`: 「天逢在坎。一名子經。木神。在斗居破軍星。天內在坤。」 Chỉ nói sao.
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/5`: 「坎是休门，艮是生门、震是伤门、巽是杜门、离是景门、坤是死门、兑是惊门、干是开门」 Sách giản thể, chỉ nói cửa
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「以休門為一白死門為二黑傷門為三碧杜門為四綠中宫為五黃開門為六白驚門為七赤生門為八白景門為九紫」 Dẫn 黃帝遯甲經
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷08`: 「以休門為一白死門為二黑傷門為三碧杜門為四緑中宫為五黄開門為六白驚門為七赤生門為八白景門為九紫」 Chép lại 御定星厯考原 (cùng 黃帝遯甲經): không tính phiếu độc lập.

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 7 sách độc lập theo cách chọn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: cao.

<a id="km_sieu_than"></a>
### Siêu thần, tiếp khí, đặt nhuận (超神接氣置閏)

Câu hỏi: Định cục theo phù đầu có siêu thần, tiếp khí, đặt nhuận, hay chỉ theo tiết đang hành (sách bổ)?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/ky_mon_cuc.rs (block_for, ZHIRUN_MIN_DAYS); mặc định siêu tiếp, sách bổ là dị bản`

**Cách A (KHK chọn): 超神接氣置閏: phù đầu thượng nguyên (甲子 己卯 甲午 己酉) tới trước tiết thì dùng ngay tiết sắp tới (超); trùng ngày là 正授; tới sau tiết là 接; siêu không quá khoảng 10 ngày, tiếp không quá 5; chỉ đặt nhuận (lặp lại ba nguyên của tiết) ở 芒種 và 大雪 khi siêu từ 9 ngày trở lên (sách ghi 9, 10, 11 ngày).** 5 sách.

- Độn Giáp Diễn Nghĩa (遁甲演義), trang `遁甲演義 (四庫全書本)/卷1`: 「節未至而日辰符頭先到則以符頭為主而超用未來之節氣此之謂超」 Siêu: phù đầu tới trước tiết thì dùng luôn tiết sắp tới
- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「自己卯至庚寅已超十二日，是过旬也」 Cùng ví dụ 庚寅大雪 với 遁甲演義
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「如今年甲子日冬至用冬至上元是為正授正之云者符首與節同日也」 正授
- Yên Ba Điếu Tẩu Ca (煙波釣叟歌), trang `煙波釣叟歌`: 「五日都來接一元，接氣超神為準則」 Chỉ nêu tên phép, không nêu ngưỡng
- Dịch Lâm Bổ Di (易林補遺), trang `易林補遺/5`: 「奇门者，所用接气超神为主」 Chỉ nêu tên phép

**Kết luận (đổi phép tính).** Đối chiếu trên kho sách local ngày 2026-11-26 (tra và đọc văn bản gốc): 6 sách độc lập theo cách chọn, trong đó 5 sách có câu trích ở bảng phiếu trên. Ngày 11/12/2026 chủ dự án chọn dựng theo đa số sách: KHK đổi mặc định từ sách bổ (拆補) sang siêu thần, tiếp khí, đặt nhuận, dựng theo 超神接氣置閏訣 và 超接引例 của 遁甲演義 卷一; sách bổ còn là dị bản, in kèm khi ra cục khác. Trong 1968–2060 (giờ Việt Nam) hai phép khác cục ở 10.716 trên 33.969 ngày (31,5%). Ngưỡng đặt nhuận là lựa chọn của KHK: sách viết 超過九日 và đếm cả ngày phù đầu (ví dụ 丙戌年: phù đầu mồng 1, 芒種 mồng 9), nên KHK đặt nhuận khi cách từ 8 ngày lịch; cách đếm 9 hoặc 10 ngày là dị bản (zhirun_min_days), khác bảng ở 2.700 và 5.130 ngày của 1968–2060, trùng hẳn từ 26/06/2019 tới 11/06/2033. Tiết khí của KHK là định khí (JPL), sách thời Minh dùng bình khí. Độ tin: cao về phép, trung bình về ngưỡng.

<a id="km_thu_tu_doc"></a>
### Thứ tự đọc một bàn Kỳ Môn

Câu hỏi: Đọc bàn Kỳ Môn bắt đầu từ ô nào, các ô khác xem lúc nào?

Chỗ tính trong KHK: `skills/khk-tam-thuc/references/reading-order.md; rust/crates/khk-giao-dien/src/tam_thuc.rs`

**Cách A (KHK chọn): Ô Trực phù, Trực sử (hoặc ô đang dùng) trước, rồi mới rà các ô khác.** 2 sách.

- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「先观符使两宫是何格局，有无生克，是否刑墓，然后搜寻其吉凶而详断之」 Lời chú bài phú cuối sách; bản giản thể.
- Yên Ba Điếu Tẩu Ca (煙波釣叟歌), trang `煙波釣叟歌`: 「更合從旁加檢點，餘宮不可有微疵」 Ô đang dùng có cửa tốt gặp kỳ rồi mới soát các ô bên cạnh.

**Kết luận (thêm mới vào phép tính).** Tìm trên zh.wikisource ngày 12/12/2026. Chỉ Thống Tông nói thứ tự thành lời; Yên Ba nói cùng chiều (ô chính trước, ô khác sau). Bảo Giám, Nguyên Linh Kinh nói nội dung từng bước và không trái thứ tự này. Không sách nào nói ngược. KHK thêm thẻ Đọc theo thứ tự nào và phần chỉ từng ô cho bàn Kỳ Môn.

<a id="km_minh_la_can_nao"></a>
### Người hỏi ứng với can nào

Câu hỏi: Khi xem việc theo giờ lập bàn, người hỏi (mình) là can giờ hay can ngày?

Chỗ tính trong KHK: `skills/khk-tam-thuc/references/reading-order.md (bước 1); rust/crates/khk-giao-dien/src/tam_thuc.rs`

**Cách A (KHK chọn): Can giờ trên thiên bàn, tức ô Trực phù.** 2 sách.

- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗), trang `奇門遁甲統宗`: 「以正时推占，则以局内天上时干为主」 Cùng sách: 「正时推占重时位，符为我兮使为配」.
- Kỳ Môn Độn Giáp Nguyên Linh Kinh (奇門遁甲元靈經), trang `奇門遁甲元靈經`: 「以时干为本身」 Bài tránh binh, giặc, kiện; các bài khác cũng ghi 时干为自己, 以时干为主.

**Cách B: Can ngày.** 1 sách.

- Kỳ Môn Độn Giáp Nguyên Linh Kinh (奇門遁甲元靈經), trang `奇門遁甲元靈經`: 「以日干为主，日干长生为处家」 Một số bài của cùng sách (xem chỗ ở, thi cử).

**Kết luận (quyết bằng suy luận, thêm mới vào phép tính).** Nguyên Linh Kinh chép cả hai cách tùy bài, nên phiếu không phân định rõ. Trong sách ấy, số bài lấy can giờ nhiều hơn số bài lấy can ngày; Thống Tông chỉ lấy can giờ; Yên Ba dặn Trực phù luôn đi tới can giờ (值符常遣加時干), nên ô Trực phù và ô can giờ là một. KHK theo can giờ.

<a id="km_ky_mon_hoi_hop"></a>
### Cửa và ba kỳ cùng ô

Câu hỏi: Trong ô của việc, cửa và kỳ cái nào nặng hơn?

Chỗ tính trong KHK: `rust/crates/khk-giao-dien/src/tam_thuc.rs`

**Cách A (KHK chọn): Cửa tốt gặp kỳ là tốt nhất; có cửa không kỳ vẫn dùng; có kỳ không cửa thì chọn giờ khác.** 2 sách.

- Kỳ Môn Bảo Giám (奇門寶鑑), trang `奇门宝鉴御定`: 「选择以奇门会合为上吉。若有门无奇犹为可用，有奇无门则当另择矣」 Phần 凡例; bản giản thể.
- Yên Ba Điếu Tẩu Ca (煙波釣叟歌), trang `煙波釣叟歌`: 「吉門偶合爾三奇，萬事開三萬事宜」 Chỉ nói vế cửa tốt gặp kỳ là tốt nhất.

**Kết luận (thêm mới vào phép tính).** Tìm trên zh.wikisource ngày 12/12/2026. Hai sách cùng chiều, Bảo Giám nói rõ cửa nặng hơn kỳ. Yên Ba thêm: sao dữ dù gặp kỳ và cửa vẫn không dùng (假令凶宿得奇門，萬事皆凶不堪使). KHK chưa chấm điểm, chỉ đưa vào hướng dẫn đọc.

## Lục Nhâm

<a id="ln_thiep_hai"></a>
### Phép thiệp hại (涉害)

Câu hỏi: Khi nhiều khắc cùng hợp hoặc cùng không hợp âm dương với can ngày, lấy thần nào làm sơ truyền?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/luc_nham.rs (lap_khoa)`

**Cách A (KHK chọn): Lấy thần bị khắc nhiều nhất trên đường về bản cung; bằng nhau mới xét mạnh, trọng.** 5 sách.

- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全/1`: 「路逢多克为用取。孟深仲浅季当休，复等柔辰刚日宜」 Quyển 7 nói rõ hơn: 「不论孟仲季比用，止取涉度害克位之最深者」. Riêng lá số 庚辰日午时辰将 ở quyển 9 lại khớp cách B.
- Hoàng Đế Kim Quỹ Ngọc Hành Kinh (黃帝金匱玉衡經), trang `黃帝金匱玉衡經`: 「以其始入涉害深者為用」 Kinh thứ tư; ví dụ xét thần bắt đầu vào cung khắc mình nên hại sâu.
- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷十`: 「涉害深者爲用」 Sâu bằng nhau thì xét can trước, chi sau.
- Hổ Kiềm Kinh (虎鈐經), trang `虎鈐經/卷十二`: 「自有涉害俱深以先見者為用」 Câu trước nói lấy chỗ hại sâu.
- Đại Lục Nhâm Loại Tập (大六壬類集), trang `欽定古今圖書集成/博物彙編/藝術典/第717卷`: 「以涉害深者為用」 Ví dụ 甲辰日卯時亥時占 đếm từng lần bị khắc: 戌 bốn lần, 子 năm lần, lấy 子.

**Cách B: Lấy thần đứng trên cung mạnh trước, rồi tới trọng, không đếm số lần bị khắc.** 3 sách.

- Lục Nhâm Chỉ Nam (六壬指南), trang `六壬指南/1`: 「先以寅申巳亥上乘之神为用，则涉之深而建名曰见机」
- Đại Lục Nhâm Bí Bản (大六壬秘本), trang `archive.org/20260504_20260504_1247, tờ 92`: 「凡課俱比俱不比 先取四孟為用神 名見机卦」 Chép tay từ ảnh. Tờ 200 cũng xét nông sâu theo 孟仲季.
- Ngự Định Lục Nhâm Trực Chỉ (御定六壬直指), trang `archive.org/20260504_20260504_1528, tờ 28`: 「以寅申巳亥孟神用爲見機格」 Chép tay từ ảnh. Chữ nhỏ dưới mục 涉害課. Tờ 13 chép ca 「涉害最深爲用神」 nhưng chú rằng có Mạnh thì dùng Mạnh, chỉ so số khắc giữa Trọng và Quý. Trong 17 khóa hai cách khác nhau, lá số in theo cách B ở 15 khóa.

**Kết luận (thêm mới vào phép tính).** Năm sách lấy độ sâu, một sách lấy mạnh trọng trước. Bộ mẫu du-lieu/tri-thuc/luc_nham/bo_mau.json tính theo cách A. Hai cách chỉ khác nhau ở 17 trong 720 khóa; 17 khóa đó ghi thêm kết quả của cách B ở trường di_ban. Bổ sung 22/12/2026 (chín bộ sách ảnh): thêm 大六壬秘本 và 御定六壬直指 theo cách B, thành năm sách theo A, ba sách theo B; cách A vẫn nhiều nhất. So tam truyền 720 khóa của 御定六壬直指 với KHK: 699 khóa trùng, 21 khóa khác (15 khóa do phép thiệp hại, 6 khóa lẻ), ghi ở du-lieu/tri-thuc/luc_nham/truc_chi.json.

<a id="ln_quy_nhan"></a>
### Quý nhân ngày và đêm trong Lục Nhâm

Câu hỏi: Can Canh lấy quý nhân nào, và quý nhân nào dùng cho ban ngày?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/luc_nham.rs (thien_tuong)`

**Cách A (KHK chọn): Canh theo Giáp Mậu; ban ngày Giáp Mậu Canh dùng Sửu, ban đêm dùng Mùi.** 4 sách.

- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全/4`: 「甲戊庚牛羊」 Chữ nhỏ ghi 丑未: chữ trước là ngày, chữ sau là đêm; thiên tướng của các lá số quyển 7 đến 10 khớp thứ tự này.
- Nhâm Học Tỏa Ký (壬學瑣記), trang `壬学琐记`: 「甲戊庚日旦大吉，夕小吉；乙己昼神后，夜传送」 Dẫn 六壬元女經.
- Hoàng Đế Thụ Tam Tử Huyền Nữ Kinh (黃帝授三子玄女經), trang `黃帝授三子玄女經`: 「庚旦大吉，夕小吉」 Câu đầy đủ là 甲戊庚; bản chép ngắt câu sau chữ 戊.
- Tam Thế Tướng (三世相), trang `archive.org/20260506_20260506_1143, tờ 27`: 「庚丑未 辛午寅」 Chép tay từ ảnh. Bảng 玉堂; lời chú nói chữ ghi trước là quý nhân ngày. Sách mệnh, không phải sách Lục Nhâm.

**Cách B: Canh theo Tân; ban ngày dùng Ngọ, ban đêm dùng Dần.** 1 sách.

- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷十`: 「庚辛之日，旦理勝光，暮理功曹」

**Cách C: Canh theo Mậu nhưng Giáp ban ngày dùng Mùi, ban đêm dùng Sửu.** 3 sách.

- Đại Lục Nhâm Loại Tập (大六壬類集), trang `欽定古今圖書集成/博物彙編/藝術典/第717卷`: 「甲貴未丑詳，乙貴申子是」 Sách nói chữ trước là quý nhân ngày; Bính, Nhâm, Ất, Tân cũng đảo ngày đêm so với cách A.
- Ngự Định Lục Nhâm Trực Chỉ (御定六壬直指), trang `archive.org/20260504_20260504_1528, tờ 17`: 「陽貴：庚戊見牛甲在羊。乙猴己鼠丙鷄方。丁猪癸蛇壬是兎。六辛逢虎貴爲陽。」 Chép tay từ ảnh. Mười can đủ, trùng cách C; quý nhân ban đêm đảo lại.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 269`: 「甲羊戊庚是牛塲」 Chép tay từ ảnh. Mục 補起陰陽貴人訣; sách la bàn, không phải sách Lục Nhâm.

**Kết luận (thêm mới vào phép tính).** Ba sách theo cách A, hai cách kia mỗi cách một sách. 75 lá số trong sách có ghi tam truyền hoặc thiên tướng đã được tính lại, các lá có thiên tướng khớp cách A. Bổ sung 22/12/2026 (chín bộ sách ảnh): cách C có thêm 御定六壬直指, thành hai sách; cách A vẫn nhiều nhất. Bổ sung 30/12/2026: thêm 三世相 cho cách A, 羅經頂門針 cho cách C; nay là bốn sách và ba sách. Hai phiếu mới không phải sách Lục Nhâm, nên chỗ dựa chính vẫn là các lá số đã tính lại.

<a id="ln_thuan_nghich"></a>
### Chiều xếp mười hai thiên tướng

Câu hỏi: Khi nào xếp thuận, khi nào xếp nghịch?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/luc_nham.rs (thien_tuong)`

**Cách A (KHK chọn): Quý nhân đứng trên cung địa bàn Hợi đến Thìn thì xếp thuận, Tỵ đến Tuất thì xếp nghịch.** 4 sách.

- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全/2`: 「顺治谓在天门之前，地戸之后；逆治谓在地户之前，天门之后。」 Thiên môn là Hợi, địa hộ là Tỵ.
- Lục Nhâm Chỉ Nam (六壬指南), trang `六壬指南/1`: 「若居地户之前、天门之后则逆行」
- Đại Lục Nhâm Loại Tập (大六壬類集), trang `欽定古今圖書集成/博物彙編/藝術典/第717卷`: 「自乾亥至震辰為陽順行」
- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷十`: 「天乙在東方、西方，則南方爲前，北方爲後；在南方、北方，則東方爲前，西方爲後」 Nói bằng phương hướng, suy ra cùng một kết quả.

**Kết luận (thêm mới vào phép tính).** Bốn sách cùng một cách.

<a id="ln_nguyet_tuong"></a>
### Ngày đổi nguyệt tướng

Câu hỏi: Nguyệt tướng đổi lúc nào?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/luc_nham.rs (nguyet_tuong)`

**Cách A (KHK chọn): Đổi ở trung khí, khi mặt trời sang cung mới (sau Vũ Thủy dùng Hợi tướng).** 5 sách.

- Lục Nhâm Đại Toàn (六壬大全), trang `六壬大全/2`: 「雨水后日躔娵訾」 Mục 功曹 bản chép in 大雪后, có lẽ là 小雪后 vì mười một mục kia đều ghi trung khí.
- Lục Nhâm Chỉ Nam (六壬指南), trang `六壬指南/1`: 「正月雨水后日躔娵訾之次入亥宫」
- Nhâm Học Tỏa Ký (壬學瑣記), trang `壬学琐记`: 「今时宪书则以定气为主，故太阳即于交中气日时过宫，便换月将」 Giải thích vì sao sách cũ ghi chậm một đến năm ngày: sách cũ dùng bình khí.
- Ngự Định Lục Nhâm Trực Chỉ (御定六壬直指), trang `archive.org/20260504_20260504_1528, tờ 11`: 「總以中氣過宮。一月換一將。故稱月將」 Chép tay từ ảnh.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 198`: 「凡論過宮論中氣而不論節氣」 Chép tay từ ảnh. Ví dụ của sách: Vũ Thủy ngày 20 tháng Giêng thì tới ngày ấy nguyệt tướng mới là 登明 (Hợi).

**Cách B: Đổi theo tháng, tháng Giêng dùng Hợi tướng.** 2 sách.

- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷十`: 「以十二月合神爲月將」
- Hổ Kiềm Kinh (虎鈐經), trang `虎鈐經/卷十二`: 「假令正月占，以正月合神登明為月將」

**Cách C: Đổi sau trung khí vài ngày, theo vị trí mặt trời trong các tú.** 2 sách.

- Đại Lục Nhâm Loại Tập (大六壬類集), trang `欽定古今圖書集成/博物彙編/藝術典/第717卷`: 「雨水後四日零八時」
- Đại Lục Nhâm Bí Bản (大六壬秘本), trang `archive.org/20260504_20260504_1247, tờ 150`: 「雨水前日卯初刻 太陽入衞用登明」 Chép tay từ ảnh. Mục 司天苗達過將法, có đủ mười hai mốc: tháng Giêng sớm một ngày, Đại Hàn đúng ngày, các mốc khác trễ hai đến chín ngày so với trung khí (mốc 小滿 đọc ra 廿 ngày, chưa chắc).

**Kết luận (thêm mới vào phép tính).** Ba sách theo cách A, hai sách theo cách B, một sách theo cách C. Lịch KHK tính tiết khí theo vị trí thật của mặt trời (định khí), đúng trường hợp 壬學瑣記 nói thì đổi ngay ở trung khí. Trang Đại Lục Nhâm đang dùng cách này. Bổ sung 30/12/2026: thêm phiếu của 羅經頂門針 cho cách A, nay có năm sách.

<a id="ln_ngay_dem"></a>
### Ranh ngày và đêm khi chọn quý nhân

Câu hỏi: Giờ nào dùng quý nhân ngày, giờ nào dùng quý nhân đêm?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/luc_nham.rs (mat_troi)`

**Cách A (KHK chọn): Từ lúc mặt trời mọc tới lúc lặn là ngày.** 3 sách.

- Đại Lục Nhâm Loại Tập (大六壬類集), trang `欽定古今圖書集成/博物彙編/藝術典/第717卷`: 「以占時遇日出之時用之」
- Nhâm Học Tỏa Ký (壬學瑣記), trang `壬学琐记`: 「则以太阳出入为准可知矣」 Cùng chỗ chép cách chia cứng: 「或以卯至申时用阳贵，酉至寅时用阴贵」.
- Dương Trạch Đại Thành (陽宅大成), trang `archive.org/20260507_20260507_2304, tờ 1053`: 「從日出卯時某刻爲晝貴當順行從日入酉時某刻爲夜貴當逆行須按節氣分順逆」 Chép tay từ ảnh. Sách chọn ngày, cùng phép quý nhân.

**Cách B: Từ lúc sao lặn tới lúc sao mọc là ngày.** 1 sách.

- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷十`: 「常以星沒爲旦，星出爲暮」

**Cách C: Chia cứng: giờ Mão đến giờ Thân là ngày, giờ Dậu đến giờ Dần là đêm.** 1 sách.

- Ngự Định Lục Nhâm Trực Chỉ (御定六壬直指), trang `archive.org/20260504_20260504_1528, tờ 17`: 「正時自卯至申用晝貴」 Chép tay từ ảnh.

**Kết luận (thêm mới vào phép tính).** Hai sách theo giờ mặt trời mọc và lặn, một sách theo sao. Trang Đại Lục Nhâm đang dùng cách này; giờ Mão và giờ Dậu là hai giờ cần tính mặt trời mọc, lặn theo nơi xem. Bổ sung 22/12/2026 (chín bộ sách ảnh): 御定六壬直指 chia cứng theo giờ; hai cách chỉ khác nhau ở giờ Mão và giờ Dậu.

## Thái Ất

<a id="ta_hanh_cung"></a>
### Thái Ất đi cung (太乙行宮)

Câu hỏi: Thái Ất ở mỗi cung mấy năm, có vào cung giữa không?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/thai_at.rs (year_chart)`

**Cách A (KHK chọn): Mỗi cung ba năm, đi tám cung, không vào cung giữa, hai mươi bốn năm một vòng.** 2 sách.

- Thái Ất Kim Kính Thức Kinh (太乙金鏡式經), trang `太乙金鏡式經 (四庫全書本)/卷01`: 「以太乙小周法二十四除之又不盡以三約之為宫數不滿為入宫以來年數其宫數命起一宫順行八宫不遊中五」
- Thái Ất Bí Thư (太乙秘書), trang `太乙秘書`: 「盖三年一宫，二十七年一周天，但不游中宫，寄在七宫，故二十四年一周天耳。」 Sách này bỏ bội số 288 trước khi chia 24, Kim Kính bỏ 360 rồi 72; cả ba số đều chia hết cho 24 nên ra cùng cung.

**Kết luận (giữ nguyên).** Hai sách chép cùng phép. KHK giữ nguyên.

<a id="ta_tich_nien"></a>
### Tích niên Thái Ất (太乙積年)

Câu hỏi: Số tích niên tính từ mốc nào và chia thế nào để ra cục?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/thai_at.rs (EPOCH_YEAR, EPOCH_ACCUMULATED, year_chart)`

**Cách A (KHK chọn): Mốc 開元十二年甲子(724)=1.937.281 tính; năm khác cộng/trừ 1 mỗi năm; chia 360 (周紀/大周), rồi 72 (元法) ra cục.** 2 sách.

- Thái Ất Kim Kính Thức Kinh (太乙金鏡式經), trang `太乙金鏡式經 (四庫全書本)/卷01`: 「自上元混沌甲子之嵗至今大唐〔開元十二年〕甲子嵗積得一百九十三萬七千二百八十一筭」 Mốc: 開元十二年(724) = 1.937.281 tính.
- Thái Ất Bí Thư (太乙秘書), trang `太乙秘書`: 「截得祖数一百九十三万八千一百四十五算，以大周法三百六十除之，余二百六十五算」 萬曆戊子(1588)=724+864: 1.937.281+864=1.938.145 khớp.

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 3 sách độc lập theo cách chọn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: cao.

<a id="ta_thien_muc"></a>
### Thiên Mục, chủ toán, khách toán (天目, 主算, 客算)

Câu hỏi: Thiên Mục đi mười sáu thần thế nào ở dương độn và âm độn?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/thai_at.rs (tianmu_yang, RING16, count_suan)`

**Cách A (KHK chọn): Thiên Mục đi vòng 16 thần, 18 bước/vòng: dương độn khởi 武德 (武德,太蔟,陰主,陰德x2,大義...), âm độn khởi 呂申 (呂申,高叢,太陽,大炅x2,大神...); ở lại hai năm tại 陰德 (dương) và 大炅 (âm); chủ toán/khách toán là số bảng của từng cục (thí dụ dương 1: 7/13).** 2 sách.

- Thái Ất Bí Thư (太乙秘書), trang `太乙秘書`: 「太乙在一宫，天目武德（主算七」 Giản thể
- Thái Ất Kim Kính Thức Kinh (太乙金鏡式經), trang `太乙金鏡式經 (四庫全書本)/卷01`: 「推天目所在法」 Chỉ là mục lục

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 2 sách độc lập theo cách chọn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: vua.

## Thất Chính Tứ Dư

<a id="tc_cung_do"></a>
### Ranh mười hai cung (過宮度數)

Câu hỏi: Mười hai cung chia theo mốc nào?

Chỗ tính trong KHK: `rust/crates/khk-tam-thuc/src/that_chinh.rs (ci_of)`

**Cách A (KHK chọn): Chia theo độ của hai mươi tám tú. Thìn từ Chẩn 10, Mão từ Đê 1, Dần từ Vĩ 3, Sửu từ Đẩu 4, Tý từ Nữ 2, Hợi từ Nguy 12, Tuất từ Khuê 1, Dậu từ Vị 3, Thân từ Tất 6, Mùi từ Tỉnh 8, Ngọ từ Liễu 3, Tỵ từ Trương 15.** 4 sách.

- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「斗四、牛、女丑宫真。」 Bài 度数所在, đủ mười hai cung.
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「氐一過卯尾三寅　斗三度兮丑中陳女至一度方過子　危十二度亥中陳奎一入戌胃三酉」 Bài 約二十八宿過宫度數歌. Bốn mốc lệch đúng một độ so với bài kia (Đẩu 3, Nữ 1, Trương 14, Chẩn 9) vì cách đếm: qua hết độ thứ ba tức là vào độ thứ tư. Sách tự ghi đây là số ước lược.
- Tinh Mệnh Tổng Quát (星命總括), trang `星命總括 (四庫全書本)`: 「軫十度過辰至角初度始為得辰上九度」 Cùng sách: 「尾三度屬卯火為主餘度寅以木為主」.
- Nguyên Sử (Lịch chí, Thụ Thời lịch kinh) (元史), trang `元史/卷054`: 「斗，三度七十六分八十五秒。入星紀之次，辰在丑。」 Bảng 黃道十二次宿度 của Thụ Thời lịch, đủ mười hai ranh tới phần giây; các sách Thất Chính chép tròn lại bảng này.

**Kết luận (thêm mới vào phép tính).** Bốn sách đều gắn ranh cung vào độ của các tú. Số gốc là bảng 黃道十二次宿度 của Thụ Thời lịch trong Nguyên Sử (tới phần giây); ba sách Thất Chính chép tròn lại nên lệch nhau đúng một độ ở vài ranh (Đẩu 3,77 thành Đẩu 3 hoặc Đẩu 4). Đã kiểm với sao thật: lấy vị trí hai mươi tám sao mốc năm 1281, đo theo cách của Thụ Thời lịch thì bề rộng các tú khớp bảng 黃道宿度 của sách trong 0,35 độ, và mười hai ranh cách đều nhau 30° theo xích kinh (lệch dưới 0,25°), đúng như sách chia đều mười hai thứ trên xích đạo. KHK nay in thêm cung_sach cho từng thiên thể theo bảng Nguyên Sử, ranh trôi theo tuế sai vì gắn với sao (nay lệch khoảng 14° so với mười hai thứ chia từ Đông chí, vẫn in song song). Sát ranh dưới 0,8° thì đánh dấu, vì các sách chép tròn có thể xếp sang cung bên.

Trang khác trên zh.wikisource cũng chép câu then chốt của điểm này (tìm toàn văn, chưa đọc kỹ nên chưa tính phiếu): 古今律厯考 (四庫全書本)/卷36; 欽定續文獻通考 (四庫全書本)/卷211; 高麗史/卷五十一.

<a id="tc_phan_da"></a>
### Phân dã (分野)

Câu hỏi: Mười hai thứ và hai mươi tám tú ứng với nước nào?

Chỗ tính trong KHK: `KHK chưa có (that_chinh.rs chỉ có bảng 十二次 theo chi và cung, không có nước, châu)`

**Cách A (KHK chọn): Mười hai thứ ứng quốc: 角亢鄭 壽星辰 兗, 氐房心宋 大火卯 豫, 尾箕燕 析木寅, 斗牛吳 星紀丑, 女虛危齊 玄枵子, 室壁衛 娵訾亥, 奎婁魯 降婁戌, 胃昴畢趙 大梁酉, 觜參晉 實沈申, 井鬼秦 鶉首未, 柳星張周 鶉火午, 翼軫楚 鶉尾巳.** 4 sách.

- Thái Bạch Âm Kinh (太白陰經), trang `太白陰經/卷八`: 「氐、房、心宋之分，于辰在卯，爲大火」 Cũng chép 角亢鄭 辰 壽星 兗州
- Ngũ Hành Tinh Kỷ (五行精紀), trang `五行精紀`: 「角亢宮辰是鄭壽星為分野星氏房心宋蠍宮遊大火」 氏=氐 (chép nhầm).
- Tinh Học Đại Thành (星學大成), trang `星學大成 (四庫全書本)/卷01`: 「斗牛磨蝎丑吳流女虚危瓶齊子地室壁雙魚亥衛州奎婁白羊魯國戌」 Cùng bài ca với 五行精紀, đếm gộp 1 sách độc lập
- Tinh Mệnh Tổng Quát (星命總括), trang `星命總括 (四庫全書本)`: 「磨蝎得一星以分野言之在丑地吳分乃兩浙也」 Chỉ nói 丑 Ngô

**Kết luận (chưa làm, chờ thêm nguồn).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 7 sách độc lập theo cách chọn; các cách hoặc hệ khác trong kho: B (2 sách), không đưa vào bảng phiếu vì nói việc khác hoặc không đủ phiếu có trong sổ nguồn. KHK chưa theo cách này (chưa tính hoặc đang dùng phép khác); chỉ ghi nhận, chưa đổi phép tính. Độ tin: vua.

## Hướng nhà

<a id="pt_dai_du_nien"></a>
### Bài Đại Du Niên (大遊年歌)

Câu hỏi: Tám sao du niên xếp vào tám hướng theo bài nào?

Chỗ tính trong KHK: `rust/crates/khk-web/src/ghep/bat_trach.rs (YOU_NIAN)`

**Cách A (KHK chọn): Càn lục thiên ngũ họa tuyệt diên sinh; Khảm ngũ thiên sinh diên tuyệt họa lục; sáu câu còn lại xoay theo.** 8 sách.

- Dương Trạch Thập Thư (陽宅十書), trang `Page:Gujin Tushu Jicheng, Volume 476 (1700-1725).djvu/81`: 「乾六天五禍絕延生」 Trang ảnh đã chép chữ của 欽定古今圖書集成 藝術典 第676卷; bảy câu kia ở cùng trang.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「乾六天五禍絕延生，巽天五六禍生絕延，坎五天生延絕禍六，離六五絕延禍生天。艮六絕禍生延天五，坤天延絕生禍五六，震延生禍絕五天六，兌生禍延絕六五天。」
- Bát Trạch Minh Kính (八宅明鏡), trang `archive.org/20260507_20260507_0702, tờ 288 (卷上 葉七)`: 「乾六天五禍絶延生，坎五天生延絶禍六，艮六絶禍生延天五，震延生禍絶五天六，巽天五六禍生絶延，離六五絶延禍生天，坤天延絶生禍五六，兊生禍延絶六五天」 Mục 遊年歌, chép tay từ ảnh bản khắc Tảo Diệp Sơn Phòng (1760); bản khắc viết 絶, 兊.
- Dương Trạch Tam Yếu (陽宅三要), trang `archive.org/20260507_20260507_0914, tờ 7`: 「乾六天五禍絶延生」 Chép tay từ ảnh bản khắc Tảo Diệp Sơn Phòng. Đủ tám câu; tên sao của 64 cặp cửa và phòng chính ở quyển 2, 3 đều ra đúng bài này (test `cua_bep` của crate khk-tri-thuc).
- Dương Trạch Ái Chúng Thiên (陽宅愛眾篇), trang `archive.org/20260507_20260507_0930, tờ 31`: 「乾六天五禍絕延生 坎五天生延絕禍六 艮六絕禍生延天五 震延生禍絕五天六 巽天五六禍生絕延 離六五絕延禍生天 坤天延絕生禍五六 兌生禍延絕六五天」 Chép tay từ ảnh.
- Dương Trạch Đại Toàn (陽宅大全), trang `archive.org/20260508_20260508_0108, tờ 11`: 「乾六天五禍絕延生 坎五天生延絕禍六 艮六絕禍生延天五 震延生禍絕五天六 巽天五六禍生絕延 離六五絕延禍生天 坤天延絕生禍五六 兌生禍延絕六五天」 Chép tay từ ảnh. Mục 遊年七煞訣.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 21`: 「坎五天生延絕禍六」 Chép tay từ ảnh. Chỉ nêu câu quẻ Khảm và giải từng phương.
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 17`: 「如震宮為伏位則兌絕命坎天醫坤禍害艮六煞巽延年乾五鬼離生氣」 Chép tay từ ảnh. Tờ 18 có bảng đủ tám quẻ. Sách nhắc bảng này chỉ dùng cho nhà ở; mộ dùng cách xếp khác.

**Kết luận (giữ nguyên).** Ba sách chép tám câu giống nhau; Bát Trạch Minh Kính đọc trên ảnh bản khắc 1760, chỉ khác dạng chữ 絶, 兊. Bảng trùng bảng KHK đang dùng (test so từng câu). KHK giữ nguyên. Bổ sung 22/12/2026: thêm Dương Trạch Tam Yếu là sách thứ tư. Bổ sung 30/12/2026: thêm hai phiếu của sách la bàn, cùng bảng.

<a id="pt_menh_quai"></a>
### Mệnh quái Bát Trạch (命卦)

Câu hỏi: Mệnh quái nam nữ khởi từ cung nào theo tam nguyên, số 5 gửi cung nào?

Chỗ tính trong KHK: `rust/crates/khk-web/src/ghep/bat_trach.rs (YUAN_EPOCH, fu_yuan)`

**Cách A (KHK chọn): Nam: thượng nguyên khởi 1 (Khảm), trung 4 (Tốn), hạ 7 (Đoài), nghịch, 5 ký Khôn. Nữ: 5, 2, 8, thuận, 5 ký Cấn. Đông tứ = Chấn Tốn Khảm Ly; Tây tứ = Càn Khôn Cấn Đoài..** 8 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷35`: 「三元經曰九宫建宅男命上元甲子起坎一中元甲子起巽四下元甲子起兑七逆行九宫女命上元甲子起中五中元甲子起坤二下元甲子起艮八順行九宫」 Dẫn 三元經
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「凡男女五宮，男寄坤二宮，女寄艮八宮」 Chỉ chép phần 5 ký cung.
- Bát Trạch Minh Kính (八宅明鏡), trang `archive.org/20260507_20260507_0702, tờ 288 (卷上 葉七)`: 「上元甲子一宮連，中元起巽下兊間，上五中二下八女，男逆女順起根源」 Bài 排山掌上起三元甲子訣, chép tay từ ảnh bản khắc 1760.
- Dương Trạch Thập Thư (陽宅十書), trang `Page:Gujin Tushu Jicheng, Volume 476 (1700-1725).djvu/75`: 「甲子一宮連，中元起巽下兌間。上五中二下八女，男逆女順起根源。」 Mục 起男女上中下元訣, cùng bài với 八宅明鏡.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「今以三元九星例推之則起兌七者乃下元非上元也起坎一者乃上元非中元也起巽四者乃中元非下元也」 Sách chép cách B (lối hợp hôn) rồi bác: theo phép cửu tinh ba nguyên thì nam khởi Khảm Nhất phải là thượng nguyên.
- Dương Trạch Tam Yếu (陽宅三要), trang `archive.org/20260507_20260507_0914, tờ 19`: 「上元甲子一宮看中元起巽下兌間上五中二下八女男逆女順是根元」 Chép tay từ ảnh bản khắc Tảo Diệp Sơn Phòng. Cùng tờ: nam 5 ký Khôn, nữ 5 ký Cấn.
- Dương Trạch Đại Toàn (陽宅大全), trang `archive.org/20260508_20260508_0108, tờ 10`: 「男上元甲子起一宮中元甲子起四宮下元甲子起七宮臨至中宮寄坤逆數 女上元甲子起五宮中元甲子起二宮下元甲子起八宮臨至中宮寄艮順數」 Chép tay từ ảnh. Mục 男女泊宮訣. Cùng sách ở tờ 81 chép cách khởi của cách B cho nam.
- Dương Trạch Đại Thành (陽宅大成), trang `archive.org/20260507_20260507_2304, tờ 1368`: 「男起三元一四七逆行 女起三走五二八順行」 Chép tay từ ảnh. Sách gửi số 5 ở Khôn cho cả nam lẫn nữ (中五陰土帶在二坤宮).

**Cách B: Nam: thượng nguyên khởi 7 (Đoài), trung 1 (Khảm), hạ 4 (Tốn), nghịch; nữ như cách A (5, 2, 8, thuận). Sách ghi là lối hợp hôn..** 5 sách.

- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「上元甲子男起七宫女起五宫中元甲子男起一宫女起二宫下元甲子男起四宫女起八宫男逆而女順」 Mục 男女九宫; sách nói người làm âm dương dùng để hợp hôn, rồi bác (xem phiếu ở cách A).
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略), trang `選擇要略/中`: 「三元男女合婚：上元甲子，男起七宮，女起五宮。中元甲子，男起一宮，女起二宮。下元甲子，男起四宮，女起八宮。」 Dùng để hợp hôn; câu sau ghi 「男並逆行，女並順行」.
- Ngọc Đường Thông Thư (玉堂通書), trang `archive.org/20260504_20260504_0158, tờ 177`: 「上元男七宮起甲子 中元男一宮起甲子 下元男四宮起甲子 男逆行」 Chép tay từ ảnh. Mục 男女合婚, dùng để hợp hôn; nam gửi 2, nữ gửi 8.
- Dương Trạch Đại Toàn (陽宅大全), trang `archive.org/20260508_20260508_0108, tờ 81`: 「上元甲子生人男起七宮逆行女起五宮順行中元甲子生人男起一宮逆行女起一宮順行下元甲子生人男起四宮逆行女起八宮順行」 Chép tay từ ảnh. Dùng để chọn năm sửa dựng theo tuổi gia trưởng, không phải để định đông tây tứ mệnh; nữ trung nguyên khởi 1, khác cách B.
- Tam Thế Tướng (三世相), trang `archive.org/20260506_20260506_1143, tờ 28`: 「上元 男七女五 中元 男一女二 下元 男四女八」 Chép tay từ ảnh. Mục 三元男女合婚定例, dùng cho hợp hôn.

**Kết luận (giữ nguyên).** Năm sách theo cách A: Hiệp Kỷ Biện Phương Thư (dẫn 三元經), Ngọc Hạp Ký, Dương Trạch Thập Thư và Bát Trạch Minh Kính (cùng chép bài 「上元甲子一宮連」), Tinh Lịch Khảo Nguyên. Cách B có ở Tuyển Trạch Yếu Lược (Triều Tiên, thế kỷ 15) và được Tinh Lịch Khảo Nguyên chép lại, cả hai đều nói là lối hợp hôn; Khảo Nguyên bác cách này vì lệch với phép cửu tinh ba nguyên (nam khởi Khảm Nhất phải là thượng nguyên). Phần của nữ hai cách giống nhau. KHK giữ cách A cho mệnh quái Bát Trạch. Nếu sau này làm hợp hôn theo sách Triều Tiên thì cách B là dị bản phải ghi. Bổ sung 22/12/2026: Dương Trạch Tam Yếu theo cách A. Bát Trạch Minh Kính quyển thượng lá 26 chép lại lối khởi cung 7 của phép hợp hôn cũ rồi kết 「然畢竟以時憲書為准」, tức vẫn theo cách A. Bổ sung 22/12/2026 (chín bộ sách ảnh): Dương Trạch Đại Toàn, Dương Trạch Đại Thành theo cách A khi định mệnh quái; Ngọc Đường Thông Thư chép cách B, vẫn ở mục hợp hôn. Bổ sung 30/12/2026: 三世相 chép cách B, vẫn ở mục hợp hôn; KHK giữ cách A cho mệnh quái Bát Trạch.

<a id="pt_24_son"></a>
### Hai mươi bốn sơn (二十四山)

Câu hỏi: Mỗi quẻ quản ba sơn nào?

Chỗ tính trong KHK: `du-lieu/tri-thuc/phong_thuy/son_van.yaml (son24)`

**Cách A (KHK chọn): 8 quẻ x 3 sơn: 戌乾亥/壬子癸/丑艮寅/甲卯乙/辰巽巳/丙午丁/未坤申/庚酉辛 (24 = 8 can + 4 duy + 12 chi, bỏ 戊己).** 9 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷02`: 「以二十四山分屬八卦則一卦筦三山戌乾亥屬乾壬子癸屬坎丑艮寅屬艮甲卯乙屬震辰巽巳屬巽丙午丁屬離未坤申屬坤庚酉辛屬兌謂之八宫」 Nói rõ thứ tự và cách chia
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷1`: 「戌乾亥也壬子癸也丑艮寅也甲卯乙也辰巽巳也丙午丁也未坤申也庚酉辛」 Cùng nguồn với 協紀辨方書 (協紀chép lại 考原)
- Quả Lão Tinh Tông (果老星宗), trang `張果星宗`: 「干居戌亥，坎子宫。艮立丑寅，震卯中。巽在辰巳，离午位。坤占未申，兑酉同。」 Chỉ nêu cặp chi theo quẻ, không liệt kê 壬癸/甲乙/丙丁/庚辛
- Thái Ất Bí Thư (太乙秘書), trang `太乙秘書`: 「二黄始宫 燕吴越青 丑艮寅 三艮宫。」 Nhóm 戌干亥 / 丑艮寅 / 辰巽巳 / 未坤申 và 子午卯酉 ở trung cung
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「乾戌亥。坎壬癸。艮丑寅。辰甲乙。巽辰巳。离丙丁。坤未申。兌庚辛。」 Mục 一卦統三山; chữ 辰 ở nhóm thứ tư là 震 chép nhầm.
- Dương Trạch Tam Yếu (陽宅三要), trang `archive.org/20260507_20260507_0914, tờ 12`: 「一卦管三宮如戌乾亥三字皆屬乾卦壬子癸三字皆屬坎卦」 Chép tay từ ảnh bản khắc Tảo Diệp Sơn Phòng. Nêu hai quẻ làm ví dụ.
- Bát Trạch Minh Kính (八宅明鏡), trang `archive.org/20260507_20260507_0702, tờ 317 (卷上 葉三六)`: 「一卦管三山戌亥屬乾壬癸屬坎丑寅屬艮甲乙屬震辰巳屬巽丙丁屬離庚辛屬兌未申屬坤共二十四山統名八宅」 Chép tay từ ảnh bản khắc 1760; mỗi quẻ kể hai sơn, sơn còn lại là sơn giữa.
- La Kinh Thấu Giải (羅經透解), trang `archive.org/20260509_20260509_1002, tờ 37`: 「八卦統八宮。一卦管三山。」 Chép tay từ ảnh; hình 地盤正針式 cùng tờ xếp đủ 24 sơn theo đúng thứ tự.
- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 212`: 「其義本于文王後天之八卦每卦管三山」 Chép tay từ ảnh. Đoạn tiếp kể đủ tám quẻ, mỗi quẻ ba sơn.

**Kết luận (giữ nguyên).** Đối chiếu trên kho sách local ngày 2026-11-26 (đọc gói bằng chứng): 4 sách độc lập theo cách chọn; các cách hoặc hệ khác trong kho: B (3 sách), không đưa vào bảng phiếu vì nói việc khác hoặc không đủ phiếu có trong sổ nguồn. Bảng KHK khớp cách chọn; giữ nguyên. Độ tin: vua. Bổ sung 19/12/2026: thêm phiếu của Tuyển Trạch Kỷ Yếu, cùng cách đã chọn. Bổ sung 22/12/2026: thêm Dương Trạch Tam Yếu, Bát Trạch Minh Kính, La Kinh Thấu Giải, cùng một bảng. Bổ sung 30/12/2026: thêm phiếu của 羅經頂門針, cùng bảng.

<a id="pt_bep"></a>
### Chỗ đặt bếp (竈座, 火門)

Câu hỏi: Bếp đặt ở phương tốt hay phương xấu, tính từ đâu?

Chỗ tính trong KHK: `rust/crates/khk-tri-thuc/src/phong_thuy/xem_nha.rs; du-lieu/tri-thuc/phong_thuy/noi_hinh.yaml (bep_phuong_tot)`

**Cách A (KHK chọn): Bếp đặt ở phương xấu của người chủ.** 3 sách.

- Dương Trạch Thập Thư (陽宅十書), trang `欽定古今圖書集成/博物彙編/藝術典/第677卷`: 「止宜在宅凶方，不宜在吉方」 Mục 火唵說.
- Bát Trạch Minh Kính (八宅明鏡), trang `archive.org/20260507_20260507_0702, tờ 292 (卷上 葉十一)`: 「竈屋方位宜壓本命之絶六禍五方」 Chép tay từ ảnh bản khắc 1760. Sách dặn thêm miệng bếp (火門) quay về bốn phương tốt của người chủ.
- Dương Trạch Ái Chúng Thiên (陽宅愛眾篇), trang `archive.org/20260507_20260507_0930, tờ 54`: 「絕命原是潤下金 專殺萬物掠福神 只宜作廚加火煉 反凶爲吉福祿臻」 Chép tay từ ảnh. Tờ 56 nói tương tự về phương Lục Sát. Sách tính phương xấu từ cửa lớn, không từ mệnh người chủ.

**Cách B: Bếp đặt ở phương tốt, tính từ cửa lớn và phòng chính.** 1 sách.

- Dương Trạch Tam Yếu (陽宅三要), trang `archive.org/20260507_20260507_0914, tờ 14`: 「故灶宜安生氣天乙延年三吉之方不宜凶方」 Chép tay từ ảnh. Sách tính vị trí bếp theo cửa của gian bếp, sao khởi từ cửa lớn.

**Kết luận (giữ nguyên).** Hai sách theo cách A, một sách theo cách B; KHK giữ cách A. Hai lối đo khác nhau: cách A lấy mệnh người chủ và tách chỗ đặt bếp (phương xấu) với miệng bếp (phương tốt), cách B lấy cửa lớn làm gốc và không xét mệnh. KHK chưa có phần hướng miệng bếp; dữ liệu của cả hai lối đã chép ở du-lieu/tri-thuc/phong_thuy/bat_trach_minh_canh.yaml và cua_chu_bep.yaml, khi đưa lên trang phải ghi rõ tên sách của từng lối. Bổ sung 22/12/2026 (chín bộ sách ảnh): Dương Trạch Ái Chúng Thiên cũng đặt bếp ở phương xấu nhưng đo từ cửa lớn, nên cách A có hai gốc đo khác nhau.

<a id="pt_tam_nguyen"></a>
### Tam nguyên và năm mốc (三元)

Câu hỏi: Một vòng tam nguyên bao nhiêu năm, năm Giáp Tý nào vào thượng nguyên?

Chỗ tính trong KHK: `rust/crates/khk-web/src/ghep/bat_trach.rs (YUAN_EPOCH); rust/crates/khk-tri-thuc/src/phong_thuy/mod.rs (NIEN_EPOCH, VAN_YEARS)`

**Cách A (KHK chọn): Ba nguyên, mỗi nguyên 60 năm, 180 năm một vòng; các năm Giáp Tý 1504, 1684, 1864, 2044 vào thượng nguyên.** 6 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷08`: 「上元甲子中宫起一白中元甲子起四緑下元甲子起七赤三元一百八十年而一週」 Dẫn 星曆考原; cùng mục lấy năm Giáp Tý Khang Hy 23 (1684) làm thượng nguyên.
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「上元甲子中宫起一白中元甲子起四綠下元甲子起七赤三元一百八十年而一週」 Cùng mục 三元年九星 lấy năm Giáp Tý Khang Hy 23 (1684) làm thượng nguyên.
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「蓋三元者，以六十年爲一元，一百八十年分爲三元。近自康熙二十三年甲子爲上元，乾隆九年甲子爲中元，嘉慶九年甲子爲下元，至同治三年甲子復爲上元。」 Đồng Trị 3 là năm 1864.
- Dương Trạch Thập Thư (陽宅十書), trang `Page:Gujin Tushu Jicheng, Volume 476 (1700-1725).djvu/75`: 「第一甲子六十年為上元，第二甲子六十年為中元，第三甲子六十年為下元」 Cùng trang: 「弘治十七年甲子以後，「上元」」 (năm 1504, sớm hơn 1684 đúng 180 năm).
- Dương Trạch Tam Yếu (陽宅三要), trang `archive.org/20260507_20260507_0914, tờ 19`: 「康熙二十三年甲子又為上元乾隆九年為中元」 Chép tay từ ảnh bản khắc Tảo Diệp Sơn Phòng. Năm 1684 và 1744.
- Ngũ Yếu Kỳ Thư (五要奇書), trang `archive.org/20260506_20260506_1047, tờ 274`: 「弘治甲子爲上元嘉靖甲子爲中元今天啓甲子爲下元」 Chép tay từ ảnh. Tập 陽明按索圖. Năm 1504, 1564, 1624.

**Kết luận (giữ nguyên).** Bốn sách cùng một vòng 180 năm và cùng mốc: Dương Trạch Thập Thư lấy năm 1504, Hiệp Kỷ và Tinh Lịch Khảo Nguyên lấy năm 1684, Tuyển Trạch Kỷ Yếu (Triều Tiên) kể tới năm 1864; ba mốc cách nhau đúng 180 năm. KHK lấy 1504 làm mốc ở Bát Trạch và 1864 ở Huyền Không, cùng một vòng. Chia mỗi nguyên ba vận, mỗi vận 20 năm thì chưa sách nào ở đây nói; KHK theo riêng Thẩm Thị Huyền Không Học và đã ghi là một nguồn (du-lieu/tri-thuc/phong_thuy/huyen_khong.yaml, van_20). Bổ sung 22/12/2026: Dương Trạch Tam Yếu cùng mốc 1684. Bổ sung 22/12/2026 (chín bộ sách ảnh): 三白寶海 trong 五要奇書 (tờ 463) có chia mỗi nguyên ba lần 20 năm: 「每一元又分作三元各管二十年」, nhưng ba lần 20 năm của nguyên nào cũng do Nhất Bạch, Tứ Lục, Thất Xích lần lượt quản, khác chín vận của Thẩm Thị Huyền Không Học. Vậy độ dài 20 năm có thêm một sách, còn thứ tự chín vận vẫn chỉ có Thẩm Thị.

<a id="pt_sao_nam"></a>
### Sao năm và đường bay (年家九星)

Câu hỏi: Sao năm khởi từ sao nào, đổi mỗi năm ra sao, bay ra tám phương theo đường nào?

Chỗ tính trong KHK: `rust/crates/khk-tri-thuc/src/phong_thuy/mod.rs (nien_tinh, LUO_PATH)`

**Cách A (KHK chọn): Năm Giáp Tý thượng nguyên Nhất Bạch vào giữa, trung nguyên Tứ Lục, hạ nguyên Thất Xích, mỗi năm lùi một sao; sao vào giữa rồi bay thuận: giữa, Càn, Đoài, Cấn, Ly, Khảm, Khôn, Chấn, Tốn.** 4 sách.

- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書), trang `欽定協紀辨方書 (四庫全書本)/卷08`: 「甲子一白入中宫二黑在乾三碧在兌四緑在艮五黄在離六白在坎七赤在坤八白在震九紫在巽」 Ví dụ năm Giáp Tý Khang Hy 23; trước đó ghi 「逐年逆轉」 (mỗi năm lùi một sao).
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原), trang `御定星厯考原 (四庫全書本)/卷2`: 「甲子一白入中宫二黑居乾三碧居兌四綠居艮五黃居離六白居坎七赤居坤八白居震九紫居巽」
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要), trang `選擇紀要/上編`: 「上元甲子一白求。中元四綠甲子遊。下元七赤兌上發。九星順走逆年頭。」 Lời giải cùng mục: 「若丁卯年用事，卽以七赤入中宮，順行九宮，八白加乾，九紫加兌」.
- Ngọc Hạp Ký (玉匣記), trang `玉匣記`: 「將一白移于二黑上，二黑移於三碧上，三碧移於四綠上」 Mục 洛書九宮順行圖: các sao dời theo thứ tự số, tức đi theo đường Lạc thư thuận.

**Kết luận (giữ nguyên).** Bốn sách cùng một cách, không có dị bản. Ngọc Hạp Ký không nêu tên tám phương mà tả cách dời sao theo thứ tự số, ra cùng đường bay. KHK giữ nguyên.

<a id="pt_kim"></a>
### Vòng 24 sơn dùng để định hướng (正針, 縫針, 中針)

Câu hỏi: La bàn có ba vòng 24 sơn lệch nhau nửa sơn; định tọa hướng lấy vòng nào làm chủ?

Chỗ tính trong KHK: `du-lieu/tu-dien/tu_dien.yaml (正針); du-lieu/tri-thuc/phong_thuy/nguon.yaml`

**Cách A (KHK chọn): Lấy chính châm (正針) làm chủ; phùng châm chỉ dùng thêm khi chính châm không hợp.** 2 sách.

- La Kinh Đỉnh Môn Châm (羅經頂門針), trang `archive.org/20260509_20260509_1020, tờ 210`: 「據予見獨以正針為主」 Chép tay từ ảnh.
- La Kinh Giải Định (羅經解定), trang `archive.org/20260509_20260509_1006, tờ 192`: 「其分金法先以正針為主正針不得後叅以縫針」 Chép tay từ ảnh. Nói về đặt phân kim khi lập hướng. Tờ 199 còn cho dùng phùng châm khi thế núi xoay theo tam hợp.

**Kết luận (giữ nguyên).** Hai sách la bàn đọc ngày 30/12/2026 cùng lấy chính châm làm chủ. Cả hai có thuật các lối khác: phùng châm của Dương công ghép 壬子 một cung, trung châm của Lại công ghép 子癸 một cung, đều lệch nửa sơn so với chính châm. KHK đọc hướng theo chính châm, giữ nguyên.

## Sách đã dùng để đối chiếu

- Bát Trạch Minh Kính (八宅明鏡): 4 điểm
- Bốc Phệ Chính Tông (卜筮正宗): 9 điểm
- Trích Thiên Tủy (滴天髓): 2 điểm
- Trích Thiên Tủy Xiển Vi (滴天髓闡微): 3 điểm
- Đổng Công Tuyển Trạch Nhật Yếu Lãm (董公選擇日要覽): 1 điểm
- Độn Giáp Diễn Nghĩa (遁甲演義): 6 điểm
- Quả Lão Tinh Tông (果老星宗): 9 điểm
- Hoàng Kim Sách (黃金策): 1 điểm
- Hỏa Châu Lâm (火珠林): 3 điểm
- Hổ Kiềm Kinh (虎鈐經): 2 điểm
- Hoàng Đế Kim Quỹ Ngọc Hành Kinh (黃帝金匱玉衡經): 1 điểm
- Lý Hư Trung Mệnh Thư (李虛中命書): 4 điểm
- Lục Nhâm Đại Toàn (六壬大全): 9 điểm
- Đại Lục Nhâm Loại Tập (大六壬類集): 5 điểm
- Đại Lục Nhâm Bí Bản (大六壬秘本): 3 điểm
- Lục Nhâm Chỉ Nam (六壬指南): 3 điểm
- Ngự Định Lục Nhâm Trực Chỉ (御定六壬直指): 5 điểm
- La Kinh Đỉnh Môn Châm (羅經頂門針): 9 điểm
- La Kinh Giải Định (羅經解定): 8 điểm
- La Kinh Thấu Giải (羅經透解): 1 điểm
- Lạc Lục Tử Tam Mệnh Tiêu Tức Phú chú (珞琭子三命消息賦註): 4 điểm
- Kỳ Môn Bảo Giám (奇門寶鑑): 1 điểm
- Kỳ Môn Độn Giáp Thống Tông (奇門遁甲統宗): 8 điểm
- Kỳ Môn Độn Giáp Nguyên Linh Kinh (奇門遁甲元靈經): 1 điểm
- Nhâm Học Tỏa Ký (壬學瑣記): 3 điểm
- Tam Xa Nhất Lãm Mệnh Thư Tường Luận (三車一覽命書詳論): 10 điểm
- Tam Mệnh Thông Hội (三命通會): 16 điểm
- Tam Mệnh Chỉ Mê Phú (三命指迷賦): 4 điểm
- Tam Thế Tướng (三世相): 4 điểm
- Thần Phong Thông Khảo (神峰通考): 14 điểm
- Thái Bạch Âm Kinh (太白陰經): 9 điểm
- Thái Ất Kim Kính Thức Kinh (太乙金鏡式經): 3 điểm
- Thái Ất Bí Thư (太乙秘書): 5 điểm
- Ngũ Hành Đại Nghĩa (五行大義): 2 điểm
- Ngũ Hành Tinh Kỷ (五行精紀): 15 điểm
- Ngũ Yếu Kỳ Thư (五要奇書): 5 điểm
- Khâm Định Hiệp Kỷ Biện Phương Thư (欽定協紀辨方書): 30 điểm
- Khâm Định Tinh Lịch Khảo Nguyên (欽定星曆考原): 22 điểm
- Tinh Mệnh Tổng Quát (星命總括): 2 điểm
- Tinh Học Đại Thành (星學大成): 10 điểm
- Hoàng Đế Thụ Tam Tử Huyền Nữ Kinh (黃帝授三子玄女經): 1 điểm
- Tuyển Trạch Kỷ Yếu (Triều Tiên) (選擇紀要): 17 điểm
- Tuyển Trạch Yếu Lược (Triều Tiên) (選擇要略): 12 điểm
- Yên Ba Điếu Tẩu Ca (煙波釣叟歌): 4 điểm
- Dương Trạch Ái Chúng Thiên (陽宅愛眾篇): 3 điểm
- Dương Trạch Đại Thành (陽宅大成): 3 điểm
- Dương Trạch Đại Toàn (陽宅大全): 2 điểm
- Dương Trạch Tam Yếu (陽宅三要): 5 điểm
- Dương Trạch Thập Thư (陽宅十書): 4 điểm
- Dịch Lâm Bổ Di (易林補遺): 8 điểm
- Uyên Hải Tử Bình (淵海子平): 15 điểm
- Nguyên Sử (Lịch chí, Thụ Thời lịch kinh) (元史): 1 điểm
- Ngọc Đường Thông Thư (玉堂通書): 6 điểm
- Ngọc Hạp Ký (玉匣記): 16 điểm
- Ngọc Chiếu Định Chân Kinh (玉照定真經): 2 điểm
- Tăng San Bốc Dịch (增刪卜易): 6 điểm
- Tử Vi Đẩu Số Toàn Thư (紫微斗數全書): 6 điểm
- Tưu Cát Bảo Kính Đồ (諏吉寶鏡圖): 4 điểm

## Môn chưa đối chiếu chéo được

Các môn dưới đây mới có một sách có bản công khai, nên chưa có gì để so.

- Tử Vi: chỉ có Tử Vi Đẩu Số Toàn Thư (紫微斗數全書). 紫微斗數全集 và 紫微斗數捷覽 chưa có bản công khai. Toàn Thư có hai bản để so: bản chép trên Wikisource và ảnh bản khắc 南陽堂.
- Mai Hoa: chỉ có Mai Hoa Dịch Số (梅花易數). Sổ nguồn chỉ có một sách cho môn này.
- Chọn ngày: chỉ có Tú Diệu Kinh (宿曜經). Chỉ Hợp tuổi dùng, cho sao bản mệnh và vòng 三九秘宿; chưa thấy sách khác trong kho chép vòng này.

## Sách có bản công khai nhưng chưa góp được vào phép tính

- Chu Công Giải Mộng (周公解夢): Sách giải mộng, mỗi điềm một câu, không có bảng tính nào để bỏ phiếu. Đã chép và dịch trọn 988 điềm ở du-lieu/tri-thuc/tap_chiem/giai_mong.yaml.
- Mộng Giải Toàn Thư (夢解全書): Sách giải mộng, không có bảng tính để bỏ phiếu. Quyển 2 dùng để soát chữ của 周公解夢: khóa doi_chieu trong du-lieu/tri-thuc/tap_chiem/giai_mong.yaml.
- Mộng Chiêm Loại Khảo (夢占類考): Tập truyện mộng trong sử và bút ký, xếp theo loại; không có bảng tính hay bảng điềm để bỏ phiếu. Đã đọc trọn trên ảnh ngày 30/12/2026.
- Lỗ Ban Toàn Thư (魯班全書): Bản in chữ giản thể thời nay, phần lớn là chú và bùa của thợ. Phần thước cửa có nhiều lỗi in, đã có 魯班經 bản khắc làm chứng tốt hơn (du-lieu/tri-thuc/phong_thuy/thuoc_lo_ban.yaml), nên không tính phiếu.
- Thủy Kính Tập (水鏡集): Sách tướng, KHK chỉ lấy vị trí các vùng trên mặt theo tuổi và mười hai cung để tra (du-lieu/tri-thuc/tuong_phap/khuon_mat.yaml); không có phép tính nào dùng tới.
- Thần Tướng Toàn Biên (神相全編): Sách tướng, dùng để soát tuổi của các vùng trên mặt chép từ 水鏡集; không có phép tính nào dùng tới.
- Cùng Thông Bảo Giám (窮通寶鑑): Sách luận dụng thần điều hậu cho từng can ngày theo từng tháng. KHK không tự định dụng thần (engine chặn QIONGTONG_CLIMATE_V1), nên sách không có bảng tính nào để bỏ phiếu. Đã trích câu mở đầu của từng can ngày theo từng tháng sinh thành 106 thẻ lời sách (du-lieu/tri-thuc/cards.yaml, kind dieu_hau), hiện trong Sổ vận mệnh.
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
