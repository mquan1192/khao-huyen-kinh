# Ranh giới KHK cho Bát Tự

| Phần | Trạng thái | Lý do |
|---|---|---|
| Tứ trụ, tiết khí | Có, đối chiếu lunar-python 20.000/20.000 | `skills/khk-lich`, JPL DE440s |
| Tàng can | Có | 淵海子平「又地支藏遁歌」; bản khí = can cùng hành với chi (quy ước KHK). Thứ tự khí phụ theo bài ca, khác thứ tự 中氣/餘氣 của vài phần mềm (ví dụ chi Mùi) |
| Thập thần | Có | Engine `YUANHAI_TENGOD_V1` |
| Nguyệt lệnh | Một phần | Engine `ZIPING_MONTH_COMMAND_V1` mới có quy tắc cho 正官, 財, 食神, 七殺 |
| Vượng nhược | Không tự tính | `DITIANSUI_STRENGTH_V1` chỉ nhận trạng thái do người khai |
| Dụng thần, hỷ kỵ | Không tự định | `NO_UNIVERSAL_USEFUL_GOD`; mỗi phái định khác nhau |
| Điều hậu (Cùng Thông Bảo Giám) | Chưa có | Engine ghi `BLOCKED_BY_SOURCE_PROFILE_EXTRACTION` |
| Thông quan | Chưa đưa vào CLI | Engine có `DITIANSUI_TONGGUAN_V1` (một phần, cặp Kim–Mộc bị chặn vì dị bản) |
| Đại vận | Có, đối chiếu lunar-python 3.000/3.000 | `YUANHAI_DAYUN_START_K2`, tuổi khởi vận giữ phần lẻ, lệch lunar-python tối đa 0,04 năm do cách làm tròn |
| Hành vận, giao vận | Chỉ khi có hỷ kỵ khai báo | `ZIPING_ZHENQUAN_XINGYUN_K2`, `BAZI_TIMING_OVERLAY_K2`, không có xác suất |
| Nạp âm | Có, khớp lunar-python 60/60 | `bo_sung.py`, 三命通會 卷一 「释六十甲子性质吉凶」. Cặp 甲申乙酉 sách gọi 井泉水, lịch Việt và lunar-python gọi 泉中水 (Tuyền Trung Thủy) |
| Thập nhị trường sinh | Có, khớp lunar-python 94.768/94.768 lượt | 三命通會 卷二: can dương thuận, can âm nghịch (阳生阴死), Mậu theo Bính, Kỷ theo Đinh. Dị bản: Thổ theo Thủy; can âm đi cùng chiều can dương |
| Tuần không, Triệt Lộ | Có, khớp lunar-python 60/60 | 三命通會 卷三 「论空亡」. Triệt Lộ chỉ xét giờ theo can ngày |
| Hợp xung hình hại | Có | 三命通會 卷二: can hợp, lục hợp, tam hợp (phải đủ ba chi, không báo bán hợp), lục xung, tam hình, tự hình, lục hại. Chưa có tam hội, phá |
| Thần sát | 14 sao có bài an trong 三命通會 卷二, 卷三, thêm Thiên Đức theo 神峰通考, 星學大成, 協紀辨方書 (bốn sách trùng nhau, xem `docs/DOI_CHIEU_SACH.md`) | Thiên Ất, Lộc, Dương Nhận (chỉ can dương), Kim Dư, Dịch Mã, Tướng Tinh, Hoa Cái, Hàm Trì, Kiếp Sát, Vong Thần, Cô Thần, Quả Tú, Thiên Đức, Nguyệt Đức, Không Vong. Chỉ nêu an ở trụ nào, không phán cát hung |
| Văn Xương, Học Đường, Từ Quán, Thái Cực, Tam Kỳ, Nguyên Thần, Thiên La Địa Võng | Chưa an | Bài 「文昌贵」 hỏng chữ; các sao còn lại cần đối thêm bản khác |
| Cung mệnh, thai nguyên | Chưa có | Việc của giai đoạn sau |
| Giờ Mặt Trời thực | Chưa có | Dùng giờ đồng hồ |
