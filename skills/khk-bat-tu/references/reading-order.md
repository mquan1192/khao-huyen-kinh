# Thứ tự giải thích

1. **Tứ trụ và nhật chủ.** Đọc 4 trụ (Hán + Việt), nhật chủ là can ngày, hành và âm dương.
2. **Năm đổi ở Lập Xuân, tháng đổi ở tiết.** Nếu khác năm/tháng âm lịch người dùng quen thì giải thích ngắn.
3. **Thập thần can lộ và tàng can.** Nói can nào lộ (`revealed: true`) từ tàng can, vì Tử Bình coi trọng khí lộ ra.
4. **Nguyệt lệnh.** `month_command.month_ten_god` là thập thần bản khí chi tháng. Đọc `signals` của engine (ví dụ 官逢傷, 食神生財) đúng như output; không có signal thì nói engine chưa có quy tắc chạm tới.
4a. **Nạp âm, trường sinh, tuần không.** Mỗi trụ có `nap_am` (tên và hành), `truong_sinh` (giai đoạn của nhật chủ trên chi ấy), `tu_toa` (can của trụ trên chính chi của nó). `void_by_day` là chi rơi vào không vong của tuần trụ ngày. Chỉ nêu, không suy ra vượng nhược.
4b. **Hợp xung hình hại** (`relations`). Nói cặp nào, giữa trụ nào, liền nhau hay cách trụ (`adjacent`). `transforms_to` là hành hóa ghi trong sách; phải nói rõ "hợp chưa chắc hóa". Tam hợp chỉ báo khi đủ ba chi.
4c. **Thần sát** (`than_sat`). Chỉ đọc mục có `at` khác rỗng: sao gì, căn cứ nào (`basis_vi`), rơi vào trụ nào, kèm câu sách trong `source.text`. Không tự gắn tốt xấu; muốn nói ý nghĩa thì trích Tam Mệnh Thông Hội và nói rõ đó là lời sách.
5. **Đếm hành thô.** Chỉ để người dùng hình dung, nói rõ không phải kết luận vượng nhược.
6. **Đại vận.** Chiều thuận/nghịch và lý do (dương nam âm nữ thuận), tuổi khởi vận (tuổi thực, 3 ngày = 1 năm theo Uyên Hải), danh sách 8 vận với năm bắt đầu ước tính.
7. **Lưu niên** (nếu có `query_year`): can chi năm, bắt đầu từ giờ Lập Xuân, thập thần can năm, đại vận đang chạy. `relations` và `than_sat_hits` cho biết năm ấy hợp xung với trụ nào và rơi vào vị trí sao nào của lá số; `dayun_relations` là phần tương ứng của đại vận.
8. **Hỷ kỵ / hành vận** chỉ khi có `natal_xiji` do người dùng khai: đọc `xingyun` và `overlay` đúng trạng thái, nhắc `deterministic_event: false`.
9. **Lưu ý cuối:** các `warnings`, và câu ranh giới: đây là cách đọc theo sách cổ, không phải dự báo đã kiểm chứng.

Cách nói: câu ngắn, kết luận theo dạng "theo Uyên Hải Tử Bình thì...", "Tử Bình Chân Thuyên coi...". Không dùng "chắc chắn", "số phải thế".

## Trích lời sách

Khi người dùng hỏi "sách nói gì" về một sao hay thập thần, tra `echo '{"key":["<chữ Hán>"]}' | khk the-co-thu --input -` và trích **nguyên văn Hán + bản dịch + nguồn** của thẻ. Nói rõ bản dịch chưa hiệu đính. Không ghép các thẻ thành lời phán cho lá số.
