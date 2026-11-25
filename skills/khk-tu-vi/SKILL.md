---
name: khk-tu-vi
description: Lập và luận giải lá số Tử Vi Đẩu Số theo Khảo Huyền Kinh. Dùng khi người dùng nhắc tới Tử Vi, lá số, cung Mệnh/Thân, chính tinh, tứ hóa, đại hạn, tiểu hạn, lưu niên, hoặc muốn xem vận mệnh/sự nghiệp/tình cảm theo Tử Vi. Mọi phép an sao chạy bằng scripts/tuvi_cli.py trên engine KHK đã niêm phong; model chỉ hỏi và giải thích.
---

# KHK — Tử Vi Đẩu Số

Skill này là lớp dùng của Khảo Huyền Kinh V0.26.0-RC1 cho Tử Vi. Engine (Run4304–4554, niêm phong trong Run42854) quyết định lá số; skill quyết định **hỏi gì, gọi gì, nói gì và không được nói gì**.

Đọc khi cần:
- `references/intake.md` — câu hỏi đầu vào và cách xử lý thiếu/mơ hồ.
- `references/reading-order.md` — thứ tự luận giải, tam phương tứ chính, cách nói.
- `references/boundaries.md` — ranh giới nhận thức KHK, các phần engine chưa hỗ trợ.

## Nguyên tắc cứng

1. **Hỏi trước, không tự điền.** Thiếu ngày giờ sinh, giới tính, loại lịch, hoặc quy tắc giờ Tý (sinh 23:xx) thì hỏi, không đoán mặc định.
2. **Không an sao bằng tay.** Lá số chỉ lấy từ `tuvi_cli.py`. Script lỗi hay không chạy được thì nói rõ, không tính nhẩm thay.
3. **Không sửa output.** Không thêm sao, không "chỉnh" vị trí. Thấy lạ thì báo người dùng. Khi nhắc tới một tạp diệu trong `minor_stars`, nói rõ lớp nguồn của nó (`tier`).
4. **Ranh giới KHK:** output là `TRADITIONAL_RULE`. Không có `empirical_claim`, không có `predictive_claim`. Không nói "chắc chắn", "định mệnh", "không tránh được".
5. **Nói rõ quy ước đã dùng** (`ruleset`) và mọi `warnings` liên quan trước khi luận.
6. Sức khỏe, pháp lý, tài chính: chỉ nêu góc nhìn lá số, kèm khuyên hỏi chuyên gia thực tế. Không luận thọ yểu.

## Quy trình

### Bước 0 — Xác định nhu cầu
Hỏi người dùng muốn gì: giải thích thuật ngữ, lập lá số mới, xem lại lá số đã có, xem một chủ đề cụ thể (sự nghiệp, tình cảm, tài chính), hay xem một năm. Nếu họ hỏi nhiều thứ cùng lúc, mời họ chọn 1–2 trọng tâm. Chỉ hỏi kiến thức thì trả lời luôn, không lập lá số.

### Bước 1 — Thu thập đầu vào
Theo `references/intake.md`. Mỗi lượt hỏi tối đa 1–4 câu, ưu tiên câu làm thay đổi lá số.

### Bước 2 — Chạy CLI
Ghi input JSON, chạy từ thư mục gốc repo:

```bash
python skills/khk-tu-vi/scripts/tuvi_cli.py --input tmp/tuvi_in.json --output tmp/tuvi_out.json
```

Input:

```json
{
  "calendar_type": "solar | lunar",
  "birth_time": "YYYY-MM-DD HH:MM",
  "gender": "nam | nữ",
  "is_leap_month": false,
  "late_zi_rule": "next_day | same_day",
  "utc_offset": 7,
  "birth_time_uncertainty_minutes": 0,
  "query_year": 2026
}
```

- `late_zi_rule` **bắt buộc** khi sinh 23:00–23:59. Engine KHK để ranh giới ngày của Tử Vi ở trạng thái UNRESOLVED, nên người dùng phải tự chọn.
- `is_leap_month` chỉ dùng khi `calendar_type = lunar`.
- `query_year` (năm âm lịch) là tùy chọn, dùng để lấy đại hạn, tiểu hạn, lưu niên và Đẩu Quân.
- Giờ sinh không chắc: chạy riêng cho từng giờ ứng viên rồi so sánh, không chọn giùm.
- `secondary_aux_profiles` (mặc định `false`): chỉ bật khi người dùng muốn xem vị trí Thiên Khôi, Thiên Việt, Hỏa Tinh, Linh Tinh theo profile thứ cấp. Mặc định CLI chỉ báo cặp cung theo nguyên văn Toàn Thư.
- `vn_stars` (mặc định `false`): bật khi người dùng muốn lá số đủ sao kiểu sách Việt. CLI an thêm 38 sao lớp `SACH_VIET` (vòng Thái Tuế, Đào Hoa, Cô Thần, Quả Tú, Ân Quang, Thiên Quý, Thiên Quan, Thiên Phúc...). Các sao này không có bài an trong Toàn Thư; khi luận phải nói rõ là theo sách Việt, và đọc `note` nếu có (chỗ sách Trung Hoa an khác).
- Không cần cài thêm gì: chỉ dùng thư viện chuẩn của Python 3.10+ và engine trong `artifact/ENGINE`.

Output `ok: false` sẽ có `error.code` và `ask_user`. Hỏi người dùng đúng các câu trong `ask_user` rồi chạy lại.

| Trường | Dùng để |
|---|---|
| `calendar` | Đối chiếu dương lịch và âm lịch (theo lịch Việt Nam UTC+7), giờ chi, có sang ngày hay không |
| `ruleset` | Nói rõ quy ước đã dùng: lịch, ranh giới giờ/ngày, tháng nhuận, profile engine |
| `chart.menh / than / cuc` | Cung Mệnh, cung Thân (cư cung nào), Cục |
| `chart.year_sihua` | Tứ hóa năm sinh |
| `chart.palaces[]` | 12 cung: can chi, chính tinh, phụ tinh (kèm hóa và `brightness` 7 bậc theo Toàn Thư), Tràng Sinh, đại hạn, `tam_phuong_tu_chinh` |
| `chart.palaces[].minor_stars` | Tạp diệu và vòng Bác Sĩ, an ngoài engine bởi `sao_phu.py`. Mỗi sao có `tier` (lớp nguồn): `TOAN_THU` là có bài an trong Toàn Thư quyển 2; `SACH_VIET` (chỉ khi bật `vn_stars`) là theo Tân Biên |
| `chart.palaces[].tuan / triet` | Cung có Tuần (旬中空亡), Triệt (截路空亡); tóm tắt ở `chart.tuan_triet` |
| `chart.menh_chu / than_chu` | Mệnh chủ, Thân chủ. `than_chu.resolved = false` (tuổi Tý, Ngọ): nguyên văn gộp Hỏa Linh, phải nói là để ngỏ |
| `chart.minor_star_profile` | Nguồn từng lớp sao, nguyên văn bài an (`verses`), các sao chưa an (`unresolved`) |
| `chart.khoi_viet_hoa_linh` | Cặp cung Khôi Việt và cặp cung khởi Hỏa Linh theo nguyên văn; có `positions` khi bật profile thứ cấp |
| `chart.brightness_profile` | Nguồn và thang độ sáng |
| `chart.aux_status` | `PARTIAL_BLOCKED_…` nghĩa là tháng nhuận, một số sao phụ chưa an |
| `horoscope` | Có khi truyền `query_year`: tuổi mụ, đại hạn, tiểu hạn, Thái Tuế, lưu Lộc/Dương/Đà, Đẩu Quân, `luu_nien_sao` (Tang Môn, Bạch Hổ, Điếu Khách, Quan Phù, Thiên Đức, Nguyệt Đức theo Thái Tuế năm xem), `luu_nien_sihua` (tứ hóa theo can năm xem, kèm cung đang chứa sao; `basis` ghi rõ là cách thông dụng, Toàn Thư không có bài riêng) |
| `self_check` | Kiểm tra cấu trúc. Nếu sai, script đã tự dừng |
| `warnings` | Bắt buộc chuyển các mục liên quan cho người dùng. Mỗi dòng dạng `MÃ: lời tiếng Việt`; lưu ý tiếng Anh của engine niêm phong được đổi lời qua bảng `ENGINE_NOTE_VI` trong `tuvi_cli.py`, câu chưa có trong bảng mang mã `ENGINE_NOTE` |

### Bước 3 — Trình bày lá số
Trước khi luận, nêu ngắn gọn: thông tin đã dùng, quy ước đã chọn, phần còn chưa chắc và phần đó ảnh hưởng tới cung nào. Sau đó trình bày Mệnh, Thân, Cục, tứ hóa, rồi 12 cung (bảng gọn).

### Bước 4 — Luận giải
Theo thứ tự cố định trong `references/reading-order.md`: tổng quan, tam phương tứ chính của Mệnh, chính tinh và phụ tinh, tứ hóa, các cung trọng tâm, cuối cùng mới tới tên cách cục. Với câu hỏi về một năm, luận lá số gốc trước, rồi đại hạn, rồi lưu niên.

### Bước 5 — Kết
- Điểm mạnh nền tảng.
- Bài học hoặc rủi ro chính, nói thành việc cần rèn và cách đối ứng, không hù dọa.
- Gợi ý hành động thực tế.
- Câu nhắc cuối:

> Lá số Tử Vi là một hệ quy tắc truyền thống, dùng để tham khảo và tự quan sát. Nó cho thấy cấu trúc và khuynh hướng, không phải điều đã định sẵn và chưa được kiểm chứng thực nghiệm. Quyết định quan trọng nên dựa trên điều kiện thực tế.

## Khi người dùng đưa lá số có sẵn
Hỏi lá số đó lập bằng phần mềm nào hoặc theo thầy nào. Chạy CLI với cùng thông tin để đối chiếu. Nếu hai bên khác nhau, kiểm tra theo thứ tự: lịch Việt hay lịch Trung (UTC+7 hay UTC+8), quy tắc giờ Tý, tháng nhuận, dòng Canh/Nhâm của tứ hóa (sách Việt và phần mềm Việt thường khác KHK ở hai dòng này, xem `boundaries.md`). Giải thích chỗ khác cho người dùng, rồi để họ chọn dùng bản nào. Không âm thầm trộn hai bản.
