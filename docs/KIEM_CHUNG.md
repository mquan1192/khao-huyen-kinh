# Bảng kiểm chứng KHK

Cập nhật 2026-11-23. Mỗi môn có bốn mục:
- **Đã kiểm**: có bằng chứng chạy lại được, kèm test hoặc lệnh.
- **Nhận định / dị bản**: chỗ sách mơ hồ hoặc các phái khác nhau.
- **KHK chọn**: phương án đang dùng và lý do. Đổi được về sau.
- **Chưa làm**.

Ranh giới chung của KHK: chỉ áp dụng quy tắc truyền thống (TRADITIONAL_RULE), không phán đoán tương lai, không tự kết luận.

## Lịch và tiết khí (`skills/khk-lich`)

**Đã kiểm**
- Bảng 24 tiết khí 1900–2101 tính từ lịch thiên văn JPL DE440s.
- Tứ trụ so với lunar-python:
  - 20.000/20.000 khớp (đợt kiểm khi làm PR #2).
  - Kiểm lại ngày 2026-11-23 với mẫu ngẫu nhiên mới 1976–2099 (bỏ giờ 23): 9.557/9.557 khớp.

**KHK chọn**
- Trước năm 1976 phải khai múi giờ.
- Lúc 23:xx phải chọn có tính sang ngày hôm sau hay không.
- Lý do: hai điểm này các phái tính khác nhau và đổi trụ ngày.

## Âm lịch Việt Nam (`skills/khk-tu-vi/scripts/vn_lunar.py`)

**Đã kiểm** (ngày 2026-11-23)
- Ngày mùng 1 các tháng 1968–2100 so với giờ Sóc tính từ JPL DE440s ở UTC+7: 1.642/1.644 khớp.
- Lệch 2 tháng, đều cách mép một ngày: 2072-12 (vn_lunar đặt mùng 1 vào 10/12, JPL ra 9/12) và 2085-10 (vn_lunar 18/10, JPL 19/10).
- Đặt cùng múi UTC+8 thì khớp lunar-python 48.484/48.547 ngày. 63 ngày lệch nằm ở 4 tháng có giờ Sóc sát nửa đêm.
- Phần chênh với lịch Trung Quốc ở múi giờ gốc là do múi giờ (ví dụ Tết 1985 và 2007).

**Nhận định của em**
- Thuật toán Hồ Ngọc Đức đủ dùng cho người sinh từ 1968 tới nay. Hai tháng lệch đều sau năm 2070.
- Nếu cần chính xác tuyệt đối thì nên thay giờ Sóc bằng bảng JPL như đã làm với tiết khí.

## Bát Tự (`skills/khk-bat-tu`)

**Đã kiểm**: tứ trụ như phần Lịch. Thập thần và đại vận chạy bằng operator engine đã kiểm checksum, có test.

**Chưa kiểm độc lập**: tuổi khởi vận mới chỉ có test của KHK, chưa so với phần mềm ngoài.

## Tử Vi (`skills/khk-tu-vi`)

**Đã kiểm**: các mục sau trùng với bộ vector của Nhật Nguyệt (MIT / CC BY) và iztro:
- Mệnh, Cục
- 14 chính tinh, phụ tinh
- đại hạn

**Dị bản**: tứ hóa can Canh và Nhâm.
- KHK theo 紫微斗數全書, đã đối chiếu nguyên văn Wikisource 卷二: Canh 陽武陰同, Nhâm 梁紫府武.
- Sách Việt hay dùng "Đồng Khoa, Âm Kỵ" cho can Canh.
- iztro đặt Khoa can Nhâm ở Tả Phù.

**KHK chọn**: giữ bảng Toàn Thư, có cảnh báo `TU_HOA_VARIANT` (anh Quân đã chốt ngày 2026-11-21).

## Lục Hào (`skills/khk-luc-hao`)

**Đã kiểm**
- 64 quẻ, gồm 世應, 納甲, 六親, dựng theo quy tắc đối chiếu với 增刪卜易 八卦各宮全圖: 64/64 khớp.
- Bảng trong sách có 5 lỗi chép, ghi ở `data/PROVENANCE.md`. Tên 山雷顧 được sửa thành 頤.
- 六沖 tính ra đúng 10 quẻ sách nêu.
- Tái tạo được ví dụ 家人之賁 và 伏神 quẻ 遁.

## Mai Hoa Dịch Số (`skills/khk-mai-hoa`)

**Đã kiểm**: khớp 2 ví dụ của sách là 觀梅占 và 牡丹占.

**KHK chọn**
- Gặp tháng nhuận thì phải khai số tháng (`leap_month_number`).
- Quẻ hỗ theo quy tắc 乾坤無互.

## Trạch Nhật (`skills/khk-trach-nhat`)

**Đã kiểm**
- Gate chọn ngày của engine (Run32354) chạy qua shim JPL thay cho swisseph.
- So với swisseph thật: 8.372/8.372 cặp (việc, ngày) giống nhau, đợt kiểm khi làm PR #10.
- Kiểm lại ngày 2026-11-23 với việc 嫁娶 và 祭祀, trên hai năm 1975 và 2045: kết quả giống hệt nhau (so md5 toàn bộ output).

## Thẻ cổ thư (`knowledge`)

**Đã kiểm**: 45/45 thẻ khớp nguyên văn bản online (`cards.py --verify-online`).

**Chưa làm**: bản dịch tiếng Việt chưa được người hiệu đính (`reviewed: false`).

## Kỳ Môn Độn Giáp (`skills/khk-tam-thuc`)

**Đã kiểm**
- Độn, cục, nguyên và địa bàn chạy bằng operator engine.
- Thiên bàn, tinh, môn, thần theo phép 轉盤 của 煙波釣叟歌 tái tạo được các ví dụ 假如 của 遁甲演義:
  - 卷二: 20/21 ví dụ can trên can, 5 ví dụ 三遁, 2 ví dụ bát thần.
  - 卷一: 陽遁一局 甲子, 乙丑, 丙寅 (cả vị trí tinh, môn và tam kỳ), 甲辰旬 天禽 死門.
- Test cấu trúc toàn bộ 2 × 9 × 60 bàn.

**Nhận định**
- Ví dụ 卷二 "小滿 陽五局 壬申時 天柱…下臨九宮" không khớp. Cùng cục đó, ví dụ 庚午時 kế bên lại khớp, nên em cho là sách nhầm và không đổi quy tắc.

**KHK chọn**
- Lập cục bằng phép 拆補. 遁甲演義 dùng 超接置閏, hai phép có thể ra cục khác nhau ở ngày giáp ranh. Em chọn 拆補 vì:
  - cách lập xác định được, không phụ thuộc người tính chọn lúc nào đặt nhuận
  - đây là phép phổ biến nhất hiện nay
  - engine có sẵn bảng cục cho phép này
- Cung 5 gửi Khôn 2: mọi ví dụ trong sách đều theo cách này.
- Tên 螣蛇 白虎 玄武 là tên thông dụng, có đánh dấu `CONVENTION`, vì sách đã nạp không ghi tên ba thần này.

**Chưa làm**: phép 置閏, phái 飛盤 và 陰盤, phán cát hung của cách cục.

## Thái Ất (`skills/khk-tam-thuc`)

**Đã kiểm**
- Theo 太乙金鏡式經, quy tắc tái tạo bảng 陽局立成 430/432 ô và 隂局立成 420/432 ô.
- 9 ví dụ ở 卷五–卷九 (độc lập với bảng): khớp cả 9, tổng cộng 32 giá trị.
- Niên biểu 卷二 khớp 5 mốc năm. Ví dụ trực môn 卷一 khớp.
- Cung Thái Ất và Kế thần khớp với operator engine.

**Nhận định**
- 14 ô lệch trong bảng 卷三 đều chỉ khác một chữ số hoặc lệch dòng. Em cho là lỗi chép, nên giữ quy tắc chứ không chép theo bảng.
- Ví dụ 卷六 ghi "第二局" nhưng mọi giá trị là của cục 1. Cục 2 có ví dụ riêng ở 卷九 và cũng khớp.

**KHK chọn**
- Gốc tích niên theo 金鏡: 1.937.281 năm tính tới năm 724.
- Sách khác như 太乙統宗寶鑑 dùng gốc khác. Em chọn 金鏡 vì đây là sách duy nhất đã nạp, kiểm được từng số.

**Chưa làm**: 迫 và 擊 (sách không nói rõ chiều), 月計 日計 時計.

## Thất Chính Tứ Dư (`skills/khk-tam-thuc`)

**Đã kiểm**: so với pyswisseph tại 400 thời điểm 1920–2080.

| Thiên thể | Sai lệch lớn nhất |
|---|---|
| Mặt Trời | 0,8" |
| Mặt Trăng | 15" |
| Hành tinh | ≤ 1,6" |
| Giao điểm | 19" |
| Viễn điểm | 0,12° |

Chiều thuận hoặc nghịch hành khớp ở mọi điểm.

**KHK chọn**
- 羅睺 và 計都 mặc định theo quy ước Tống–Minh: 羅 là giao điểm giáng, 計 là giao điểm thăng. Lý do:
  - các sách luận Thất Chính (果老星宗, 星平會海) đều từ đời Minh trở về trước
  - quy ước đời Thanh của 湯若望 là quy ước lịch pháp
  - đổi được bằng `luoji_profile: QING_SHIXIAN`
- 28 tú dùng 距星 Minh–Thanh. Với bộ sao này, tú 參 nằm trước tú 觜, và output có báo.
- 十二次 chia 30° nhiệt đới, bắt đầu từ Đông chí.

**Chưa làm**
- 紫氣: giữ chặn, vì chưa có điểm gốc kiểm được. Điểm gốc của 圖書編 tính theo độ tú đời Minh, chưa quy đổi được.
- 命宮 và lời luận.

## Cách chạy lại các đối chiếu

- Test trong repo: `PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider -q skills sources knowledge web`.
- Các đối chiếu cần thư viện ngoài (lunar-python, pyswisseph, Skyfield + DE440s) không nằm trong test. Các con số ở trên là kết quả chạy ngày ghi kèm.
