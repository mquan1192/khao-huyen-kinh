# Trạch Nhật — Ranh giới KHK

- **Đã có (engine):** 93 việc của 協紀辨方書 卷11 用事; thần sát theo tháng tiết, can chi ngày và bối cảnh đặc biệt (tam phục, xã nhật, thổ vượng, bát phong theo profile mặc định của engine); cân bằng nghi/kỵ và lọc chặt; xếp thứ tự hình thức; bảng giờ 卷32 cho các ngày đã kiểm, còn lại dùng quan hệ chi ngày – chi giờ của 卷34 (loại giờ phá, giờ hình); xung hợp năm sinh từng người với trụ ngày (卷33); xung sơn với tọa hướng cho vài việc làm nhà.
- **Lịch:** shim `swisseph_kh_shim.py` thay swisseph bằng bảng tiết khí JPL của `khk-lich`. Đối chiếu với pyswisseph 2.10.03: 8.372 cặp (7 việc × 3 khoảng 1990, 2026, 2060) trùng khớp hoàn toàn. Có test tự chạy lại khi máy cài pyswisseph.
- **Chưa có / còn mở:**
  - Bảng giờ 卷32 chưa kiểm đủ 60 ngày (壬子 thiếu tiêu đề, 己亥 chép thành 巳亥): ngày đó dùng giờ theo quan hệ chi.
  - Một số việc có điều kiện chưa giải (kỵ theo ngày âm, việc con, khoảng tiết khí): những ngày đó không vào lọc chặt.
  - Hợp tuổi vợ chồng, chọn ngày theo cung phi, sao Cửu Tinh, Nhị Thập Bát Tú, Trực, Hoàng đạo/Hắc đạo theo lịch dân gian Việt: không có trong engine. Nếu người dùng hỏi, nói rõ KHK chưa có, không tự tra lịch vạn niên rồi trộn vào.
  - Lịch lịch sử (trước 1901, hoặc lịch Việt cổ): không hỗ trợ.
- Output: TRADITIONAL_RULE + FORMAL_RANKING; `predictive_claim` và `empirical_claim` đều false.
