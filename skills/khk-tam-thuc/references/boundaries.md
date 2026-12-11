# Tam Thức — Ranh giới KHK

## Kỳ Môn Độn Giáp
- Độn, cục, nguyên, địa bàn: operator engine (`CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py` với bảng cục 24 tiết × 3 nguyên theo 奇門法竅, `qimen_boundary_gate_c22.py`, `CURRENT_RUN9604/QIMEN/qimen_core.py`).
- Phép lập cục mặc định: siêu thần, tiếp khí, đặt nhuận (超神接氣置閏, `profile: CHAOJIE`, `scripts/khk_qimen_ju.py`) theo 遁甲演義 卷一. Mỗi khối 15 ngày mở bằng 甲子, 己卯, 甲午, 己酉 dùng trọn một tiết; chỉ đặt nhuận ở 芒種, 大雪; ngưỡng đặt nhuận cách 8 ngày lịch là lựa chọn của KHK (`zhirun_min_days` 9 hoặc 10 là dị bản). Output ghi `ju_block` (超, 正授, 接, 閏) và `other_arrangement`.
- Dị bản: sách bổ (拆補, `profile: CHAIBU`), tức tiết đang hành tại thời điểm hỏi cộng nguyên theo chi của phù đầu (子午卯酉 thượng, 寅申巳亥 trung, 辰戌丑未 hạ). Hai phép khác cục ở 31,5% số ngày của 1968–2060.
- Phần mở rộng `scripts/khk_qimen.py` dùng phép 轉盤 theo 煙波釣叟歌 và ví dụ của 遁甲演義. Gồm:
  - tuần thủ, trực phù, trực sử
  - thiên bàn tam kỳ lục nghi, cửu tinh, bát môn, bát thần
  - tên cách can trên can theo 歌, 三遁, tinh phục ngâm/phản ngâm
- Đối chiếu: tái tạo đúng các ví dụ 假如 của 遁甲演義 卷一, 卷二 (chi tiết và 1 ví dụ chưa khớp ở `data/PROVENANCE.md`).
- Quy ước: cung 5 gửi Khôn 2. Tên 螣蛇 白虎 玄武 là tên thông dụng, không có trong sách đã nạp.
- Chưa có: phái 飛盤/陰盤, phán cách cục cát hung, 年月日奇.
- Chưa đối chiếu với phần mềm Kỳ Môn độc lập.

## Thái Ất
- Nguồn: 太乙金鏡式經 卷一 đến 卷三 (bản 四庫, Wikisource), lưu trong `data/`, kiểm sha256. Chi tiết và kết quả đối chiếu ở `data/PROVENANCE.md`.
- Làm được: 歲計 cho một năm. Gồm tích niên (gốc 1.937.281 năm 724), cục dương 1–72, kỷ, Thái Ất cung và năm trị thiên/địa/nhân, Văn Xương (天目), Thủy Kích (始擊), Kế thần, Hợp thần, chủ toán, khách toán, chủ/khách đại tướng và tham tướng, trực môn của năm, và các quan hệ 掩 囚 闗 格 對.
- Cung Thái Ất và Kế thần còn được kiểm lại bằng operator engine `CURRENT_RUN16654/TAIYI/annual_palace_c33.py`. Lệch là chặn.
- Quy tắc tái tạo đúng bảng 立成 卷三: 430/432 ô cục dương, 420/432 ô cục âm. Các ô lệch ghi trong PROVENANCE.
- Chưa làm: 迫 và 擊 (sách không rõ chiều "tiền" trên vòng 16 thần), 月計 日計 時計, 主客勝負 bảng 卷三.
- Gốc tích niên khác nhau giữa các sách (太乙統宗寶鑑…). KHK theo 金鏡 và ghi rõ trong output.
- Thái Ất là phép xem việc lớn theo năm. Không dùng để phán việc riêng.

## Thất Chính Tứ Dư
- Engine (`CURRENT_RUN17004/QIZHENG/ziqi_absolute_gate_c34.py`) vẫn ở trạng thái `BLOCKED_BY_EPOCH_CALENDAR_PROFILE` cho phần luận. Output ghi lại trạng thái này trong `engine_state`.
- Phần mở rộng `scripts/khk_qizheng.py` chỉ tính vị trí, theo một hệ có tên rõ trong `frame`:
  - 七政: bảng JPL DE440s hằng ngày, 1920–2080.
  - 羅睺, 計都: giao điểm trung bình; tên theo `luoji_profile` bắt buộc chọn.
  - 月孛: viễn điểm trung bình.
  - 二十八宿: 距星 Minh–Thanh, kinh độ hoàng đạo của ngày.
  - 十二次: nhiệt đới, 星紀 từ Đông chí.
  - `cung_sach`: cung theo độ của 28 tú như sách Thất Chính chép (bảng Thụ Thời lịch, 元史 卷五十四), ranh gắn với sao và trôi theo tuế sai. Khi `near_boundary` là true thì nói rõ thiên thể nằm sát ranh, sách chép tròn độ có thể xếp sang cung bên. Luôn nói đây là cung theo sách, khác với `ci`.
- Chưa có: 紫氣 (chưa có điểm gốc kiểm được), 命宮 và 十二宮主 (sách đã nạp không có quy tắc), mọi lời luận.
- Sai lệch so với pyswisseph và các điểm cần lưu ý (thứ tự 觜參, ranh giới 星紀 đời Hán) ghi ở `data/PROVENANCE.md`.
