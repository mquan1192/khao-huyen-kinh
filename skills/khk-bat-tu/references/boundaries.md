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
| Thần sát, nạp âm, cung mệnh, thai nguyên | Chưa có | Việc của giai đoạn sau |
| Giờ Mặt Trời thực | Chưa có | Dùng giờ đồng hồ |
