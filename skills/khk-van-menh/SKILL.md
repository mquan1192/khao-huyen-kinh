---
name: khk-van-menh
description: Lập và cập nhật "Sổ vận mệnh cá nhân" theo Khảo Huyền Kinh, gộp lá số Tử Vi, Bát Tự, lời sách cổ và nhật ký sự kiện của một người. Dùng khi anh/chị muốn xem tổng thể lá số của mình hay người nhà, dòng thời gian đại hạn và đại vận, năm nay đang ở vận nào, hoặc ghi lại sự kiện để đối chiếu với vận hạn. Sổ được tạo bằng scripts/so_van_menh.py; model chỉ hỏi, chạy và giải thích.
---

# KHK — Sổ vận mệnh cá nhân

Lớp dùng hằng ngày cho anh và gia đình. Sổ ghép đầu ra của `khk-tu-vi` và `khk-bat-tu` (engine niêm phong, kiểm checksum) với thẻ nguyên văn trong `knowledge/cards.yaml`. Script không an sao và không tính quy tắc mới; nó chỉ ghép, xếp dòng thời gian và đặt nhật ký cạnh vận hạn.

## Nguyên tắc cứng

1. **Hỏi trước, không tự điền.** Thiếu ngày giờ sinh, giới tính, loại lịch, múi giờ (sinh trước 1976), hoặc quy tắc giờ Tý (sinh 23:xx) thì hỏi. Script trả `ask_user`, hỏi đúng các câu đó.
2. **Không tính tay, không sửa sổ.** Mọi số liệu lấy từ output. Thấy lạ thì báo.
3. **Hồ sơ là dữ liệu riêng.** Lưu ở `profiles/<tên>.json` (đã nằm trong `.gitignore`). Không commit, không dán hồ sơ hay sổ vào nơi công khai.
4. **Nhật ký chỉ đặt cạnh, không giải thích nhân quả.** Không nói "vì đại vận X nên xảy ra Y", không chấm điểm năm tốt/xấu, không đoán sự kiện tương lai. Có thể nói: "sự kiện này rơi vào đại vận X, lưu niên Y; theo sách, X được mô tả là …".
5. **Ranh giới KHK** như hai skill gốc: TRADITIONAL_RULE, không `predictive_claim`, không "chắc chắn", "định mệnh", "không tránh được". Không tự định vượng nhược hay dụng thần Bát Tự. Không luận thọ yểu.
6. Lời sách dịch chưa hiệu đính: khi trích phải để nguyên văn Hán bên cạnh.

## Quy trình

### Bước 1 — Hồ sơ
Hỏi theo `skills/khk-tu-vi/references/intake.md` và `skills/khk-bat-tu/references/intake.md` (gộp, mỗi lượt tối đa 4 câu). Ghi file:

```json
{
  "label": "Quân",
  "calendar_type": "solar | lunar",
  "birth_time": "YYYY-MM-DD HH:MM",
  "gender": "nam | nữ",
  "is_leap_month": false,
  "late_zi_rule": "next_day | same_day",
  "utc_offset": 7,
  "query_year": 2026,
  "strength_state": "STRONG | WEAK | EXTREME_STRONG | EXTREME_WEAK",
  "natal_xiji": {"profile_id": "...", "favorable_tokens": [], "unfavorable_tokens": []},
  "journal": [{"date": "YYYY-MM-DD", "text": "…", "tags": ["sự nghiệp"]}]
}
```

- `strength_state`, `natal_xiji` chỉ điền khi anh/chị hoặc thầy đã khai; không suy ra giùm.
- Ngày âm lịch được đổi sang dương lịch theo lịch Việt (UTC+7) để lập Bát Tự; sổ ghi rõ điều này.
- Nhật ký dùng ngày dương lịch. Nếu chỉ nhớ tháng, ghi ngày 15 và nói rõ là ước.
- Mẫu: `examples/profile.example.json`.

### Bước 2 — Chạy
```bash
PYTHONDONTWRITEBYTECODE=1 python skills/khk-van-menh/scripts/so_van_menh.py \
  --input profiles/quan.json --output profiles/quan.md          # sổ Markdown
PYTHONDONTWRITEBYTECODE=1 python skills/khk-van-menh/scripts/so_van_menh.py \
  --input profiles/quan.json --format json                      # dữ liệu đầy đủ
```
Chỉ cần Python 3.10+ và `pyyaml`.

### Bước 3 — Trình bày
Sổ có 7 mục: (1) thông tin và quy ước, (2) Tử Vi, (3) Bát Tự, (4) dòng thời gian đại hạn và đại vận, (5) lời sách, (6) nhật ký đặt cạnh vận hạn, (7) lưu ý và ranh giới. Sổ Markdown viết bằng lời thường cho người chưa học thuật số: không in mã máy, can chi đọc tiếng Việt kèm chữ Hán (Bính Ngọ 丙午), ngày viết dd/mm/yyyy. Mã quy ước, trạng thái và mã cảnh báo xem ở `--format json`. Đưa file sổ cho anh/chị, rồi tóm tắt ngắn:
- Quy ước đã dùng và các `warnings` quan trọng (dịch sang tiếng Việt khi cảnh báo của engine bằng tiếng Anh).
- Năm xem đang ở đại hạn nào (Tử Vi) và đại vận, lưu niên nào (Bát Tự).
- Muốn luận sâu phần nào thì theo thứ tự của `khk-tu-vi/references/reading-order.md` hoặc `khk-bat-tu/references/reading-order.md`.

Hai môn dùng hai mốc khác nhau: Tử Vi tính tuổi mụ theo năm âm lịch (đổi năm ở Tết), Bát Tự đổi năm ở Lập Xuân và đại vận tính theo tuổi thực. Khi một sự kiện nằm sát Tết hoặc Lập Xuân, nói rõ điều này. Khi hai môn cho hình ảnh khác nhau, nêu cả hai, không trộn và không bỏ phiếu.

### Bước 4 — Cập nhật
Thêm sự kiện mới vào `journal`, đổi `query_year` khi sang năm, rồi chạy lại. Không sửa tay file `.md`.

## Kết
Luôn giữ câu nhắc ở đầu sổ: sổ dùng để tham khảo và tự quan sát, không phải điều đã định sẵn, chưa kiểm chứng thực nghiệm, quyết định quan trọng dựa trên điều kiện thực tế. Sức khỏe, pháp lý, tài chính thì khuyên hỏi chuyên gia.
