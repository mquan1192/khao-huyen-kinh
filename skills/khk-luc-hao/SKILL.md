---
name: khk-luc-hao
description: Gieo và an quẻ Lục Hào (Dịch bốc, nạp giáp) theo Tăng San Bốc Dịch trong Khảo Huyền Kinh. Dùng khi người dùng muốn gieo quẻ hỏi một việc, đã gieo được 6 hào (đồng xu, cỏ thi), hỏi về quẻ chủ, quẻ biến, hào động, thế ứng, dụng thần, phục thần, tuần không, nguyệt phá. Quẻ an bằng lệnh khk luc-hao; model chỉ hỏi và giải thích.
---

# KHK — Lục Hào

An quẻ theo 增刪卜易 (Dã Hạc lão nhân): bát cung, nạp giáp, thế ứng, lục thân, lục thần, nguyệt kiến, nhật thần, tuần không, hào động hóa quẻ biến, phục thần. Lệnh **không phán cát hung** (`auto_verdict: false`); model luận theo `references/reading-order.md`.

Đọc khi cần:
- `references/intake.md` — câu hỏi đầu vào, cách ghi 6 hào.
- `references/reading-order.md` — thứ tự đọc quẻ theo sách.
- `references/boundaries.md` — ranh giới, phần chưa hỗ trợ.

## Nguyên tắc cứng

1. **Một quẻ một việc.** Hỏi rõ việc gì, cho ai. Không gieo hộ, không tự bịa 6 hào.
2. **Không tự an quẻ.** Mọi tên quẻ, nạp giáp, thế ứng, lục thân lấy từ `khk luc-hao`.
3. **Dụng thần do người hỏi chọn** (hoặc model đề xuất theo `用神章` rồi người hỏi xác nhận). Hỏi cho chính mình thì dùng hào Thế.
4. Ranh giới KHK: TRADITIONAL_RULE, không `predictive_claim`. Không nói "chắc chắn", "định mệnh". Sức khỏe, pháp lý, tài chính: chỉ góc nhìn quẻ, khuyên hỏi chuyên gia.

## Quy trình

1. Hỏi theo `references/intake.md`: việc hỏi, thời điểm gieo, 6 hào từ dưới lên, dụng thần.
2. Ghi JSON rồi chạy. Lệnh chạy từ thư mục gốc repo. Chưa có `khk` thì build một lần: `(cd rust && cargo build --release --locked -p khk-cli)`, rồi gọi `rust/target/release/khk`. Bản phát hành trên GitHub cũng có sẵn tệp `khk` cho Linux.

```bash
khk luc-hao --input tmp/lh_in.json                 # JSON đầy đủ
khk luc-hao --input tmp/lh_in.json --format text
```

```json
{
  "question": "Tháng này ký được hợp đồng X không?",
  "cast_time": "2026-11-22 09:30",
  "utc_offset": 7,
  "lines": [7, 8, 9, 7, 6, 8],
  "useful": "妻財"
}
```

- `lines`: hào 1 (dưới) → hào 6. `9`/`老陽`/`○` = dương động, `7`/`少陽`/`⚊` = dương tĩnh, `8`/`少陰`/`⚋` = âm tĩnh, `6`/`老陰`/`ㄨ` = âm động.
- `useful`: `父母`/`兄弟`/`官鬼`/`妻財`/`子孫` hoặc `世`. Thay vào đó có thể khai `question_category` (`WEALTH`, `CAREER`, `PARENT`, `CHILD`, `SIBLING`…) để lệnh tra bảng 用神章; khi đó vẫn phải nói cho người hỏi biết dụng thần đã chọn.
- Đối chiếu ví dụ trong sách: thay `cast_time` bằng `month_branch` + `day_ganzhi` (vd `"辰"`, `"乙卯"`).
- `ok: false` có `ask_user`: hỏi đúng các câu đó rồi chạy lại.

3. Trình bày: quẻ chủ → quẻ biến, cung và thế ứng, bảng 6 hào (lục thần, lục thân, can chi, động/tĩnh, thế/ứng, tín hiệu nguyệt kiến/nhật thần, tuần không), dụng thần (hoặc phục thần), `warnings`.
4. Luận theo `references/reading-order.md`. Kết bằng câu nhắc:

> Quẻ Lục Hào là một phép bói truyền thống, dùng để tham khảo và tự cân nhắc. Nó không phải điều đã định sẵn và chưa được kiểm chứng thực nghiệm. Quyết định quan trọng nên dựa trên điều kiện thực tế.
