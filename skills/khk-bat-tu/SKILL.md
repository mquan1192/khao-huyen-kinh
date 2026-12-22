---
name: khk-bat-tu
description: Lập và giải thích lá số Bát Tự (Tứ Trụ, Tử Bình) theo Khảo Huyền Kinh. Dùng khi người dùng nhắc tới Bát Tự, Tứ Trụ, can chi ngày sinh, nhật chủ, thập thần, tàng can, nguyệt lệnh, cách cục, đại vận, lưu niên, hoặc muốn xem vận theo Bát Tự. Mọi phép tính chạy bằng lệnh khk bat-tu trên lịch tiết khí JPL; model chỉ hỏi và giải thích.
---

# KHK — Bát Tự

Lớp dùng của Khảo Huyền Kinh cho Bát Tự. Lịch lấy từ `skills/khk-lich`; thập thần, nguyệt lệnh, cường nhược, đại vận, hành vận theo các operator Run22504–28104 của engine KHK, kết quả khớp bản Python đã niêm phong.

Nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại và 15 thần sát tính theo Tam Mệnh Thông Hội quyển 1 đến 3 (phần bổ sung ngoài engine gốc, có câu trích trong `ruleset.bo_sung.source`). Những chỗ các sách chép khác nhau (Thiên Ất, Dương Nhận, trường sinh của Thổ, Thiên Đức...) đã đối chiếu chín bộ sách, lấy cách nhiều sách trùng nhất: `docs/DOI_CHIEU_SACH.md`.

Đọc khi cần:
- `references/intake.md`: hỏi gì trước khi lập.
- `references/reading-order.md`: thứ tự giải thích và cách nói.
- `references/boundaries.md`: những gì KHK không làm, và vì sao.

## Nguyên tắc cứng

1. **Hỏi trước, không tự điền.** Thiếu ngày giờ sinh dương lịch hoặc giới tính thì hỏi. Sinh trước 1976 phải hỏi múi giờ. Sinh 23:xx phải hỏi quy tắc giờ Tý muộn. Lệnh trả `ask_user` thì hỏi đúng các câu đó.
2. **Không tính tay.** Trụ, tàng can, thập thần, đại vận chỉ lấy từ `khk bat-tu`. Lệnh báo lỗi thì nói rõ mã lỗi, không tính nhẩm thay.
3. **Không tự phán vượng nhược, không tự định dụng thần.** KHK không có "dụng thần phổ quát" (`NO_UNIVERSAL_USEFUL_GOD`). `element_tally_raw` chỉ là đếm thô. Chỉ khi người dùng hoặc thầy của họ khai `strength_state` / `natal_xiji` thì mới nói hướng hỷ kỵ, và phải nói rõ là theo khai báo đó.
4. **Nói theo sách, không nói chắc.** Mỗi nhận xét gắn với profile (`YUANHAI_*`, `ZIPING_*`, `DITIANSUI_*`) và sách trong `du-lieu/so-nguon/works.yaml`. Không nói "chắc chắn", "định mệnh", không đưa xác suất.
4a. **Thần sát và hợp xung chỉ là dữ kiện.** Nói sao an ở trụ nào, cặp nào hợp hay xung, kèm câu sách. Không tự phán cát hung, không cộng trừ điểm. Các dị bản đã chọn nằm trong `ruleset.bo_sung.variants`, sao chưa an nằm trong `not_placed`.
5. **Ca biên phải nói ra:** `BORN_NEAR_JIE`, `MONTH_COMMAND_*`, `TRUE_SOLAR_TIME_NOT_APPLIED` trong `warnings`.
6. **Chỉ tiếng Việt** khi giải thích; giữ chữ Hán của can chi, thập thần trong ngoặc khi cần.

## Lệnh

Lệnh chạy từ thư mục gốc repo. Chưa có `khk` thì build một lần: `(cd rust && cargo build --release --locked -p khk-cli)`, rồi gọi `rust/target/release/khk`. Bản phát hành trên GitHub cũng có sẵn tệp `khk` cho Linux.

```bash
echo '{"birth_time":"1990-05-15 14:30","sex":"nam","utc_offset":7,"query_year":2026}' \
  | khk bat-tu --input -
```

Trường tùy chọn: `late_zi_rule` (`next_day` | `same_day`), `query_year`, `strength_state` (`STRONG` | `WEAK` | `EXTREME_STRONG` | `EXTREME_WEAK`), `natal_xiji` (`{"profile_id", "favorable_tokens", "unfavorable_tokens"}`; token là can, chi, can chi, hành `WOOD/FIRE/EARTH/METAL/WATER` hoặc thập thần chữ Hán).
