# Ranh giới KHK cho Tử Vi

## Tầng nhận thức
Mọi kết quả từ `khk tu-vi` thuộc tầng `TRADITIONAL_RULE`, tức là tái hiện quy tắc truyền thống theo profile nguồn đã ghi rõ.
- `SOFTWARE TEST PASS ≠ EMPIRICAL VALIDATION`: test đạt chỉ chứng minh code chạy đúng quy tắc đã chọn, không chứng minh quy tắc đó đúng với đời thực.
- `REPRODUCIBLE_RULE ≠ EMPIRICALLY_VALID_FORECAST`: tính lại ra cùng kết quả không có nghĩa là dự báo đúng.
- Không lấy đa số giữa các trường phái để "chốt" kết quả. Không bịa công thức để lấp chỗ trống.

## Profile engine đang dùng
| Phần | Profile | Ghi chú |
|---|---|---|
| Lịch | `VN_AMLICH_UTC7_V1`; ngày dương trước 1968: `VN_AMLICH_UTC8_1900_1967_V1` | Lịch Việt Nam, UTC+7 cho 1968–2100, UTC+8 cho 1900–1967 (output có lưu ý `LUNAR_PRE1968_UTC8`; 1901–1967 khớp bảng của Đài thiên văn Hồng Kông). Sinh từ 1968 đến 30/04/1975 ở miền Nam: lưu ý `LICH_MIEN_NAM_1968_1975` cho biết ngày âm theo lịch miền Nam khi khác. Có thể lệch một ngày so với lịch Trung Quốc (ví dụ 19/3/2019) |
| Mệnh, Thân, 12 cung, Cục | `QUANSHU_WIKISOURCE_TRANSCRIPTION` | Theo bản số hóa Toàn Thư, chưa đối chiếu với bản quét gốc |
| 14 chính tinh | `QUANSHU_TRANSCRIPTION_RECONSTRUCTED_CROSSCHECK_V1` | Ô Mộc tam cục ngày mùng 5 được tái dựng và đối chiếu chéo |
| Tứ hóa | `QUANSHU_WIKISOURCE_CURRENT` | Dòng Canh: 日武陰同. Dòng Nhâm: 梁紫府武 (Khoa ở Thiên Phủ). Xem phần dị bản bên dưới |
| Đại hạn | `COMMON_BUREAU_AGE_DECADAL_PROFILE_V1` | Tuổi khởi hạn bằng số Cục. Đây là profile vận hành phổ biến, không phải văn bản Toàn Thư |

### Dị bản tứ hóa (KHK giữ bản Toàn Thư làm mặc định)
KHK dùng bản Toàn Thư (Wikisource, quyển 2, mục 「安祿權科忌四星變化訣」), vì đây là bản có nguồn kiểm chứng trực tiếp tốt nhất. Các bản khác dưới đây là **dị bản**, chỉ ghi chú để đối chiếu, **không** dùng để tính.

| Can | KHK / Toàn Thư (Lộc, Quyền, Khoa, Kỵ) | Dị bản | Nơi dùng dị bản |
|---|---|---|---|
| Canh | Dương, Vũ, **Âm**, **Đồng** (「庚日武陰同」) | Dương, Vũ, **Đồng**, **Âm** | Sách Việt: Huyền Vi, Thiên Lương, Việt Viêm Tử; phần mềm Nhật Nguyệt (mặc định) |
| | | Dương, Vũ, **Phủ**, **Đồng** | Trung Châu phái (Vương Đình Chi) |
| | | Dương, Vũ, **Đồng**, **Tướng** (「庚日武同相」) | Bản khắc 南陽堂 của Toàn Thư (bài ca tờ 75 và các lá số mẫu tuổi Canh); một số người theo Phi Tinh |
| Nhâm | Lương, Tử, **Phủ**, Vũ (「壬梁紫府武」) | Lương, Tử, **Tả Phù**, Vũ | iztro, Nhật Nguyệt, phần lớn sách và phần mềm Việt |
| Tân | Cự, **Dương**, Khúc, Xương | Cự, **Lương**, Khúc, Xương | Chỉ có trong bản số hóa *Tân Biên*, chưa đối chiếu với bản in (theo Nhật Nguyệt) |

Ghi chú:
- Can Canh: bản khắc và bản chép mạng của Toàn Thư khác nhau (`tv_tu_hoa` trong `du-lieu/so-nguon/doi_chieu.yaml`). Ngày 22/12/2026 anh Quân chốt giữ bảng đang dùng và ghi rõ ba cách trên lá số.
- Bản Đạo Tạng 1607 không có bảng tứ hóa. Vì vậy chọn bản nào là chọn phái, không phải sửa lỗi.
- Ở can Canh, bản của KHK cũng là bản của iztro và *Tân Biên*. Điểm KHK khác số đông thực ra nằm ở **can Nhâm**.
- Khi người dùng sinh năm Canh, Nhâm hoặc Tân, CLI có cảnh báo `TU_HOA_VARIANT`. Model phải nêu rõ phái đang dùng và dòng dị bản.
- Muốn đưa một dị bản thành profile chạy được thì phải qua quy trình nạp nguồn của KHK, có nhân chứng gốc. Không tự đổi bảng ở tầng skill.

### Khác biệt khác giữa các phái (cũng chỉ ghi chú)
Lấy từ `docs/schools.md` của Nhật Nguyệt. KHK chưa có profile cho các mục này:
- **Thiên Khôi, Thiên Việt:** KHK theo bản khắc Toàn Thư (「甲戊庚牛羊 乙己鼠猴鄉 六辛逢馬虎 壬癸兔蛇藏 丙丁猪鷄位」) từ ngày 22/12/2026. Bài ca chỉ cho **cặp cung**, không nói cung nào là Khôi, cung nào là Việt. CLI mặc định chỉ báo cặp cung (`khoi_viet_hoa_linh`). Dị bản đã gặp khi đối chiếu (cảnh báo `KHOI_VIET_VARIANT`):
  - Can Bính, Đinh: bản chép mạng ghi Hợi, Tuất (「丙丁猪狗位」); bản khắc, bài Thiên Ất quý nhân phổ biến và iztro dùng Hợi, Dậu.
  - Can Tân: bản chép mạng ghi 「虎马」 (Khôi ở Dần, Việt ở Ngọ); bản khắc và iztro đặt Khôi ở Ngọ, Việt ở Dần.
  - Can Canh: *Tân Biên* đặt ở Ngọ và Dần; Toàn Thư và *Đẩu Số Tinh Thành* đặt ở Sửu và Mùi.
- **Chiều vòng Tràng Sinh:** *Tân Biên* theo âm dương năm và giới tính; Toàn Thư chỉ theo giới tính. KHK theo Toàn Thư.
- **Cung khởi đại hạn đầu tiên:** *Tân Biên* khởi từ cung Mệnh; Toàn Thư khởi từ cung kế bên. KHK đang dùng profile vận hành phổ biến là khởi từ Mệnh (`COMMON_BUREAU_AGE_DECADAL_PROFILE_V1`), và engine có ghi rõ profile này không phải nguyên văn Toàn Thư.
- **Độ sáng sao:** KHK dùng bảng 7 bậc trong Toàn Thư quyển 2 (`QUANSHU_WIKISOURCE_BRIGHTNESS_7LEVEL_V1`, xem mục dưới). Sách Việt hay gộp thành 5 bậc (Miếu, Vượng, Đắc, Bình, Hãm); khi người dùng quen 5 bậc thì nói rõ cách quy đổi là của sách đó, không phải của Toàn Thư.

## Đối chiếu độc lập (2026-11-20, chạy cục bộ, không đưa dữ liệu ngoài vào repo)
- Lịch `VN_AMLICH_UTC7_V1`: khớp 4.004/4.004 ca đổi dương sang âm và mọi ngày âm hợp lệ khi đổi âm sang dương trong bộ ca kiểm Nhật Nguyệt `ca-kiem/am-lich.json` (1968–2100, UTC+7). Khác biệt duy nhất là về chủ ý: Nhật Nguyệt tự cuộn sang ngày khác khi gặp tháng nhuận không tồn tại hoặc ngày 30 của tháng thiếu, còn KHK từ chối.
- Lá số (551 ca Nhật Nguyệt, 52 ca iztro, chỉ tính ca không sinh tháng nhuận, 1968–2100): Mệnh, Cục, 14 chính tinh, 9 phụ tinh chính và tuổi khởi đại hạn đều khớp. Chỉ lệch ở tứ hóa dòng Canh và Nhâm (lý do ở trên), cùng một ca iztro do lịch Trung Quốc lệch ngày (19/3/2019).

## Độ sáng sao (2026-11-22)
- Nguồn: bảng 「庙 旺 得地 利益 平和 不得地 落陷」 trong 紫微斗數全書/卷二 (Wikisource), chép nguyên văn vào `du-lieu/nguyen-van/quanshu_brightness_table.txt`. Gồm 14 chính tinh, Xương, Khúc, Lộc Tồn, Kình Dương, Đà La, Hỏa, Linh. Sao khác không có độ sáng.
- Bảng tự nhất quán: chi nào cũng đủ 14 chính tinh, Xương Khúc, Hỏa Linh; Lộc Tồn không ở Thìn Tuất Sửu Mùi, Kình Dương không ở Dần Thân Tỵ Hợi, Đà La không ở Tý Ngọ Mão Dậu.
- Đối chiếu iztro: 232/232 ô của bảng khớp; trên 382 lá số ngẫu nhiên, 7.640/7.640 độ sáng khớp. Vị trí Hỏa Linh (khi bật profile thứ cấp) khớp hết; Khôi Việt lúc đó lệch đúng ở can Bính, Đinh, Tân, là ba can đã đổi theo bản khắc ngày 22/12/2026.
- Chưa đối chiếu với bản quét gốc (`scan_verified: false`).

## Tạp diệu ngoài engine (2026-11-25)
- Lệnh an thêm các sao engine gốc không có, mỗi sao gắn `tier`. Lớp `TOAN_THU` gồm: vòng Bác Sĩ (12 sao, khởi từ Lộc Tồn, dương nam âm nữ thuận), Thiên Thương (Nô Bộc), Thiên Sứ (Tật Ách), Tam Thai, Bát Tọa (theo ngày sinh từ Tả Phù, Hữu Bật), Thiên Khốc, Thiên Hư, Giải Thần (theo chi năm), Tuần, Triệt, Mệnh chủ, Thân chủ. Nguyên văn từng bài an (紫微斗數全書/卷二, bản chép Wikisource) nằm trong output `chart.minor_star_profile.verses`.
- Chỗ để ngỏ: **Thân chủ tuổi Tý, Ngọ** (nguyên văn 「子午人火玲星」 không tách); **Tam Thai, Bát Tọa khi sinh tháng nhuận** (vì Tả Phù, Hữu Bật chưa an).
- **Nguyệt Đức lưu niên**: bản chép ghi 「月德星从子上起子」, tức trùng chính Thái Tuế, ngờ là chép sai. KHK dùng lối thông dụng khởi Tý tại Tỵ (cùng lối với Tân Biên) và ghi chú ngay trong output.
- **Phi thiên tam sát** (奏書, 將軍, 直符 lưu niên): bài chỉ cho nhóm ba cung theo tam hợp, không nói sao nào vào cung nào, nên chưa an.
- Tang Môn, Bạch Hổ, Điếu Khách, Quan Phù, Thiên Đức, Nguyệt Đức: Toàn Thư an theo **Thái Tuế lưu niên**, nên nằm ở `horoscope.luu_nien_sao`, không nằm trong lá số gốc.
- Đối chiếu (2026-11-25, chạy cục bộ): 551/551 ca không nhuận của bộ ca kiểm Nhật Nguyệt `ca-kiem/tu-vi.json` khớp cả 19 sao, Tuần và Triệt. `scan_verified: false` như các phần khác.
- Lớp `SACH_VIET` (chỉ khi `vn_stars: true`): 38 sao Toàn Thư không có bài an cho lá số gốc, an theo *Tử Vi Đẩu Số Tân Biên* (Vân Đằng Thái Thứ Lang): vòng Thái Tuế 12 sao, Thiên Đức, Nguyệt Đức, Thiên Không, Cô Thần, Quả Tú, Đào Hoa, Hoa Cái, Kiếp Sát, Phá Toái, Thiên Quan, Thiên Phúc, Lưu Hà, Thiên Trù, Lưu Niên Văn Tinh, Thiên La, Địa Võng, Thiên Tài, Thiên Thọ, Quốc Ấn, Đường Phù, Ân Quang, Thiên Quý, Thiên Y, Thiên Giải, Địa Giải, Đẩu Quân.
  - **Giới hạn nguồn:** KHK chưa có bản in Tân Biên. Bảng lấy theo phép an thông dụng và so với bảng an sao (có ghi số mục Tân Biên) trong mã nguồn mở của thư viện Nhật Nguyệt; 551/551 ca kiểm của thư viện đó khớp cả 38 sao. Đây là đối chiếu với **một** nguồn số hóa, chưa phải với sách in.
  - Dị bản đã ghi ở `note` của sao: Lưu Hà can Đinh, Canh (sách Trung Hoa đổi chỗ Thân, Thìn); Thiên Trù can Quý (Tuất hay Hợi); Thiên Quý (sách Việt đếm nghịch, sách Trung Hoa đếm thuận); Thiên Không (sao của sách Việt, khác 天空 của Toàn Thư).
  - Đối chiếu iztro 2.6.5 (2026-11-25, 600 lá số): 17 tạp diệu lớp này có ở iztro đều khớp 600/600, trừ đúng hai dị bản đã ghi (Thiên Trù can Quý, Thiên Quý). Chi tiết ở `docs/KIEM_CHUNG.md`.
  - Không gán cát hung cho các sao lớp này: KHK chưa có nguyên văn để trích. Chú giải trên web chỉ ghi cách an.
  - Sinh tháng nhuận: Thiên Y, Thiên Giải, Địa Giải, Đẩu Quân để ngỏ.

## Chưa hỗ trợ (fail-closed)
- Đổi dương lịch sang âm lịch trước 1900 hoặc sau 2100. Đây là external debt "Historical calendar table bytes". Người dùng có thể tự đưa ngày âm lịch; output sẽ ghi là chưa đối chiếu.
- Tháng nhuận: Mệnh và Thân tính theo tháng sau. Các sao phụ an theo tháng (Tả Phù, Hữu Bật, Thiên Hình, Thiên Diêu) để UNRESOLVED.
- Ranh giới ngày của giờ Tý: người dùng phải tự chọn.
- Lưu nguyệt, lưu nhật, lưu thời: chưa có operator.
- **Lưu niên tứ hóa:** đã tra bản chép Toàn Thư (3 quyển, 2026-11-22). Sách chỉ có bài an lưu Lộc, lưu Dương, lưu Đà (「安流禄流羊流陀诀 论流年太岁」) và có nhắc lưu Xương Khúc, **không có** bài an tứ hóa theo can năm xem. Ngày 2026-11-25 anh Quân yêu cầu thêm lưu niên tứ hóa. KHK chọn cách thông dụng của các phái về sau (iztro cũng vậy): áp bảng tứ hóa sinh niên của KHK cho can năm xem, vì Toàn Thư an lưu Lộc, Dương, Đà đúng theo kiểu này (「假如己丑流年流禄在午、流羊在未、流陀在巳」). Output ghi `rule_type: COMMON_PRACTICE_BY_ANALOGY`; năm xem can Canh, Nhâm, Tân có lưu ý dị bản `TU_HOA_VARIANT_LUU_NIEN`. Khi luận phải nói rõ đây không phải bài của Toàn Thư.
- Thiên Khôi, Thiên Việt, Hỏa Tinh, Linh Tinh: mặc định chỉ báo cặp cung theo nguyên văn. Chỉ khi người dùng bật `secondary_aux_profiles: true` thì CLI mới an sao theo profile thứ cấp của engine (`OLD_VERSE_ORDERED_PRACTITIONER_V1`: chữ đầu là Khôi; `REINTERPRETED_HOUR_ADVANCE_SECONDARY_V1`: Hỏa Linh khởi ở cặp cung rồi đi theo giờ sinh). Output ghi `profile` trên từng sao và cảnh báo `SECONDARY_AUX_PROFILE_ENABLED`.
- Profile Giới Lan 1581: bị chặn. Đây là external debt "Jielan 1581 direct primary witness".
- Giờ mặt trời thực: chưa hiệu chỉnh, CLI dùng giờ đồng hồ địa phương.

Khi người dùng hỏi tới các phần trên, nói thẳng rằng KHK chưa hỗ trợ và vì sao. Không tự lấy bảng từ nguồn khác để bù.

## Bảo mật
Ngày giờ sinh là dữ liệu cá nhân. Không lưu file input/output ra ngoài thư mục tạm, và không đưa ngày giờ sinh vào log hay commit.
