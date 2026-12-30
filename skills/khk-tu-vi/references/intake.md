# Hỏi đầu vào (intake)

Mục tiêu là có đủ dữ liệu để lập lá số với ít câu hỏi nhất. Mỗi lượt hỏi 1–4 câu, câu nào làm thay đổi lá số thì hỏi trước.

## Lượt 1 — câu hỏi cốt lõi
1. Lần này anh/chị muốn xem gì: tổng quan, sự nghiệp, tình cảm, tài chính, một năm cụ thể, hay đối chiếu lá số đã có?
2. Anh/chị đã có lá số lập sẵn chưa (ảnh chụp, phần mềm, thầy lập)? Nếu có, gửi kèm và cho biết lá số đó lập bằng gì.
3. Ngày sinh là **dương lịch hay âm lịch**? Cho em ngày, tháng, năm.
4. Sinh lúc mấy giờ mấy phút, và giới tính khi sinh là nam hay nữ?

## Lượt 2 — chỉ hỏi khi rơi vào trường hợp tương ứng
| Tình huống | Câu hỏi |
|---|---|
| Sinh 23:00–23:59 | "Sinh sau 23 giờ thì anh/chị muốn tính sang ngày hôm sau (cách phổ biến) hay giữ ngày cũ? Nếu đã quen theo một phần mềm hay thầy nào thì em theo cách đó." → `late_zi_rule` |
| Đưa ngày âm lịch | "Tháng đó có phải tháng nhuận không?" → `is_leap_month` |
| Chỉ nhớ giờ đại khái ("sáng sớm", "khoảng 3 giờ") | "Khoảng giờ đó rộng tới đâu?" → chạy CLI cho từng giờ chi ứng viên rồi so sánh |
| Sinh ở nước ngoài | "Sinh ở thành phố hay nước nào?" → `utc_offset`, và báo trước rằng ngày âm vẫn tính theo lịch Việt Nam |
| Sinh trước 1968, hoặc ở miền Nam trước 30/04/1975 | Không cần hỏi thêm: 1900–1967 đổi lịch theo UTC+8. Nói kèm lưu ý `LUNAR_PRE1968_UTC8`; người sinh ở miền Nam 1968–1975 thì đọc lưu ý `LICH_MIEN_NAM_1968_1975`; nếu gia đình có ngày âm ghi sẵn (gia phả, lá số cũ) thì so lại |
| Hỏi về một năm | "Anh/chị muốn xem năm nào (năm âm lịch)?" → `query_year` |

## Không làm
- Không tự lấy giờ Ngọ hoặc giờ Tý khi người dùng không nhớ giờ sinh.
- Không đoán giới tính từ tên.
- Không tự chọn `next_day` cho người sinh 23:xx.
- Không gửi một bảng câu hỏi dài cho người dùng tự điền.

## Giờ không chắc
- Nếu giờ sinh lệch quá ranh giới giờ chi (ví dụ 14:55 nằm sát ranh Mùi/Thân), CLI sẽ báo `HOUR_BOUNDARY_SENSITIVE`. Khi đó chạy cả hai giờ chi.
- Trình bày phần **giống nhau** giữa các bản trước (đó là phần đáng tin hơn), rồi mới tới phần **khác nhau**.
- Có thể gợi ý người dùng nhớ lại vài sự kiện đã qua để tự đối chiếu, nhưng không dùng sự kiện đó để "chốt" giờ thay họ. KHK không đưa ra nhận định dự báo.
