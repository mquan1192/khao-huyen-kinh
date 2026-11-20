# Ranh giới KHK cho Tử Vi

## Tầng nhận thức
Mọi kết quả từ `tuvi_cli.py` thuộc tầng `TRADITIONAL_RULE`, tức là tái hiện quy tắc truyền thống theo profile nguồn đã ghi rõ.
- `SOFTWARE TEST PASS ≠ EMPIRICAL VALIDATION`: test đạt chỉ chứng minh code chạy đúng quy tắc đã chọn, không chứng minh quy tắc đó đúng với đời thực.
- `REPRODUCIBLE_RULE ≠ EMPIRICALLY_VALID_FORECAST`: tính lại ra cùng kết quả không có nghĩa là dự báo đúng.
- Không lấy đa số giữa các trường phái để "chốt" kết quả. Không bịa công thức để lấp chỗ trống.

## Profile engine đang dùng
| Phần | Profile | Ghi chú |
|---|---|---|
| Lịch | `VN_AMLICH_UTC7_V1` | Lịch Việt Nam, áp dụng 1968–2100. Có thể lệch một ngày so với lịch Trung Quốc (ví dụ 19/3/2019) |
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
| | | Dương, Vũ, **Đồng**, **Tướng** | Một số người theo Phi Tinh; một bản số hóa Toàn Thư bị KHK nghi là chép sai |
| Nhâm | Lương, Tử, **Phủ**, Vũ (「壬梁紫府武」) | Lương, Tử, **Tả Phù**, Vũ | iztro, Nhật Nguyệt, phần lớn sách và phần mềm Việt |
| Tân | Cự, **Dương**, Khúc, Xương | Cự, **Lương**, Khúc, Xương | Chỉ có trong bản số hóa *Tân Biên*, chưa đối chiếu với bản in (theo Nhật Nguyệt) |

Ghi chú:
- Bản Đạo Tạng 1607 không có bảng tứ hóa. Vì vậy chọn bản nào là chọn phái, không phải sửa lỗi.
- Ở can Canh, bản của KHK cũng là bản của iztro và *Tân Biên*. Điểm KHK khác số đông thực ra nằm ở **can Nhâm**.
- Khi người dùng sinh năm Canh, Nhâm hoặc Tân, CLI có cảnh báo `TU_HOA_VARIANT`. Model phải nêu rõ phái đang dùng và dòng dị bản.
- Muốn đưa một dị bản thành profile chạy được thì phải qua quy trình nạp nguồn của KHK, có nhân chứng gốc. Không tự đổi bảng ở tầng skill.

### Khác biệt khác giữa các phái (cũng chỉ ghi chú)
Lấy từ `docs/schools.md` của Nhật Nguyệt. KHK chưa có profile cho các mục này:
- **Thiên Khôi, Thiên Việt cho can Canh:** *Tân Biên* đặt ở Ngọ và Dần; Toàn Thư và *Đẩu Số Tinh Thành* đặt ở Sửu và Mùi. Engine KHK hiện chưa an hai sao này trong lá số gốc.
- **Chiều vòng Tràng Sinh:** *Tân Biên* theo âm dương năm và giới tính; Toàn Thư chỉ theo giới tính. KHK theo Toàn Thư.
- **Cung khởi đại hạn đầu tiên:** *Tân Biên* khởi từ cung Mệnh; Toàn Thư khởi từ cung kế bên. KHK đang dùng profile vận hành phổ biến là khởi từ Mệnh (`COMMON_BUREAU_AGE_DECADAL_PROFILE_V1`), và engine có ghi rõ profile này không phải nguyên văn Toàn Thư.
- **Độ sáng sao:** sách Việt dùng 5 bậc, iztro dùng 7 bậc. KHK chưa có operator độ sáng.

## Đối chiếu độc lập (2026-11-20, chạy cục bộ, không đưa dữ liệu ngoài vào repo)
- Lịch `VN_AMLICH_UTC7_V1`: khớp 4.004/4.004 ca đổi dương sang âm và mọi ngày âm hợp lệ khi đổi âm sang dương trong bộ ca kiểm Nhật Nguyệt `ca-kiem/am-lich.json` (1968–2100, UTC+7). Khác biệt duy nhất là về chủ ý: Nhật Nguyệt tự cuộn sang ngày khác khi gặp tháng nhuận không tồn tại hoặc ngày 30 của tháng thiếu, còn KHK từ chối.
- Lá số (551 ca Nhật Nguyệt, 52 ca iztro, chỉ tính ca không sinh tháng nhuận, 1968–2100): Mệnh, Cục, 14 chính tinh, 9 phụ tinh chính và tuổi khởi đại hạn đều khớp. Chỉ lệch ở tứ hóa dòng Canh và Nhâm (lý do ở trên), cùng một ca iztro do lịch Trung Quốc lệch ngày (19/3/2019).

## Chưa hỗ trợ (fail-closed)
- Đổi dương lịch sang âm lịch trước 1968 hoặc sau 2100. Đây là external debt "Historical calendar table bytes". Người dùng có thể tự đưa ngày âm lịch; output sẽ ghi là chưa đối chiếu.
- Tháng nhuận: Mệnh và Thân tính theo tháng sau. Các sao phụ an theo tháng (Tả Phù, Hữu Bật, Thiên Hình, Thiên Diêu) để UNRESOLVED.
- Ranh giới ngày của giờ Tý: người dùng phải tự chọn.
- Lưu nguyệt, lưu nhật, lưu thời, lưu niên tứ hóa, độ sáng sao: chưa có operator.
- Thiên Khôi, Thiên Việt, Hỏa Tinh, Linh Tinh: chưa có trong natal envelope hiện tại.
- Profile Giới Lan 1581: bị chặn. Đây là external debt "Jielan 1581 direct primary witness".
- Giờ mặt trời thực: chưa hiệu chỉnh, CLI dùng giờ đồng hồ địa phương.

Khi người dùng hỏi tới các phần trên, nói thẳng rằng KHK chưa hỗ trợ và vì sao. Không tự lấy bảng từ nguồn khác để bù.

## Bảo mật
Ngày giờ sinh là dữ liệu cá nhân. Không lưu file input/output ra ngoài thư mục tạm, và không đưa ngày giờ sinh vào log hay commit.
