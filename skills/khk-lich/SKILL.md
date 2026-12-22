---
name: khk-lich
description: Tra 24 tiết khí, tháng tiết, lập tứ trụ Bát Tự và tính số ngày tới tiết để khởi đại vận theo Khảo Huyền Kinh. Dùng khi cần trụ năm, tháng, ngày, giờ, giờ giao tiết, Lập Xuân, hoặc khi skill khác (Bát Tự, Kỳ Môn, Trạch Nhật) cần lịch tiết khí. Mọi phép tính chạy bằng lệnh khk lich; model chỉ hỏi và giải thích.
---

# KHK — Lịch tiết khí và tứ trụ

Lớp lịch dùng chung cho mọi môn. Bảng tiết khí lấy từ JPL DE440s, xem `du-lieu/thien-van/PROVENANCE-lich.md`.

## Nguyên tắc cứng

1. **Hỏi trước, không tự điền.** Cần ngày giờ sinh theo giờ đồng hồ nơi sinh. Sinh trước 1976 phải hỏi múi giờ (miền Nam dùng UTC+8 tới 1975). Sinh 23:xx phải hỏi quy tắc giờ Tý muộn (`next_day` hay `same_day`).
2. **Không tính tay.** Trụ và giờ tiết chỉ lấy từ `khk lich`. Lỗi thì báo mã lỗi, không tính nhẩm.
3. **Năm đổi ở Lập Xuân, tháng đổi ở tiết**, không theo Tết hay mùng 1 âm lịch. Nói rõ điều này khi người dùng thắc mắc vì sao khác lịch âm.
4. **Ca biên:** sinh cách giờ giao tiết dưới 10 phút thì nói rõ trụ tháng (và trụ năm nếu là Lập Xuân) nhạy với sai số giờ sinh.
5. **Chưa hỗ trợ giờ Mặt Trời thực.** Output ghi `true_solar_time: NOT_APPLIED`.
6. Output là `TRADITIONAL_RULE`, không có `predictive_claim`.

## Lệnh

Lệnh chạy từ thư mục gốc repo. Chưa có `khk` thì build một lần: `(cd rust && cargo build --release --locked -p khk-cli)`, rồi gọi `rust/target/release/khk`. Bản phát hành trên GitHub cũng có sẵn tệp `khk` cho Linux.

```bash
echo '{"action":"pillars","birth_time":"1990-05-15 14:30","utc_offset":7}' | khk lich --input -
echo '{"action":"dayun_jie","birth_time":"1990-05-15 14:30","sex":"male"}' | khk lich --input -
echo '{"action":"terms","year":2026}' | khk lich --input -
```

`dayun_jie` trả `days_to_relevant_jie` và `year_polarity` để đưa thẳng vào `dayun_start_k2.start_age` của Bát Tự (profile Uyên Hải, 3 ngày = 1 năm).
