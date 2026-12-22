---
name: khk-tam-thuc
description: Phần Tam Thức của Khảo Huyền Kinh — Kỳ Môn Độn Giáp (độn, cục, nguyên, địa bàn, thiên bàn, cửu tinh, bát môn, bát thần theo phép 轉盤), Thái Ất (歲計 theo 太乙金鏡式經: tích niên, cục, Văn Xương, Thủy Kích, chủ khách toán, tướng), Thất Chính Tứ Dư (vị trí 七政, 羅 計 孛, 二十八宿, 十二次). Dùng khi người dùng hỏi Kỳ Môn, Thái Ất, Thất Chính, độn giáp, cục số, âm độn dương độn. Tính bằng lệnh khk tam-thuc; model chỉ hỏi và giải thích, và phải nói rõ phần chưa có.
---

# KHK — Tam Thức (Kỳ Môn, Thái Ất, Thất Chính)

Ba môn này chạy được một phần: phần có trong engine gốc, cộng phần mở rộng dựng từ cổ thư (nguồn và kết quả đối chiếu ở `du-lieu/nguyen-van/PROVENANCE-tam-thuc.md`). Skill chỉ đưa ra đúng phần đó và nói rõ phần còn chặn. Không tự bù bằng bảng hay phần mềm ngoài.

| Môn | Đã chạy được | Chưa có (lệnh chặn) |
|---|---|---|
| Kỳ Môn Độn Giáp | Âm/Dương độn, cục, nguyên theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏, 遁甲演義 卷一; bảng cục của engine), kèm cục theo phép sách bổ (拆補) làm dị bản; địa bàn; tuần thủ, trực phù, trực sử, thiên bàn, cửu tinh, bát môn, bát thần (轉盤, theo 煙波釣叟歌 và 遁甲演義); tên cách can trên can, 三遁 | Phái 飛盤/陰盤, phán cách cục cát hung |
| Thái Ất | 歲計 của một năm theo 太乙金鏡式經: tích niên (tự tính, gốc năm 724), cục dương, Thái Ất cung, Văn Xương, Thủy Kích, Kế thần, Hợp thần, chủ/khách toán, đại tướng/tham tướng, trực môn, 掩 囚 闗 格 對 | 迫, 擊; 月計 日計 時計 |
| Thất Chính Tứ Dư | Vị trí 日 月 水 金 火 木 土, 羅睺 計都 (giao điểm trung bình, mặc định quy ước Tống–Minh), 月孛; tú và độ nhập tú, 十二次, cung theo độ tú của sách (`cung_sach`, bảng Thụ Thời lịch); thuận/nghịch hành (1920–2080) | 紫氣, 命宮/十二宮, lời luận |

## Nguyên tắc cứng

1. Mở đầu mọi câu trả lời Tam Thức bằng phạm vi ở bảng trên: không để người dùng tưởng đây là lá số đầy đủ.
2. Kỳ Môn: được nêu tên cách mà lệnh trả (`patterns`, `three_dun`) và đọc lời sách về cách đó, nhưng không tự phán cát hung tổng thể. Nói rõ tên 螣蛇 白虎 玄武 là tên thông dụng và cung 5 gửi Khôn 2.
3. Thái Ất là phép xem việc lớn theo năm. Không dùng cho việc riêng hằng ngày; nói rõ khi người dùng hỏi.
4. Ranh giới KHK: TRADITIONAL_RULE, không `predictive_claim`.

## Chạy

Lệnh chạy từ thư mục gốc repo. Chưa có `khk` thì build một lần: `(cd rust && cargo build --release --locked -p khk-cli)`, rồi gọi `rust/target/release/khk`. Bản phát hành trên GitHub cũng có sẵn tệp `khk` cho Linux.

```bash
echo '{"system":"qimen","time":"2026-11-22 09:30","utc_offset":7}' | khk tam-thuc --input -
echo '{"system":"taiyi","year":2026}' | khk tam-thuc --input -
echo '{"system":"qizheng","time":"2026-11-22 09:30","luoji_profile":"TANG_SONG_MING"}' | khk tam-thuc --input -
```

- Kỳ Môn: `time` (giờ đồng hồ), `utc_offset`, `late_zi_rule` khi 23:xx. Tiết khí lấy từ bảng JPL của `khk-lich`; phù đầu là ngày Giáp/Kỷ gần nhất. `profile`: `CHAOJIE` (mặc định) hoặc `CHAIBU`; khi `warnings` có `ARRANGEMENT_VARIANT` thì nói cho người dùng biết phép sách bổ ra cục khác.
- Thái Ất: `year` (năm can chi, tính từ Lập Xuân). Nếu người dùng có số tích niên theo sách khác thì truyền `accumulated_years` thay cho `year`. Luôn nói rõ gốc tích niên là của 金鏡 và các tướng 參將 là quy tắc suy từ ví dụ.
- Thất Chính: `time`, `utc_offset` (bắt buộc trước 1976), `luoji_profile` mặc định `TANG_SONG_MING` (quy ước của sách luận đời Minh trở về trước), đổi sang `QING_SHIXIAN` nếu người dùng theo lịch Thanh. Luôn đọc `frame` và `warnings` cho người dùng: đây là một hệ tọa độ KHK chọn, không phải mọi phái.
- `ok: false` có `ask_user`: hỏi đúng câu đó.

Ranh giới chi tiết: `references/boundaries.md`.
Thứ tự đọc một bàn Kỳ Môn (theo 統宗, 寶鑑, 元靈經, 煙波): `references/reading-order.md`.
