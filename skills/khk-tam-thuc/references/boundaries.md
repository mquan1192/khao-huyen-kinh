# Tam Thức — Ranh giới KHK

## Kỳ Môn Độn Giáp
- Operator: `CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py` (bảng cục 24 tiết × 3 nguyên theo 奇門法竅, bản ctext), `qimen_boundary_gate_c22.py`, `CURRENT_RUN9604/QIMEN/qimen_core.py` (địa bàn).
- Phép lập: 拆補 — tiết đang hành tại thời điểm hỏi + nguyên theo chi của phù đầu (子午卯酉 thượng, 寅申巳亥 trung, 辰戌丑未 hạ). Output ghi quan hệ 超/接/正授 giữa phù đầu và giờ giao tiết.
- Chưa có trong engine: thiên bàn, cửu tinh, bát môn, bát thần, trực phù trực sử, cách cục, phép 置閏.
- Chưa đối chiếu với phần mềm Kỳ Môn độc lập. Bảng cục và quy tắc địa bàn được kiểm bằng test cấu trúc và ví dụ tính tay.

## Thái Ất
- Operator: `CURRENT_RUN16654/TAIYI/annual_palace_c33.py` (積太乙所在法, 推計神所在法 — 太乙金鏡式經), `CURRENT_RUN20054/TAIYI/release_closure_v1.py`.
- Tích niên: engine không có điểm gốc. Người dùng phải khai `accumulated_years`, ghi rõ nguồn.
- Thiên mục, thủy kích, chủ khách toán, đại tướng: engine ghi `BLOCKED`.

## Thất Chính Tứ Dư
- `CURRENT_RUN17004/QIZHENG/ziqi_absolute_gate_c34.py`: `BLOCKED_BY_EPOCH_CALENDAR_PROFILE`. Engine có adapter lịch thiên văn hiện đại (swisseph) nhưng tự ghi rõ không đồng nhất với Thất Chính truyền thống. KHK không lập lá số.
