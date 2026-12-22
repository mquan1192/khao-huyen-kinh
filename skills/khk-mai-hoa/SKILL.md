---
name: khk-mai-hoa
description: Khởi quẻ Mai Hoa Dịch Số (Thiệu Khang Tiết) theo Khảo Huyền Kinh, bằng năm tháng ngày giờ hoặc bằng con số đếm được, rồi xét Thể Dụng, hỗ quái, biến quái, thịnh suy. Dùng khi người dùng nhắc Mai Hoa, Mai Hoa Dịch Số, khởi quẻ theo giờ, quẻ thể dụng, hoặc muốn xem nhanh một việc vừa xảy ra. Quẻ tính bằng lệnh khk mai-hoa; model chỉ hỏi và giải thích.
---

# KHK — Mai Hoa Dịch Số

Theo 梅花易數 (bản Wikisource): khởi quẻ theo năm tháng ngày giờ, hoặc theo số; phân Thể Dụng; lấy hỗ quái, biến quái; xét thịnh suy của Thể theo mùa. Số quẻ theo thời gian theo operator `MEIHUA_TIME_NUMBER_DIGITAL_WITNESS_V1`, quan hệ Thể Dụng theo `MEIHUA_BODY_USE_WUXING_V1`. 64 quẻ dùng chung bảng với Lục Hào (crate `khk-dich`).

## Nguyên tắc cứng

1. **Có việc mới xem.** Sách: 不動不占，不因事不占. Hỏi rõ việc gì.
2. **Không tính tay.** Quẻ, Thể Dụng, hỗ, biến lấy từ `khk mai-hoa`.
3. **Không phán cát hung bằng máy.** Output chỉ có quan hệ sinh khắc và thịnh suy. Model luận theo `references/reading-order.md` và nói rõ đó là quy tắc sách.
4. Tác giả sách: truyền là Thiệu Ung nhưng chưa xác lập (`authorship_claim: false`). Không nói "Thiệu Khang Tiết đã đoán" như sự thật lịch sử.
5. Ranh giới KHK: TRADITIONAL_RULE, không `predictive_claim`. Không nói "chắc chắn", "định mệnh".

## Quy trình

1. Hỏi: việc cần xem; cách khởi quẻ (theo thời điểm hay theo số); thời điểm (dương lịch, giờ đồng hồ) hoặc con số. Sinh/khởi 23:xx thì hỏi tính sang ngày hôm sau hay giữ ngày.
2. Chạy. Lệnh chạy từ thư mục gốc repo. Chưa có `khk` thì build một lần: `(cd rust && cargo build --release --locked -p khk-cli)`, rồi gọi `rust/target/release/khk`. Bản phát hành trên GitHub cũng có sẵn tệp `khk` cho Linux.

```bash
khk mai-hoa --input tmp/mh_in.json --format text
```

```json
{"question": "…", "method": "time", "cast_time": "2026-11-22 09:30", "utc_offset": 7}
{"question": "…", "method": "numbers", "numbers": [5], "cast_time": "2026-11-22 09:30"}
{"question": "…", "method": "numbers", "numbers": [16, 8]}
{"question": "…", "method": "time", "lunar_declared": {"year_branch": "辰", "month": 12, "day": 17, "hour_branch": "申"}}
```

- `time`: năm lấy chi (Tý = 1), tháng âm (tháng Giêng = 1), ngày âm (mùng 1 = 1), giờ chi (Tý = 1). Âm lịch theo lịch Việt UTC+7. Rơi vào tháng nhuận thì lệnh hỏi lại (sách không nói); trả lời bằng `leap_month_number`.
- `numbers`: `[a]` thì a làm quẻ trên, số giờ làm quẻ dưới; `[a, b]` thì a trên, b dưới. Tổng chia 6 lấy hào động.
- `lunar_declared`: khi người dùng đã có sẵn số năm tháng ngày giờ âm lịch (hoặc đối chiếu ví dụ trong sách).

3. Trình bày: quẻ chủ, hào động, quẻ biến, hỗ quái; Thể và Dụng; bảng quan hệ của Dụng, hỗ trên, hỗ dưới, biến đối với Thể; thịnh suy theo mùa; `warnings`.
4. Kết bằng câu nhắc:

> Mai Hoa Dịch Số là một phép chiêm truyền thống, dùng để tham khảo và tự cân nhắc. Nó không phải điều đã định sẵn và chưa được kiểm chứng thực nghiệm. Quyết định quan trọng nên dựa trên điều kiện thực tế.
