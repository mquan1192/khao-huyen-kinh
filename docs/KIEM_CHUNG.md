# Bảng kiểm chứng KHK

Cập nhật 2026-11-24. Mỗi môn có bốn mục:
- **Đã kiểm**: có bằng chứng chạy lại được, kèm test hoặc lệnh.
- **Nhận định / dị bản**: chỗ sách mơ hồ hoặc các phái khác nhau.
- **KHK chọn**: phương án đang dùng và lý do. Đổi được về sau.
- **Chưa làm**.

Ranh giới chung của KHK: chỉ áp dụng quy tắc truyền thống (TRADITIONAL_RULE), không phán đoán tương lai, không tự kết luận.

## Rà soát độc lập ngày 2026-11-24

Cách làm: viết lại công thức bằng tay trong một script riêng (không dùng mã của KHK, không dùng thư viện ngoài), rồi so với output của CLI.

| Phần | Cách kiểm | Kết quả |
|---|---|---|
| Tử Vi: Mệnh, Thân, Cục, 14 chính tinh | Tính lại 144 lá số mẫu | 144/144 khớp |
| Trụ ngày | Tính từ số ngày Julius | 144/144 khớp |
| Tử Vi: một lá số đầy đủ | Soát tay 18 phụ tinh, tứ hóa, vòng Tràng Sinh, đại hạn, tiểu hạn | Khớp |
| Bát Tự | Soát tay 4 trụ, tàng can, thập thần, khởi vận (21,64 ngày chia 3) | Khớp |
| Lục Hào, Mai Hoa | Soát tay một quẻ mỗi môn (Phong → Tùy; Cổ → Đại Súc) | Khớp |
| Trạch Nhật | Soát tay 10 ngày tháng 12/2026 | Khớp |
| Kỳ Môn | Soát tay cục của một giờ | Khớp |
| Âm lịch | 14 ngày Tết (có 1985, 2007, 2030) và 6 tháng nhuận | Khớp |
| Thẻ cổ thư | Đọc lại bản dịch 45 thẻ so với nguyên văn | Ý đúng; chỉnh câu chữ 2 thẻ (`tv_hoa_ky`, `tv_thien_dieu`) |

**Đối chiếu chéo với lunar-python và iztro**: làm ngày 2026-11-25 sau khi anh Quân cho phép cài (hai thư viện để ngoài repo, chỉ dùng để kiểm). Kết quả ở mục Bát Tự, Tử Vi và Trạch Nhật bên dưới; không phát hiện lỗi tính mới, các chỗ lệch đều là dị bản đã ghi.

**Chỗ còn mỏng** (không phải lỗi tính, là phạm vi chưa phủ)
- Tử Vi mới có 14 chính tinh và khoảng 18 phụ tinh. Sách Việt thường dùng trên 100 sao.
- Bát Tự chưa có nạp âm, vòng trường sinh, hợp xung hình hại, thần sát, tuần không. (Đã bổ sung ngày 2026-11-25, xem mục Bát Tự.)
- Lá số Tử Vi chưa nhận người sinh trước 1968. (Đã nhận từ 1900, ngày 25/12/2026.)
- Chưa hiệu chỉnh giờ mặt trời thực.
- Thẻ cổ thư mới 45 thẻ.

## Lịch và tiết khí (`skills/khk-lich`)

**Đã kiểm**
- Bảng 24 tiết khí 1900–2101 tính từ lịch thiên văn JPL DE440s.
- Tứ trụ so với lunar-python:
  - 20.000/20.000 khớp (đợt kiểm khi làm PR #2).
  - Kiểm lại ngày 2026-11-23 với mẫu ngẫu nhiên mới 1976–2099 (bỏ giờ 23): 9.557/9.557 khớp.
- Giờ tiết khí so với Swiss Ephemeris (30/12/2026), chênh nhiều nhất theo từng giai đoạn: 45 giây (1900–1928), 20 giây (1929–1967), 5 giây (1968–2026), 29 giây (sau 2026). Nhận định của em: phần chênh trước 1972 do bảng tính theo UTC cố định còn Swiss Ephemeris theo UT1. Chỉ ảnh hưởng người sinh trong vòng một phút quanh giờ giao tiết nên giữ nguyên bảng.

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

**Trước 1968** (thêm ngày 2026-11-24)
- Miền Bắc dùng lịch theo múi UTC+8 tới hết 1967. `solar_to_lunar_pre1968` tính 1900–1967 theo UTC+8, profile `VN_AMLICH_UTC8_1900_1967_V1`.
- Đã kiểm 20 ngày Tết trong khoảng này theo trí nhớ về lịch đã in, chưa đối chiếu với bảng JPL.
- Dùng ở Chọn ngày, Hợp tuổi, Lịch; từ 25/12/2026 thêm Lá số (Tử Vi, Bát Tự, Sổ vận mệnh) và bài thử mù. Output có cảnh báo `LUNAR_PRE1968_UTC8`.
- Đối chiếu lunar-python 1.4.9 (25/12/2026) trên 24.836 ngày từ 01/01/1900 đến 31/12/1967: lệch 90 ngày, đều trước năm 1921; từ 1921 đến 1967 khớp hết.
- **Sửa ngày 30/12/2026**: 90 ngày nói trên nằm ở ba tháng 17/11–16/12/1914, 03/02–03/03/1916 (có mùng 1 Tết Bính Thìn) và 10/11–09/12/1920. Bảng đổi lịch của Đài thiên văn Hồng Kông, lunar-python và giờ Sóc tính theo giờ Bắc Kinh lúc đó (UTC+7:45:40) đều ra cùng một ngày, khác KHK, nên KHK đã sửa theo. Sau khi sửa, 1901–1967 khớp từng ngày với bảng Hồng Kông. Test `khop_dai_thien_van_hong_kong_1901_1966` giữ ngày đầu tháng của 66 năm.
- Năm 1900 không có trong bảng Hồng Kông, chỉ khớp lunar-python.
- Ngày 23/04/1906: KHK và bảng Hồng Kông ghi 30/3, còn tính theo giờ Sóc của JPL ra 1/4. KHK giữ theo bảng Hồng Kông.

**Miền Nam 1968–1975** (thêm ngày 30/12/2026)
- Miền Nam trước 30/04/1975 theo UTC+8. Trong khoảng đó có 110 ngày khác một ngày với lịch UTC+7 mà KHK dùng, gồm Tết 1968 và Tết 1969. Lá số Tử Vi giữ cách tính UTC+7 và in lưu ý `LICH_MIEN_NAM_1968_1975` kèm ngày âm theo lịch miền Nam.
- Sửa ngày 25/12/2026: bốn ngày 19/04/1939, 22/03/1947, 07/05/2054, 09/04/2062 từng ra ngày âm 0. Test `hai_chieu_1900_2100` đổi xuôi rồi đổi ngược mọi ngày từ 31/01/1900 đến 31/12/2100.

**Nhận định của em**
- Thuật toán Hồ Ngọc Đức đủ dùng cho người sinh từ 1968 tới nay. Hai tháng lệch đều sau năm 2070.
- Nếu cần chính xác tuyệt đối thì nên thay giờ Sóc bằng bảng JPL như đã làm với tiết khí.

## Bát Tự (`skills/khk-bat-tu`)

**Đã kiểm**: tứ trụ như phần Lịch. Thập thần và đại vận chạy bằng operator engine đã kiểm checksum, có test.

**Đối chiếu lunar-python 1.4.9 và sxtwl** (ngày 30/12/2026)
- 22.990 lá số ngẫu nhiên: bốn trụ, tuổi khởi vận (chênh dưới 2 ngày) và 8 đại vận đầu đều khớp lunar-python.
- sxtwl: trụ ngày khớp hết; trụ năm, trụ tháng khác 2 ca trước 1968, chưa tra nguyên nhân.
- Giờ Tý muộn: 2.500/2.500 khớp ở mỗi cách tính ngày. Sinh sát giờ giao tiết (trong 3 phút): 4.601/4.601 khớp, không tính các ca lunar-python lệch do sai số giờ tiết của thư viện đó.
- **Lỗi đã sửa**: KHK chỉ sinh 8 đại vận, nên người trên khoảng 80 tuổi bị báo đang ở vận thứ 8 dù vận đó đã hết (sinh 1930, xem 2026 ra vận 2007–2017). Nay sinh thêm vận tới năm xem. 2.500/2.500 ca từ 75 đến 125 tuổi khớp lunar-python.

**Bổ sung ngày 2026-11-25** (`scripts/bo_sung.py`, nguồn 三命通會 quyển 1 đến 3, bản chép zh.wikisource chữ giản thể)
- 32 câu trích trong mã đều khớp nguyên văn bản chép.
- Đối chiếu lunar-python 1.4.9 (anh Quân cho phép cài ngày 25/11, chỉ dùng để kiểm, không phải phụ thuộc):
  - nạp âm 60/60, riêng cặp 甲申乙酉 khác tên gọi (sách 井泉水, thư viện 泉中水)
  - tuần không 60/60
  - trường sinh của nhật chủ trên bốn chi: 94.768/94.768 lượt, ngày thật 1950 đến 2050
  - ca kiểm `test_cross_check_lunar_python` tự bỏ qua khi máy không cài thư viện.
- Hợp xung hình hại và 14 thần sát: không có thư viện ngoài để so. Kiểm bằng ca lấy từ chính ví dụ trong sách (vd 「如甲子人禄在寅，辰为金舆」, 「如辛丑人得庚寅，寅为丑孤辰」) và đếm tay.
- Chưa an vì bản chép không đủ: Văn Xương, Học Đường, Từ Quán, Thái Cực, Tam Kỳ, Nguyên Thần, Thiên La Địa Võng.

**Đối chiếu chéo chín bộ sách ngày 2026-11-26** (`du-lieu/so-nguon/doi_chieu.yaml`, bản đọc `docs/DOI_CHIEU_SACH.md`)
- Sách dùng: 淵海子平, 三命通會, 神峰通考, 滴天髓, 滴天髓闡微, 李虛中命書, 珞琭子三命消息賦註, 玉照定真經, cùng 協紀辨方書, 星學大成, 張果星宗 ở các bảng thần sát dùng chung.
- 10 điểm: Thiên Ất, can tàng, Lộc, Dương Nhận, trường sinh của Thổ, can âm đi nghịch, Thiên Đức, Nguyệt Đức, các sao theo tam hợp, tuổi vào vận.
- Kết quả: cả 10 điểm, cách KHK đang dùng là cách nhiều sách nhất hoặc cách có lý do suy luận rõ; không phải đổi phép tính nào.
- Thêm mới: Thiên Đức (bốn sách chép trùng nhau), nâng số thần sát lên 15.
- Hai điểm số phiếu ngang nhau (Dương Nhận của can âm, trường sinh của Thổ) được quyết bằng suy luận, lý do ghi trong bảng.

**Mở rộng cùng ngày, lần hai**: thêm 12 sách từ thư mục sách nền (五行精紀, 三命指迷賦, 五行大義, 星曆考原, 玉匣記, 黃金策, 易林補遺, 太白陰經, 奇門遁甲統宗, 太乙秘書, 星命總括, 元史 曆志), nâng lên 19 điểm trên 27 bộ sách.
- Điểm mới: Thiên Xá, Thiên Ân, Mẫu Thương (Chọn ngày), số cục theo tiết khí (Kỳ Môn), Thái Ất đi cung, bài Đại Du Niên (Hướng nhà). Cả sáu điểm các sách chép trùng bảng KHK đang dùng; test so từng ô với câu trích.
- Trường sinh của Thổ: sau khi thêm sách, cách "Thổ sinh ở Thân" có 6 sách, cách KHK dùng (Mậu sinh ở Dần) có 3 sách. Vẫn giữ cách KHK dùng, quyết bằng suy luận: các câu kia nói về hành Thổ của nạp âm và ngũ tính, còn bảng Lộc (9 sách không lệch) buộc vòng của can Mậu khởi ở Dần.
- Quái thân: 3 sách dùng, 1 sách bỏ; theo số đông, KHK in quái thân và ghi rõ sách nào dùng, sách nào bỏ.
- 8 sách nền đã đọc mà không có điểm chung, lý do ghi trong bảng; phần kinh, sử còn lại chưa đọc từng trang.

## Tử Vi (`skills/khk-tu-vi`)

**Đã kiểm**: các mục sau trùng với bộ vector của Nhật Nguyệt (MIT / CC BY) và iztro:
- Mệnh, Cục
- 14 chính tinh, phụ tinh
- đại hạn

**Dị bản**: tứ hóa can Canh và Nhâm.
- KHK theo 紫微斗數全書, đã đối chiếu nguyên văn Wikisource 卷二: Canh 陽武陰同, Nhâm 梁紫府武.
- Bản khắc 南陽堂 của Toàn Thư chép can Canh là 日武同相 (Đồng Khoa, Tướng Kỵ).
- Sách Việt hay dùng "Đồng Khoa, Âm Kỵ" cho can Canh.
- iztro đặt Khoa can Nhâm ở Tả Phù.

**KHK chọn**: giữ bảng Toàn Thư, có cảnh báo `TU_HOA_VARIANT` (anh Quân đã chốt ngày 2026-11-21).

**Tạp diệu lớp Toàn Thư** (thêm ngày 2026-11-25, `scripts/sao_phu.py`)
- Gồm vòng Bác Sĩ (12), Thiên Thương, Thiên Sứ, Tam Thai, Bát Tọa, Thiên Khốc, Thiên Hư, Giải Thần, Tuần, Triệt, Mệnh chủ, Thân chủ; lưu niên có Tang Môn, Bạch Hổ, Điếu Khách, Quan Phù, Thiên Đức, Nguyệt Đức.
- Kiểm 1: giá trị mong đợi trong `tests/test_sao_phu.py` đếm tay từ nguyên văn bài an, không lấy từ code.
- Kiểm 2: 551/551 ca không nhuận của bộ ca kiểm Nhật Nguyệt khớp cả 19 sao, Tuần, Triệt (chỉ đọc file JSON đã công bố, không chạy code ngoài).
- Để ngỏ: Thân chủ tuổi Tý, Ngọ; Tam Thai, Bát Tọa khi sinh tháng nhuận; phi thiên tam sát lưu niên.
- KHK chọn: Nguyệt Đức lưu niên khởi Tý tại Tỵ (bản chép ghi tại Tý, ngờ chép sai), có ghi chú trong output.
- **Lưu niên tứ hóa** (thêm ngày 2026-11-25): Toàn Thư không có bài riêng; KHK áp bảng tứ hóa sinh niên (Toàn Thư quyển 2) cho can năm xem, theo cách thông dụng và theo kiểu an lưu Lộc, Dương, Đà của chính sách. Test: năm xem Y cho đúng bộ tứ hóa của người sinh năm Y (10 can liền nhau), và cung ghi kèm là cung đang chứa sao. Dị bản can Canh, Nhâm, Tân giống tứ hóa sinh niên.

**Sao theo sách Việt** (thêm ngày 2026-11-25, `vn_stars: true`, tier `SACH_VIET`)
- 38 sao: vòng Thái Tuế (12) và 26 tạp diệu (Đào Hoa, Cô Thần, Quả Tú, Hoa Cái, Kiếp Sát, Phá Toái, Thiên Không, Thiên Đức, Nguyệt Đức, Thiên Quan, Thiên Phúc, Lưu Hà, Thiên Trù, Lưu Niên Văn Tinh, Thiên La, Địa Võng, Thiên Tài, Thiên Thọ, Quốc Ấn, Đường Phù, Ân Quang, Thiên Quý, Thiên Y, Thiên Giải, Địa Giải, Đẩu Quân).
- Đã kiểm: 551/551 ca không nhuận của bộ ca kiểm Nhật Nguyệt khớp cả 38 sao; một ca đếm tay trong `tests/test_sao_phu.py`.
- **Chưa kiểm với sách in.** Nguồn là Tân Biên qua bản số hóa của Nhật Nguyệt. Khi soạn, hai bảng theo trí nhớ lệch với bản đó và đã theo bản đó, ghi dị bản: Lưu Hà can Đinh, Canh; Thiên Trù can Quý.
- CLI mặc định tắt; trang Xem lá số bật và gắn dấu ᵛ.

**Đối chiếu iztro 2.6.5** (ngày 2026-11-25; 600 lá số ngẫu nhiên, năm âm lịch 1968 đến 2030, không nhuận, bật `secondary_aux_profiles` và `vn_stars`; cùng một ngày giờ âm lịch đưa vào hai bên)
- Khớp 600/600:
  - Mệnh, Thân, Cục, Mệnh chủ, can 12 cung, đại hạn (7.200/7.200 cung)
  - 14 chính tinh và độ sáng (8.400/8.400)
  - Tả Phù, Hữu Bật, Văn Xương, Văn Khúc, Lộc Tồn, Kình Dương, Đà La, Địa Không, Địa Kiếp, Hỏa Tinh, Linh Tinh, Thiên Mã
  - Hóa Lộc, Hóa Quyền, Hóa Kỵ; Tuần, Triệt
  - vòng Bác Sĩ (12 sao), vòng Thái Tuế (12 sao; iztro gọi 歲建, 晦氣, 貫索… cùng vị trí)
  - 29 tạp diệu: Tam Thai, Bát Tọa, Thai Phụ, Phong Cáo, Ân Quang, Long Trì, Phượng Các, Hồng Loan, Thiên Hỷ, Thiên Hình, Thiên Diêu, Thiên Khốc, Thiên Hư, Thiên Thương, Thiên Sứ, Giải Thần (iztro gọi 年解), Thiên Tài, Thiên Thọ, Thiên Quan, Thiên Phúc, Thiên Đức, Nguyệt Đức, Thiên Không, Cô Thần, Quả Tú, Hoa Cái, Đào Hoa (咸池), Kiếp Sát, Phá Toái
  - Thân chủ: 505/505 ca KHK đã định; 95 ca tuổi Tý, Ngọ KHK để ngỏ, sao iztro chọn đều nằm trong cặp Hỏa, Linh.
- Lệch, đều đúng vào dị bản đã ghi (đếm theo can năm của ca lệch):
  - Hóa Khoa: 58 ca, toàn can Nhâm (KHK Thiên Phủ theo Toàn Thư, iztro Tả Phù)
  - Thiên Khôi: 46 ca, toàn can Tân. Thiên Việt: 163 ca, toàn can Bính, Đinh, Tân (bản chép Toàn Thư 「丙丁猪狗位」, iztro theo 豬雞). Từ 22/12/2026 KHK theo bản khắc Toàn Thư, trùng bảng iztro ở ba can này; chưa chạy lại iztro
  - Thiên Trù: 59 ca, toàn can Quý (Tuất hay Hợi)
  - Thiên Quý: khớp 115/600 (sách Việt đếm nghịch từ Văn Khúc, iztro đếm thuận)
  - Vòng Tràng Sinh: năm dương khớp 3.708/3.708 cung; năm âm lệch vì Toàn Thư 「男命顺数、女命逆数」, iztro theo dương nam âm nữ.
- Không so được: iztro không có Lưu Hà, Quốc Ấn, Đường Phù, Thiên La, Địa Võng, Thiên Y, Thiên Giải, Địa Giải, Đẩu Quân, Lưu Niên Văn Tinh; KHK không an Thiên Vu, Thiên Nguyệt, Âm Sát, Phi Liêm theo chi năm, Giải Thần theo tháng, vòng Tướng Tinh.
- Tháng nhuận (76 ca, 19 tháng nhuận trùng ở hai lịch): nửa sau tháng khớp như ca thường; nửa đầu lệch Mệnh, Thân vì KHK tính tháng nhuận là tháng sau (Toàn Thư), iztro tính nửa đầu vào tháng trước. Đây là quy ước đã chọn, không phải lỗi.
- Nhận định của em: lớp `SACH_VIET` giờ có hai nguồn số hóa độc lập cùng khớp (Nhật Nguyệt và iztro) cho 17 trên 26 tạp diệu; vẫn chưa thay được việc đối chiếu bản in Tân Biên.

**Đối chiếu iztro 2.7.1** (ngày 30/12/2026; 4.500 lá số ngẫu nhiên, sinh 1900 đến 2060, trong đó 3.000 lá nhập ngày dương 1901–1967)
- So được 4.389 lá; còn lại là 93 ca tháng nhuận bỏ qua, 8 ca thuộc ba tháng âm lịch và 10 ca vượt 12 đại hạn, hai lỗi này đã sửa.
- Khớp hết: Mệnh, Thân, 14 chính tinh, Khôi Việt, đại hạn, đại hạn đang đi, Thái Tuế, tuổi mụ. Tiểu hạn khớp tới 120 tuổi, iztro không tính ngoài mức đó.
- Lệch ở dị bản đã chốt: Hóa Khoa can Nhâm, Thiên Trù can Quý, Thiên Quý, vòng Tràng Sinh năm âm.
- **Lỗi đã sửa**: người sinh khoảng 1900–1905 xem năm 2026 không lập được lá vì đã đi hết 12 đại hạn. Nay lá vẫn ra, `dai_han` ghi `AFTER_LAST_DAI_HAN`, tiểu hạn và lưu niên tính như thường.

**Khôi Việt, Hỏa Linh** (thêm ngày 2026-11-24)
- Bản chép Toàn Thư chỉ cho cặp cung (Khôi Việt) và cặp cung khởi (Hỏa Linh), chưa định sao nào ở cung nào.
- Trang Xem lá số bật `secondary_aux_profiles` và gắn dấu ° cho bốn sao này:
  - Khôi Việt theo câu quyết cũ 甲戊庚牛羊 (profile `OLD_VERSE_ORDERED_PRACTITIONER_V1`).
  - Hỏa Linh đếm thuận từ cung khởi theo giờ sinh (profile `REINTERPRETED_HOUR_ADVANCE_SECONDARY_V1`).
- Dị bản: sách Việt (Tân Biên) an Khôi Việt can Canh, Tân ở Ngọ, Dần; Linh Tinh đếm nghịch với dương nam, âm nữ. KHK chưa làm bản này.
- CLI mặc định vẫn tắt, để output gốc chỉ chứa phần có nguyên văn.

**Lá số mẫu của Toàn Thư** (thêm ngày 22/12/2026)
- 114 lá số in trong bản khắc, chép ở `du-lieu/tri-thuc/tu_vi/`: 101 lá khớp trọn ở các sao được kiểm, các lá còn lại ghi chỗ khác ở khóa `lech`. Test: `khop_la_so_toan_thu`.
- Khôi Việt đổi theo bản khắc: Bính, Đinh ở Hợi, Dậu; Tân có Khôi ở Ngọ, Việt ở Dần.

## Lục Hào (`skills/khk-luc-hao`)

**Đã kiểm**
- 64 quẻ, gồm 世應, 納甲, 六親, dựng theo quy tắc đối chiếu với 增刪卜易 八卦各宮全圖: 64/64 khớp.
- Bảng trong sách có 5 lỗi chép, ghi ở `data/PROVENANCE.md`. Tên 山雷顧 được sửa thành 頤.
- 六沖 tính ra đúng 10 quẻ sách nêu.
- Tái tạo được ví dụ 家人之賁 và 伏神 quẻ 遁.

**Đối chiếu với 火珠林 ngày 2026-11-26** (`docs/DOI_CHIEU_SACH.md`)
- Phục thần: hai sách chép như nhau (tìm ở quẻ đầu cung).
- Quái thân: 火珠林 dùng, 增刪卜易 bác. KHK không dùng để luận, nay in thêm `quai_than` theo 火珠林 kèm lời 增刪卜易. Kiểm: mười hai quẻ tiêu tức ra đúng tháng của quẻ.
- 卜筮正宗: bản công khai mới có bài tựa, chưa đối chiếu được.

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

**Giờ hoàng đạo** (web, thêm ngày 2026-11-24)
- Công thức 12 thần theo chi ngày (青龍 khởi Thân với ngày Tý, Ngọ; rồi Tuất, Tý, Dần, Thìn, Ngọ) khớp 47/48 ô của bảng 六十日時辰定局 (協紀辨方書 卷32) đã chép trong `artifact/`.
- Ô còn lại (ngày 庚申, giờ 未): bản chép thiếu chữ 玉堂, không mâu thuẫn với công thức. Test: `web/tests/test_xem_ngay.py`.

**Lịch vạn niên** (web, thêm ngày 2026-11-25, `web/lich_thang.py`, trang "Lịch")
- Không đặt quy tắc mới: âm lịch, can chi ngày, trực, thần sát trong ngày lấy từ engine Trạch Nhật; can chi tháng, năm và tiết khí từ `khk-lich`; nạp âm từ `bo_sung.py`.
- Thần hoàng đạo, hắc đạo của ngày: nguyên văn 協紀辨方書 卷七 義例五 黄道黒道 (bản Tứ Khố trên Wikisource): 「其法則寅申青龍起子卯酉起寅辰戌起辰巳亥起午子午起申丑未起戌順行十二辰月起日則建寅之月子日為青龍丑日為明堂日起時則子日申時起青龍酉時為明堂依次順數」. Cùng một phép cho ngày (theo nguyệt kiến) và cho giờ (theo chi ngày). 寶光 là tên sách đặt cho 天德 hoàng đạo để khỏi lẫn với Thiên Đức tam hợp.
- Trực: 卷四 建除十二神 「每月交節則疊兩值日其法從月建上起建 … 如正月建寅則寅日起建順行十二辰」. Trực của engine khớp phép đếm này ở mọi ngày đã thử.
- Đối chiếu lunar-python 1.4.9 trên 33.969 ngày (1968 đến 2060):
  - can chi ngày, nạp âm ngày, chi xung: 33.969/33.969
  - giờ hoàng đạo: 203.814/203.814 giờ
  - trực và thần ngày: 33.453/33.969 theo cách của engine; 33.969/33.969 khi ngày giao tiết tính cả ngày theo tháng mới (trường `alt`)
  - âm lịch: 32.621 ngày trùng, 1.348 ngày lệch, đều nằm trong các tháng lịch Việt Nam (UTC+7) khác lịch Trung Quốc (UTC+8), vd Tết 1985, tháng 2/2030, 2053. Đây là khác biệt múi giờ đã biết, không phải lỗi.
- **Dị bản ngày giao tiết**: 516 ngày lệch ở trên đều là ngày giao tiết (512 ngày có tiết rơi sau 12:00, 4 ngày thuộc mục múi giờ bên dưới). Engine xét nguyệt kiến của ngày lúc 12:00 nên còn tính tháng cũ; lịch in thông dụng (và lunar-python) tính cả ngày theo tháng mới, tức trực ngày giao tiết lặp lại trực hôm trước. KHK giữ cách của engine cho thống nhất với trang Chọn ngày, và ghi kèm cách thứ hai ở `alt`, trang web nhắc một dòng ở đúng những ngày đó.
- Trước năm 1976 engine xét trưa theo giờ UTC+8 (giờ Sài Gòn cũ), còn `khk-lich` trên lịch dùng UTC+7: 4 ngày trong giai đoạn 1968 đến 1975 hai bên lệch tháng, output có cảnh báo `MONTH_BOUNDARY`.
- **Nhị thập bát tú** (thêm ngày 2026-11-25): 28 sao trực ngày luân phiên liên tục, sao của ngày = `TU[(ordinal + 24) % 28]`, thất chính lặp 7 ngày (角木 亢金 氐土 房日 心月 尾火 箕水). Khớp lunar-python trên đủ 73.049 ngày 1901 đến 2100; 1/1/2000 là sao Vị, trùng một trang lịch vạn niên Việt Nam độc lập (báo Hà Tĩnh). Mọi Chủ nhật đều rơi vào Phòng, Hư, Mão, Tinh, đúng câu 「密日者乃房虚星昴四宿七政屬日」 (卷三十六 辨譌). Cùng chỗ đó sách viết 「西域二十八宿分屬七政其日各有宜忌與中國風俗逈然不同 … 並不可從」, nên KHK chỉ ghi tên sao và thất chính để đối chiếu lịch in, không chép nghi kỵ từng sao, không tính vào Chọn ngày.
- **Tuổi xung đủ can chi** (thêm ngày 2026-11-25): mỗi ngày ghi 5 năm can chi có chi bị chi ngày xung, kèm loại theo 卷三十三: 「本命地支切忌四柱地支衝之若又天干尅命干者名天尅地衝」, 「並忌天比地衝 … 如甲子忌甲午」, 「又忌日納音尅化命納音而地支相衝者 … 具表扵後」. Loại thiên khắc, thiên tỷ khớp hàm `relation()` của engine (quyển 33) ở đủ 60 × 5 cặp; loại nạp âm khắc khớp đủ 60 dòng bảng của sách (甲子忌戊午, 乙丑忌己未 …), bảng chép nguyên trong test. Năm sinh liệt kê theo năm can chi (đổi ở Tết hoặc Lập Xuân), người sinh quanh Tết nên xem lại can chi năm sinh.
- Để ngỏ: lịch chưa có sao tốt xấu theo Ngọc Hạp; âm lịch trước 1968 chưa đối chiếu với lịch in.

**Lịch một ngày cho dashboard** (web, thêm ngày 2026-12-11, `web/lich_ngay.py`, `GET /api/lich-ngay`)
- Thay dịch vụ `almanac-widget` (lunar-vn 1.4.0 và lunar-python 1.4.8) của repo `qhome-homepage`. So hai bên từng ngày từ 01/01/2026 đến 31/12/2027 (730 ngày):
  - âm lịch, can chi ngày, tên năm âm lịch, ngũ hành nạp âm, hướng Hỷ thần, hướng Tài thần: 730/730;
  - trực và thần ngày: 717/730; 13 ngày lệch đều là ngày giao tiết sau 12:00 (mục "Dị bản ngày giao tiết" ở trên), `alt` của KHK trùng almanac ở cả 13 ngày; hoàng đạo hay hắc đạo lệch 9 trong 13 ngày đó, dòng "Ngày mai" lệch 9 ngày đứng trước;
  - tên thần: almanac ghi 天德 (Thiên Đức), KHK ghi 寶光 (Bảo Quang) như Hiệp Kỷ quyển 7 (60 ngày, chỉ khác tên);
  - hướng Phúc thần: 73/730. Almanac dùng bảng thứ hai của lunar-python (坎坤乾巽艮…); KHK theo 福神方位歌 của Ngọc Hạp Ký 「甲乙東南是福神，丙丁正東是堪宜，戊北己南庚辛坤，壬在乾方癸在西」, trùng bảng thứ nhất của lunar-python. Chỉ ngày can 庚 hai bảng trùng;
  - việc nên làm, kiêng (26 việc × 730 ngày): 9.393/18.980 ô trùng (49,5 %). Almanac lấy bảng nghi kỵ có sẵn của lunar-python, KHK lấy kết quả từng việc của engine Trạch Nhật (quyển 11); việc vừa nghi vừa kỵ KHK không xếp bên nào. Ba mục đầu hiện trên thẻ khác nhau gần như mọi ngày vì khác nguồn và khác thứ tự.
- Hỷ thần: 卷七 「甲巳日艮方寅時乙庚日乾方戌時丙辛日坤方申時丁壬日離方午時戊癸日巽方辰時」, Ngọc Hạp Ký 喜神方位歌 chép như nhau. Tài thần: Ngọc Hạp Ký 財神方位歌 「甲乙東北是財神，丙丁向在西南尋，戊己正北坐方位，庚辛正東去安身，壬癸原來正南坐」. Tài thần, Phúc thần chỉ có ở sách lịch tục nên nhãn `FOLK_CUSTOM`. Test: `web/tests/test_lich_ngay.py` (bảng mười can chép tay từ câu trích).
- Lệnh so: `qhome-homepage` có `almanac-widget/`; xem mô tả PR của KHK cho hai script dump và so.

**Lớp tục lệ Việt** (web): Kim Lâu, Hoang Ốc, Tam Tai, Tam Nương, Nguyệt Kỵ là tục dân gian, không có trong 協紀辨方書. Giao diện tách riêng, không cộng vào điểm.

**Tháng đại lợi cưới** (web, thêm ngày 2026-11-25): 協紀辨方書 卷三十六 辨譌 chép nguyên phép 「其法以女命為主子寅辰午申戌六陽年自本命前一月向前順數丑夘己未酉亥六隂年自本命後一月向後逆數第一月為大利 … 至第七月又復一轉」 và bác nó (「惑世誣民則未有如合婚大利月之尤甚者 … 今已奏准刪除」); engine cũng loại (`J2_PERSON_SITE_SOURCE_PROFILE.yaml`). KHK chỉ báo trong lớp tục lệ, không tính điểm. Test lấy chính câu tự kiểm của sách: tháng thứ 12 là chi tuổi, tháng thứ 6 là chi xung. Ra cặp tháng Tý Ngọ 6 và 12, Sửu Mùi 5 và 11, Dần Thân 2 và 8, Mão Dậu 1 và 7, Thìn Tuất 4 và 10, Tỵ Hợi 3 và 9. Chưa đối chiếu với lịch in Việt Nam; tháng theo số tháng âm lịch, tháng nhuận theo số tháng (Giả định cần xác nhận).

**Nhận định của em**: mức "Khá" (5–6 điểm) gần như không xuất hiện với các việc không phải làm nhà, vì thang điểm chỉ là cách hiện ba mức của sách.

## Thẻ cổ thư (`knowledge`)

**Đã kiểm**: 45/45 thẻ khớp nguyên văn bản online (`cards.py --verify-online`).

**Chưa làm**: bản dịch tiếng Việt chưa được người hiệu đính (`reviewed: false`). Ngày 2026-11-24 đã đọc lại cả 45 thẻ và chỉnh câu chữ 2 thẻ, nhưng đó vẫn là máy tự soát.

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
- Lập cục bằng phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) từ ngày 11/12/2026, theo 超神接氣置閏訣 và 超接引例 của 遁甲演義 卷一. Trước đó KHK dùng phép sách bổ (拆補). Lý do đổi: 5 sách có câu trích trong sổ đối chiếu chép phép này (`docs/DOI_CHIEU_SACH.md`, mục km_sieu_than; lượt tra kho sách ngày 26/11/2026 đếm 6 sách) và chủ dự án chọn theo đa số sách.
  - Mỗi khối 15 ngày mở bằng 甲子, 己卯, 甲午 hoặc 己酉 dùng trọn một tiết; chỉ đặt nhuận ở 芒種 và 大雪; đổi nguyên vào giờ Tý.
  - Sách bổ còn là dị bản (`profile: CHAIBU`). Kết quả luôn kèm cục của phép kia (`other_arrangement`), và có dòng ghi chú khi hai phép khác cục. Dòng ghi chú về ngưỡng đặt nhuận chỉ hiện ở những ngày ngưỡng 8, 9, 10 cho tiết khác nhau.
  - Đếm trên 1968–2060, giờ Việt Nam: hai phép khác cục ở 10.716 trên 33.969 ngày (31,5%); test `test_so_ngay_hai_phep_khac_cuc_1968_2060` đếm lại số này.
  - Ngưỡng đặt nhuận là lựa chọn của KHK: cách từ 8 ngày lịch, vì sách đếm cả ngày phù đầu (ví dụ 丙戌年: phù đầu mồng 1, 芒種 mồng 9, 「竒超九日則當置閏」). Ngưỡng 9 và 10 ngày là dị bản (`zhirun_min_days`); so với ngưỡng 8, bảng khối khác ở 2.700 và 5.130 ngày của 1968–2060, và trùng hẳn từ 26/06/2019 tới 11/06/2033.
  - Test dựng lại ví dụ 丙戌年 của sách: 芒種 siêu, 芒種 nhuận, rồi 夏至 tiếp sau 7 ngày, đúng ngày 己酉 sách ghi.
  - Giới hạn: tiết khí của KHK là định khí (JPL); sách thời Minh dùng bình khí, nên năm đặt nhuận có thể khác lịch cổ. Mục 又引證 của cùng sách lại tính theo sách bổ (殘局, 補局); KHK chưa dựng lối pha hai phép đó.
- Cung 5 gửi Khôn 2: mọi ví dụ trong sách đều theo cách này.
- Tên 螣蛇 白虎 玄武 lấy theo 欽定協紀辨方書 卷35 và 遁甲演義 卷3 (đối chiếu ngày 2026-11-26); dị danh 勾陳 朱雀 cho vị thứ năm, thứ sáu có ở 奇門遁甲統宗 và là 一説 trong 協紀.

**Chưa làm**: phái 飛盤 và 陰盤, phán cát hung của cách cục.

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
- Cung theo độ tú của sách (`cung_sach`, thêm ngày 2026-11-26): ranh lấy từ bảng 黃道十二次宿度 của Thụ Thời lịch (元史 卷五十四), là số gốc mà 張果星宗, 星學大成, 星命總括 chép tròn lại. Đã kiểm bằng vị trí 28 sao mốc năm 1281 (pyswisseph, `tools/gen_cung_do.py`): bề rộng các tú đo theo cách của sách khớp bảng 黃道宿度 trong 0,35 độ cổ; mười hai ranh cách đều 30° theo xích kinh, lệch dưới 0,25°. Ranh gắn với sao nên trôi theo tuế sai (khoảng 10,4° tính tới năm 2026), vì vậy cung theo sách lệch khoảng 14° so với mười hai thứ chia từ Đông chí; KHK in cả hai. Thiên thể sát ranh dưới 0,8° có cờ `near_boundary`. Vĩ độ hoàng đạo của thiên thể không tính (Mặt Trăng lệch tối đa khoảng 5°), giống cách sách chỉ ghi độ dọc hoàng đạo.

**Chưa làm**
- 紫氣: giữ chặn, vì chưa có điểm gốc kiểm được. Điểm gốc của 圖書編 tính theo độ tú đời Minh, chưa quy đổi được.
- 命宮 và lời luận.

## Bát Trạch (`web/bat_trach.py`, thêm ngày 2026-11-25)

- Nguồn: 陽宅十書 trong 欽定古今圖書集成 博物彙編 藝術典 卷675 (論福元第二, 起男女上中下元訣, 三元甲子福德宮定局) và 卷676 (論大遊年第三), bản chép trên Wikisource. 八宅明鏡 không có bản công khai.
- Cung mệnh (phúc nguyên): 「弘治十七年甲子以後上元 … 嘉靖四十三年以後中元 … 萬曆五十二年以後為下元」, nam 「上元甲子起一位 … 中元甲子起巳位即巽 … 下元甲子起兌位 … 以上逆數男五寄坤宮」, nữ 「上元甲子起五位 … 中元甲子起二位即坤 … 下元甲子起八位即艮 … 以上順數女五寄艮宮」. Khớp đủ 180 dòng bảng 三元甲子福德宮定局 của sách (bảng chép nguyên trong test) và hai ví dụ trong sách (中元 乙丑 nam là Chấn, 丙寅 nữ là Tốn). Cũng trùng công thức thông dụng ngày nay (1984: nam Đoài, nữ Cấn).
- Sao tám phương: bài 大遊年 nguyên văn tám câu; khớp đoạn 圖說 (cửa Càn) và lời dặn cho người cung Khảm, cung Ly trong mục 東四位宅圖說.
- Sách bảo chỉ người có bát quái, nhà chỉ có tám phương (「蓋宅但可謂八方，不可謂八卦」), nên KHK không tính "trạch quái" theo hướng ngồi của nhà, không chấm điểm nhà. Các lớp khác của sách (穿宮, 元空裝卦, cửa, giếng, bếp) chưa làm.
- Mốc năm: sách chỉ nói 「生人之年」. KHK lấy năm âm lịch (như lá số); người sinh giữa Tết và Lập Xuân được hiện thêm cung theo Lập Xuân, có lưu ý `YEAR_BOUNDARY`.

## Cách chạy lại các đối chiếu

- Test trong repo: `cargo test --workspace` (chạy trong `rust/`). Các tên `test_*.py` và lệnh `python …` ở trên là của bản Python đã lưu trữ; kết quả của bản đó được giữ trong bộ mẫu `rust/crates/*/tests/mau`.
- Các đối chiếu cần thư viện ngoài (lunar-python, iztro, pyswisseph, Skyfield + DE440s) không nằm trong test. Các con số ở trên là kết quả chạy ngày ghi kèm.
