# Tam Thức — Ranh giới KHK

## Kỳ Môn Độn Giáp
- Operator: `CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py` (bảng cục 24 tiết × 3 nguyên theo 奇門法竅, bản ctext), `qimen_boundary_gate_c22.py`, `CURRENT_RUN9604/QIMEN/qimen_core.py` (địa bàn).
- Phép lập: 拆補 — tiết đang hành tại thời điểm hỏi + nguyên theo chi của phù đầu (子午卯酉 thượng, 寅申巳亥 trung, 辰戌丑未 hạ). Output ghi quan hệ 超/接/正授 giữa phù đầu và giờ giao tiết.
- Chưa có trong engine: thiên bàn, cửu tinh, bát môn, bát thần, trực phù trực sử, cách cục, phép 置閏.
- Chưa đối chiếu với phần mềm Kỳ Môn độc lập. Bảng cục và quy tắc địa bàn được kiểm bằng test cấu trúc và ví dụ tính tay.

## Thái Ất
- Nguồn: 太乙金鏡式經 卷一 đến 卷三 (bản 四庫, Wikisource), lưu trong `data/`, kiểm sha256. Chi tiết và kết quả đối chiếu ở `data/PROVENANCE.md`.
- Làm được: 歲計 cho một năm. Gồm tích niên (gốc 1.937.281 năm 724), cục dương 1–72, kỷ, Thái Ất cung và năm trị thiên/địa/nhân, Văn Xương (天目), Thủy Kích (始擊), Kế thần, Hợp thần, chủ toán, khách toán, chủ/khách đại tướng và tham tướng, trực môn của năm, và các quan hệ 掩 囚 闗 格 對.
- Cung Thái Ất và Kế thần còn được kiểm lại bằng operator engine `CURRENT_RUN16654/TAIYI/annual_palace_c33.py`. Lệch là chặn.
- Quy tắc tái tạo đúng bảng 立成 卷三: 430/432 ô cục dương, 420/432 ô cục âm. Các ô lệch ghi trong PROVENANCE.
- Chưa làm: 迫 và 擊 (sách không rõ chiều "tiền" trên vòng 16 thần), 月計 日計 時計, 主客勝負 bảng 卷三.
- Gốc tích niên khác nhau giữa các sách (太乙統宗寶鑑…). KHK theo 金鏡 và ghi rõ trong output.
- Thái Ất là phép xem việc lớn theo năm. Không dùng để phán việc riêng.

## Thất Chính Tứ Dư
- `CURRENT_RUN17004/QIZHENG/ziqi_absolute_gate_c34.py`: `BLOCKED_BY_EPOCH_CALENDAR_PROFILE`. Engine có adapter lịch thiên văn hiện đại (swisseph) nhưng tự ghi rõ không đồng nhất với Thất Chính truyền thống. KHK không lập lá số.
