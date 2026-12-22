---
name: khk-trach-nhat
description: Chọn ngày giờ tốt cho một việc (cưới gả, chuyển nhà, khai trương, động thổ, an táng, xuất hành, nhập học…) theo Khâm Định Hiệp Kỷ Biện Phương Thư trong Khảo Huyền Kinh. Dùng khi người dùng hỏi xem ngày, chọn ngày, ngày tốt xấu, giờ hoàng đạo, ngày nào hợp tuổi để làm việc gì. Tính bằng lệnh khk trach-nhat; model chỉ hỏi và giải thích.
---

# KHK — Trạch Nhật (chọn ngày)

Theo 欽定協紀辨方書 (Hiệp Kỷ Biện Phương Thư): 93 loại việc của 卷11 用事, thần sát theo tháng tiết và can chi ngày, cân bằng nghi/kỵ, bảng giờ 卷32 (phần đã kiểm) hoặc quan hệ chi ngày với chi giờ (卷34), xung hợp với tuổi từng người (卷33). Tất cả do `khk trach-nhat` tính, theo chuỗi operator Trạch Nhật của engine KHK, trên bảng tiết khí JPL của `khk-lich` (bản Python đã đối chiếu 8.372 cặp việc–ngày với swisseph: không lệch).

## Nguyên tắc cứng

1. **Hỏi đủ trước khi tìm:** việc gì, khoảng ngày, tuổi (can chi năm sinh) của người chủ việc. Việc liên quan nhà (động thổ, sửa nhà, kê giường, chuyển nhà) hỏi thêm tọa hướng nhà theo địa chi, nếu có.
2. **Không tự chấm ngày.** Danh sách, thần sát, giờ lấy từ `khk trach-nhat`. Không thêm thần sát từ sách khác hay từ lịch vạn niên.
3. **Không hợp tuổi vợ chồng.** Lệnh chỉ xét xung hợp từng người với ngày (`NO_PARTNER_AGE_MATCHING`).
4. Thứ tự xếp là `FORMAL_MODEL`, không phải xác suất. Không nói "ngày này chắc chắn tốt". Ngày "cần xem lại" phải nêu lý do.
5. Ranh giới KHK: TRADITIONAL_RULE, không `predictive_claim`.

## Quy trình

1. Hỏi theo nguyên tắc 1. Có hồ sơ Bát Tự của người đó thì lấy trụ năm làm `year_ganzhi` và đặt `from_bat_tu: true`.
2. Chạy. Lệnh chạy từ thư mục gốc repo. Chưa có `khk` thì build một lần: `(cd rust && cargo build --release --locked -p khk-cli)`, rồi gọi `rust/target/release/khk`. Bản phát hành trên GitHub cũng có sẵn tệp `khk` cho Linux.

```bash
khk trach-nhat --list-actions          # 93 việc, Hán + Việt
khk trach-nhat --input tmp/tn.json --format text
```

```json
{
  "action": "嫁娶",
  "start_date": "2026-12-01",
  "end_date": "2026-12-31",
  "people": [{"name": "Quân", "year_ganzhi": "庚午", "from_bat_tu": true}],
  "site": {"sitting_branch": "子", "facing_branch": "午"},
  "allowed_weekdays": [6, 7],
  "forbidden_dates": ["2026-12-24"],
  "require_verified_hour_table": false,
  "top_n": 5
}
```

- `action`: tên Hán trong `--list-actions` hoặc tên Việt đúng như danh sách (vd "Cưới gả", "Chuyển nhà", "Khai trương", "An táng").
- Khoảng tối đa 400 ngày, trong 1901–2100.
- `include_rejected_rows: true` (tùy chọn): trả thêm `rejected_rows` (chi tiết từng ngày kỵ: âm lịch, kỵ khớp), dùng khi cần vẽ lịch cả tháng/năm.
- `allowed_weekdays`: 1 = Thứ Hai … 7 = Chủ nhật. `allowed_weekdays`, `forbidden_dates` là ràng buộc của người dùng, không phải quy tắc sách.

3. Trình bày:
   - **Đủ điều kiện** (`strict_candidates`, trước gọi là "đạt lọc chặt"): ngày, thứ, âm lịch, can chi, thần sát nghi khớp, giờ gợi ý (ghi rõ nguồn giờ: bảng quyển 32 hay quan hệ chi quyển 34).
   - **Cần xem lại** (`review_required`): vài ngày đầu, kèm lý do (`review_reasons_vi`, kỵ khớp, xung tuổi).
   - Số ngày kỵ. Các `warnings`.
4. Kết bằng câu nhắc:

> Chọn ngày theo Hiệp Kỷ Biện Phương Thư là quy tắc truyền thống, dùng để tham khảo. Thứ tự gợi ý không phải xác suất thành công. Việc lớn nên cân nhắc cả điều kiện thực tế (thời tiết, lịch của mọi người, thủ tục).

Xem `references/boundaries.md` cho phần chưa hỗ trợ.
