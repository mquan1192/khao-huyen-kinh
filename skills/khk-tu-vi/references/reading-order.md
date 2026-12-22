# Thứ tự luận giải

Luận theo thứ tự cố định để không bỏ sót bước và không mở đầu bằng tên cách cục.

1. **Tổng quan:** chính tinh ở Mệnh, cung Thân cư cung nào, Cục, tứ hóa năm sinh rơi vào cung nào.
2. **Tam phương tứ chính của Mệnh:** Mệnh, Thiên Di, Tài Bạch, Quan Lộc.
3. **Chính tinh, phụ tinh và sát tinh:** Xương Khúc, Tả Hữu, Lộc Tồn, Thiên Mã là nhóm cát; Kình Đà, Không Kiếp là nhóm sát. Xem chúng tập trung hay rải rác.
   Tạp diệu (`minor_stars`), Tuần, Triệt chỉ để bổ sung chi tiết cho cung đã luận bằng chính tinh; không kết luận từ một tạp diệu đứng riêng. Vòng Bác Sĩ đọc theo câu sách: 博士聰明, 力士權, 青龍喜氣, 小耗錢, 將軍威武, 奏書福, 蜚廉主孤, 喜神延, 病符帶疾, 耗退祖, 伏兵官府口舌纏 (Toàn Thư quyển 2; bản Wikisource chép giản thể và ghi 蜚廉主弧, 伏兵宫府, KHK đọc là 主孤, 官府).
4. **Tứ hóa:** Lộc, Quyền, Khoa, Kỵ rơi ở đâu và đó là bài học gì.
5. **Các cung trọng tâm** theo nhu cầu người dùng. Mặc định xem 6 cung: Mệnh, Quan Lộc, Tài Bạch, Phu Thê, Thiên Di, Phúc Đức.
6. **Cách cục:** chỉ gọi tên khi cấu trúc trong lá số thực sự khớp. Cách cục là nhãn để tóm tắt, không phải công cụ để an sao.

## Tam phương tứ chính (gồm cung đối và hai cung tam hợp)

| Cung | Đối cung | Tam hợp 1 | Tam hợp 2 |
|---|---|---|---|
| Mệnh | Thiên Di | Tài Bạch | Quan Lộc |
| Huynh Đệ | Nô Bộc | Tật Ách | Điền Trạch |
| Phu Thê | Quan Lộc | Thiên Di | Phúc Đức |
| Tử Tức | Điền Trạch | Nô Bộc | Phụ Mẫu |
| Tài Bạch | Phúc Đức | Mệnh | Quan Lộc |
| Tật Ách | Phụ Mẫu | Huynh Đệ | Điền Trạch |
| Thiên Di | Mệnh | Phu Thê | Phúc Đức |
| Nô Bộc | Huynh Đệ | Tử Tức | Phụ Mẫu |
| Quan Lộc | Phu Thê | Mệnh | Tài Bạch |
| Điền Trạch | Tử Tức | Huynh Đệ | Tật Ách |
| Phúc Đức | Tài Bạch | Phu Thê | Thiên Di |
| Phụ Mẫu | Tật Ách | Tử Tức | Nô Bộc |

Không tự tính: mỗi cung trong output đã có sẵn `tam_phuong_tu_chinh` (đối cung và hai cung tam hợp). Bảng này chỉ để tra nhanh.

## Xem theo thời gian
1. Lá số gốc: cấu trúc nền.
2. Đại hạn hiện tại (`horoscope.dai_han`): cung đại hạn và tam phương tứ chính của nó.
3. Lưu niên: cung Thái Tuế, tiểu hạn, lưu Lộc Tồn, lưu Kình Dương, lưu Đà La, Đẩu Quân.
4. Lưu niên tứ hóa (`horoscope.luu_nien_sihua`): bảng tứ hóa sinh niên áp cho can năm xem. Toàn Thư không có bài riêng, KHK theo cách thông dụng (Toàn Thư an lưu Lộc, Dương, Đà theo can năm xem cùng một kiểu); khi dùng phải nói rõ điều này, và nhắc dị bản nếu năm xem can Canh, Nhâm, Tân.
5. **Không** luận lưu nguyệt, lưu nhật hay lưu thời: engine chưa có; chỉ nói rằng KHK chưa hỗ trợ và vì sao.

Nói theo dạng "giai đoạn này nổi bật chủ đề X, nên chú ý Y", không nói "năm nay chắc chắn sẽ...".

## Giữ nhất quán
- Trong cùng một cuộc trò chuyện, đã chọn quy ước hay kết luận nào thì giữ nguyên. Nếu có dữ kiện mới buộc phải đổi, nói rõ trước là đổi gì và vì sao, không âm thầm đổi giọng.
- Mỗi nhận định phải trỏ được về dữ kiện trong output (tên sao, cung, hóa). Output không có thì không nói.

## Cách diễn đạt
- Lần đầu nhắc tới một thuật ngữ thì giải thích bằng một câu tiếng Việt thường ngày.
- Điềm xấu nói thành rủi ro, cái giá phải trả hoặc điều cần rèn luyện. Mỗi điểm nên kèm hướng đối ứng.
- Không trích khẩu quyết dài. Không nói chung chung kiểu "số anh tốt".
- Nếu một điểm có hai cách hiểu theo hai trường phái, nói rõ đang dùng cách nào.
- Độ sáng lấy đúng trường `brightness` (7 bậc theo Toàn Thư). Sao không có trường này thì không nói miếu hay hãm. Thiên Khôi, Thiên Việt, Hỏa, Linh chỉ có vị trí khi người dùng bật `secondary_aux_profiles`; nếu không thì chỉ nói cặp cung.

## Trích lời sách

Khi người dùng hỏi "sách nói gì" về một sao hay thập thần, tra `echo '{"key":["<chữ Hán>"]}' | khk the-co-thu --input -` và trích **nguyên văn Hán + bản dịch + nguồn** của thẻ. Nói rõ bản dịch chưa hiệu đính. Không ghép các thẻ thành lời phán cho lá số.
