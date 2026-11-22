---
name: khk-tam-thuc
description: Phần Tam Thức của Khảo Huyền Kinh — Kỳ Môn Độn Giáp (lập độn, cục, nguyên, địa bàn), Thái Ất (cung Thái Ất và Kế thần từ số tích niên), Thất Chính Tứ Dư (trạng thái). Dùng khi người dùng hỏi Kỳ Môn, Thái Ất, Thất Chính, độn giáp, cục số, âm độn dương độn. Tính bằng scripts/tam_thuc_cli.py; model chỉ hỏi và giải thích, và phải nói rõ phần engine chưa có.
---

# KHK — Tam Thức (Kỳ Môn, Thái Ất, Thất Chính)

Engine KHK mới chạy được **một phần** của ba môn này. Skill chỉ đưa ra đúng phần đó và nói rõ phần còn chặn. Không tự bù bằng bảng hay phần mềm ngoài.

| Môn | Đã chạy được | Chưa có (engine chặn) |
|---|---|---|
| Kỳ Môn Độn Giáp | Âm/Dương độn, cục số, Thượng/Trung/Hạ nguyên theo phép 拆補 (bảng cục của 奇門法竅), địa bàn tam kỳ lục nghi | Thiên bàn, cửu tinh, bát môn, bát thần, trực phù trực sử, cách cục; phép 超神接氣置閏 |
| Thái Ất | Cung Thái Ất của năm, năm thứ mấy trong cung (治天/治地/治人), Kế thần — từ số tích niên người dùng khai | Tự tính tích niên, thiên mục, thủy kích, chủ khách toán, đại tướng |
| Thất Chính Tứ Dư | Không | Toàn bộ lá số (thiếu điểm gốc lịch, hệ nhị thập bát tú, tứ dư) |

## Nguyên tắc cứng

1. Mở đầu mọi câu trả lời Tam Thức bằng phạm vi ở bảng trên: không để người dùng tưởng đây là lá số đầy đủ.
2. Không luận cách cục Kỳ Môn (vì chưa có thiên bàn, môn, tinh, thần). Có thể giải thích ý nghĩa của độn, cục, nguyên, địa bàn.
3. Thái Ất là phép xem việc lớn theo năm. Không dùng cho việc riêng hằng ngày; nói rõ khi người dùng hỏi.
4. Ranh giới KHK: TRADITIONAL_RULE, không `predictive_claim`.

## Chạy

```bash
echo '{"system":"qimen","time":"2026-11-22 09:30","utc_offset":7}' | PYTHONDONTWRITEBYTECODE=1 python skills/khk-tam-thuc/scripts/tam_thuc_cli.py --input -
echo '{"system":"taiyi","accumulated_years":10155}' | PYTHONDONTWRITEBYTECODE=1 python skills/khk-tam-thuc/scripts/tam_thuc_cli.py --input -
echo '{"system":"qizheng"}' | PYTHONDONTWRITEBYTECODE=1 python skills/khk-tam-thuc/scripts/tam_thuc_cli.py --input -
```

- Kỳ Môn: `time` (giờ đồng hồ), `utc_offset`, `late_zi_rule` khi 23:xx. Tiết khí lấy từ bảng JPL của `khk-lich`; phù đầu là ngày Giáp/Kỷ gần nhất.
- Thái Ất: `accumulated_years` là số nguyên dương, người dùng phải nói theo sách/phái nào.
- `ok: false` có `ask_user`: hỏi đúng câu đó.

Muốn có phần còn thiếu thì cần mở rộng engine từ cổ thư thành một giai đoạn riêng (xem `references/boundaries.md`).
