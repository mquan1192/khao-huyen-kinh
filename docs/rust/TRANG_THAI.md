# Tiến độ chuyển KHK sang Rust

Kế hoạch: [KE_HOACH.md](KE_HOACH.md). Khác biệt có chủ ý: [KHAC_BIET.md](KHAC_BIET.md). Chủ dự án chọn thứ tự "Rust trước, giao diện sau" và cho tự merge các PR của đợt Rust khi kiểm đạt (19/12/2026). Bản đang chạy trên LXC `web`: `v2.8.1`, từ ngày 01/01/2027 (dòng R7t), đăng nhập bật từ 01/01/2027 (dòng R7s).

| Chặng | Phần | Trạng thái | Bộ ca mẫu | PR |
|---|---|---|---|---|
| R0 | Skill Rust, kế hoạch | Xong |  | #156 |
| R1 | Workspace `rust/`, lệnh `khk`, `golden.py`, CI `rust.yml` | Xong |  | #157 |
| R2 | Lịch (`khk-lich`, `khk lich`) | Xong | 4.187 ca: 4.186 khớp, 1 khác biệt đã biết | #157 |
| R2 | Âm lịch Việt (`khk_lich::am_lich`, dùng chung cho Tử Vi, Mai Hoa, Trạch Nhật) | Xong | 94.607 ca (mọi ngày 1900-2100, đổi ngược từng tháng): khớp hết | #158 |
| R2 | Bát Tự (`khk-bat-tu`, `khk bat-tu`) | Xong | 2.830 ca: 2.828 khớp, 2 khác biệt đã biết | #160 |
| R2 | Tử Vi (`khk-tu-vi`, `khk tu-vi`) | Xong | 3.694 ca: 3.693 khớp, 1 khác biệt đã biết | #160 |
| R2 | Lục Hào, Mai Hoa (`khk-dich`, `khk luc-hao`, `khk mai-hoa`) | Xong | Lục Hào 6.527 ca: 6.525 khớp, 2 khác biệt đã biết; Mai Hoa 4.207 ca: 4.206 khớp, 1 khác biệt đã biết | #159 |
| R2 | Trạch Nhật (`khk-trach-nhat`, `khk trach-nhat`, có `--format text`, `--list-actions`) | Xong | JSON 2.106 ca, bản chữ 116 ca: khớp hết | #162 |
| R2 | Tam Thức: Kỳ Môn, Thái Ất, Thất Chính (`khk-tam-thuc`, `khk tam-thuc`) | Xong | 4.971 ca: 4.970 khớp, 1 khác biệt đã biết | #160 |
| R2 | Sổ vận mệnh (`khk-van-menh`, `khk van-menh`, JSON và Markdown) | Xong | JSON 2.358 ca: 2.357 khớp; Markdown 907 ca: 906 khớp; mỗi loại 1 khác biệt đã biết | #162 |
| R2 | Phong thủy, văn khấn, thẻ cổ thư (`khk-tri-thuc`) | Xong | Phong thủy 3.364 ca: 3.362 khớp, 2 khác biệt đã biết; văn khấn 1.831 ca: 1.830 khớp, 1 khác biệt đã biết; thẻ 277 ca: khớp hết | #162 |
| R2 | Bản chữ Lục Hào, Mai Hoa (`--format text`) | Xong | Lục Hào 6.527 ca, Mai Hoa 4.207 ca: khớp như bản JSON | #162 |
| R3 | Máy chủ `khk-web` (axum, mọi đường dẫn của `web/server.py`, phòng vệ, bộ đệm) | Xong | `golden_web.py`, 7 hồ sơ: 2.068 yêu cầu, 2.044 khớp, 24 khác biệt đã biết (KHAC_BIET mục 18–27) | #163 |
| R4 | Mockup: 3 hướng A, B, C; anh chọn C + trời sao A (bản D), góp ý rồi duyệt mẫu D2 ngày 20/12/2026 | Xong | Đặc tả `docs/rust/GIAO_DIEN.md` theo D2 | |
| R4a | Nền giao diện mới (crate `khk-giao-dien`, tài sản băm tên nén sẵn, `KHK_GIAO_DIEN`, `/phan/*`, công cụ đo và chụp) và Trang chủ đầy đủ | Xong | Trang chủ: HTML 7,2 KB, JS 12,8 KB, CSS 10,7 KB (gzip), 3 lớp kính; golden_web chế độ `cu` vẫn khớp | #165 |
| R4b | Lá số (Tử Vi, Bát Tự, Sổ) | Xong | Ngân sách gzip HTML/JS/CSS: 3,7/16,5/11,1 KB, 2 lớp kính; có kết quả thêm khoảng 14,3 KB. Ghi chú: GIAO_DIEN.md § 11 | #166 |
| R4c | Chọn ngày, Lịch, Văn khấn | Xong | Ngân sách gzip HTML/JS/CSS: Chọn ngày 7,2/15,4/9,6 KB, Lịch 13,4/12,5/9,6 KB, Văn khấn 4,0/13,9/7,4 KB. Ghi chú: GIAO_DIEN.md § 9 | #166 |
| R4d | Phong thủy (năm bước, Bát Trạch, Huyền Không, Thước Lỗ Ban) | Xong | Ngân sách gzip HTML/JS/CSS: 27,9/18,8/11,5 KB, 3 lớp kính; có kết quả thêm khoảng 13,5 KB. Ghi chú: GIAO_DIEN.md § 12 | #166 |
| R4e | Từ điển, Hỏi một việc, Công cụ khác, Về QMystic | Xong | Ngân sách gzip HTML/JS/CSS: Từ điển 33,6/12,8/6,5 KB, Hỏi 4,1/15,1/8,2 KB, Công cụ 7,8/15,1/8,2 KB, Về 16,7/12,1/6,9 KB. Ghi chú: GIAO_DIEN.md § 10 | #166 |
| R4f | Rà soát độc lập (ngữ cảnh mới), sửa theo rà soát, đổi mặc định sang `moi` | Xong | Rà soát: 0 lỗi chặn, 6 điểm nên sửa, 10 điểm nhỏ, đã sửa hết (GIAO_DIEN.md § 13). Sửa thêm lỗi trụ ngày Bát Tự giờ Tý muộn trong `/api/xuat-md` ở cả Python và Rust; golden_web ghep 340/340 | #167 |
| R5 | Pipeline phát hành: build musl tĩnh, nhúng `web/static`, ký minisign, R2, script cài và quay về bản trước (`docs/rust/PHAT_HANH.md`) | Xong | `golden.py` 16 khóa và `golden_web.py` 7 hồ sơ chạy trên bản musl: khớp như bản glibc | #164 |
| R5b | Đạt hợp đồng trang của LXC `web` (khk.qhome.cloud): `GET /healthz`, chạy ở gốc `/`, nghe 127.0.0.1:8090, `/var/lib/khk`, `/etc/qhome/sites.env` (PHAT_HANH.md § 7) | Xong | RSS 16 MB khi rảnh, đỉnh 27 MB khi 16 yêu cầu cùng lúc (136 lượt, mọi môn); đề xuất `ram_mb: 128` | |
| R5c | Bản phát hành Rust đầu tiên `v2.0.0` (Environment `release` và 6 secret do chủ dự án đặt 20/12/2026) | Xong | Đã lên GitHub và R2 `qplat-releases/khk/v2.0.0/`; kiểm SHA-256 và chữ ký đạt 21/12 | #170 |
| R5d | `v2.0.1`: ô tìm Từ điển (#171), canonical theo `QHOME_URL_KHK`; bản nâng trên LXC `web` (qmystic.qhome.cloud, v2.0.0 đã chạy thử từ 21/12, đỉnh 39 MB) | Xong | Chủ dự án báo bản v2.0.1 chạy được ngày 22/12/2026; chưa có báo cáo của phiên cài | #172 |
| R6a | Đóng băng bộ ca mẫu đã khớp Python để test Rust đối chiếu mà không cần Python (mục "Bộ mẫu đóng băng") | Xong | 16 bộ ca của các môn (`khk-cli`), 6 hồ sơ API (`khk-web`), 1,9 MB; `trach-nhat-text` trước đây so nhầm đường, nay so đúng: 116/116 khớp | |
| R6b | Cất bản Python lên R2 `khk/luu-tru/` bằng tag `vX.Y.Z-python` (PHAT_HANH.md § 9) | Xong | Tag `v2.0.1-python` (commit `aecfdd7`): `khk/luu-tru/khk-python-aecfdd726985.tar.gz`, 6.827 tệp, 31.848.152 byte, SHA-256 `921f6977b031ae37be4125c8223802c46ab39625eff94db1042310f66c81c2d3`. Chữ ký đạt, đọc lại từ R2 khớp, đóng gói lại ở máy khác ra cùng mã băm | #180 |
| R6c | Công cụ của repo bằng Rust (`khk-cong-cu`): sinh dữ liệu từ YAML, kiểm sổ nguồn, thẻ, phong thủy, văn khấn, và kiểm câu trích với Wikisource | Xong | 9 tệp sinh khớp từng byte với bản Python; `kiem` chạy trong `cargo test` | #183 |
| R6d | Gỡ bản Python, `artifact/`, giao diện cũ và biến `KHK_GIAO_DIEN`; gom dữ liệu về `du-lieu/`; skill gọi `khk`; CI và các bước kiểm chỉ dùng cargo; trang KB sinh bằng `khk-cong-cu` | Xong | Bộ mẫu của mọi môn và 6 hồ sơ API vẫn khớp | #183 |
| R7a | `v2.1.0`: gộp các tính năng từ sách mới, bản đồ khuôn mặt, tiếng Anh và tiếng Nhật; trang Lịch đi qua chỗ tính (`KHK_MAX_CONCURRENCY`), bộ đệm kết quả có trần tổng 16 MB | Xong | 32 người cùng mở lịch cả năm: đỉnh RAM từ 443 MB xuống 69 MB, mọi yêu cầu trả 200 (PHAT_HANH.md § 7) | #188 |
| R7b | `v2.1.1`: thay `v2.1.0` (tag có nhưng phát hành dừng ở bước test, không có gói); trang chủ mở được trong tháng nhuận, bỏ ô Quẻ giờ; test không còn phụ thuộc giờ chạy; gồm cả #189, #190, #191 | Xong | Bộ test ở cấu hình mặc định đạt ở 49 thời điểm giả lập từ 12/2026 đến 12/2029 | #192 |
| R7c | `v2.1.2`: `v2.1.1` cộng số phiên bản ở chân trang mọi trang (#193), không đổi phép tính. Chủ dự án chốt ngày 22/12/2026; thay `v2.1.1` (đã phát hành, chưa deploy) trong hàng chờ | Xong | Số ở chân trang lấy từ tệp `VERSION` lúc build. Đã chạy trên LXC `web` ngày 23/12/2026, trước 15:57 | #194 |
| R7d | `v2.2.0`: `v2.1.2` cộng Q Kit 4.0 và giao diện màn hình lớn (#195, #196), sửa theo audit 23/12 (#197), mở cho công cụ tìm kiếm và API hôm nay chạy được trong tháng nhuận (#198), giữ theme khi bị ép tối (#199). Chủ dự án chốt ngày 23/12/2026 | Xong | Bộ test đạt ở 49 thời điểm giả lập; gói phát hành: SHA-256 và chữ ký đạt, 36 địa chỉ trong `sitemap.xml` trả 200 | #200 |
| R7e | Deploy gộp `v2.2.0` lên LXC `web`, nâng từ `v2.1.2` (cũng là bản quay lại) | Xong | Theo báo cáo của phiên cài ngày 23/12/2026: 17 đường dẫn trả 200, các trang hết `noindex`, đỉnh RAM 56 MB trên giới hạn 128 MB, không khởi động lại, log không có lỗi. Chưa thử: chạm điểm ở `/khuon-mat` bằng điện thoại, đổi ngôn ngữ bằng nút trên trang thật | |
| R7f | `v2.3.0`: `v2.2.0` cộng trang Khoa học (#202), thẻ "Hướng dẫn và giải nghĩa" ở mọi trang và mọi công cụ, câu chữ tiếng Việt rà lại, bỏ mã máy lẫn trong câu, trang Về có danh sách các mục, README cập nhật. Chủ dự án chốt đưa vào hàng chờ deploy ngày 23/12/2026 | Xong | GIAO_DIEN.md § 19, § 20. Gói phát hành: SHA-256 và chữ ký đạt, 37 địa chỉ trong `sitemap.xml` trả 200 | #203, #204 |
| R7g | Deploy `v2.3.0` (commit `a948805abead`) lên LXC `web`, nâng từ `v2.2.0` (cũng là bản quay lại; `v2.1.2` còn trên máy) | Xong | Theo báo cáo của phiên cài ngày 24/12/2026: 18 đường dẫn trả 200, đỉnh RAM 53 MB trên giới hạn 128 MB, không khởi động lại, log trống. `/khoa-hoc` đủ bốn tab, đổi ba ngôn ngữ đúng, chạm điểm ở `/khuon-mat` đúng trên trình duyệt giả lập cỡ điện thoại. Chưa thử: `/khuon-mat` trên điện thoại thật | |
| R7h | `v2.4.0`: `v2.3.0` cộng menu xếp lại, nút cài đặt có cụm gạt Sáng, Tối, Tự động theo giờ mặt trời, trang Khuôn mặt nhập năm sinh, kinh luân lùi ra mép, cột hướng dẫn trên màn hình rộng, giãn dòng đoạn văn (#206). Chủ dự án chốt đưa vào hàng chờ deploy ngày 24/12/2026 | Xong | GIAO_DIEN.md § 2 | #206 |
| R7i | Deploy `v2.4.0` (commit `ed2ea2214465`) lên LXC `web`, nâng từ `v2.3.0` (cũng là bản quay lại; `v2.2.0` còn trên máy) | Xong | Theo báo cáo của phiên cài ngày 24/12/2026: 18 đường dẫn trả 200, đỉnh RAM 54,6 MB trên giới hạn 128 MB, không khởi động lại, log trống. Cụm gạt Sáng, Tối, Tự động đổi đúng; `/khuon-mat` nhập năm sinh và chạm điểm đúng; chủ dự án đã thử trên điện thoại thật, mạng 4G. Chưa thử: Safari, Firefox | |
| R7j | `v2.4.1`: `v2.4.0` cộng sửa lỗi năm sinh trước 1968 ở Lá số, Bát Tự, Sổ vận mệnh và Thử mù, Sổ cho trẻ chưa tới đại hạn đầu, bốn ngày từng ra ngày âm 0 (#210), chế độ Tự động không theo nền tối do trình duyệt ép (#209). Không ra tag, gộp vào `v2.5.0` | Xong | KIEM_CHUNG.md, GIAO_DIEN.md § 3.5. Lỗi người sinh khoảng 1900 đến 1905 khi xem năm 2026 sửa ở R7p | #209, #210 |
| R7k | `v2.5.0`: `v2.4.1` cộng ô ngày giờ dùng chung ở mọi trang, xem Bát Tự khi không rõ giờ sinh, menu hiện đủ từ 1440 px (#213), bố cục cho màn 1920×1080 zoom 150% (#214), nâng Q Kit 4.1.0 (#212, không đổi trang). Chủ dự án chốt deploy chung ngày 26/12/2026 | Xong | GIAO_DIEN.md § 2, § 21, § 22. Chưa thử: điện thoại thật, Windows thật, Safari, Firefox | #212, #213, #214 |
| R7l | Deploy `v2.5.0` (commit `f7dbc6c4c9d3`) lên LXC `web`, nâng từ `v2.4.0` (cũng là bản quay lại) | Xong | Cài xong 10:57 ngày 26/12/2026, theo báo cáo của phiên cài: SHA-256 và chữ ký đạt, các mục kiểm sau cài (K1 đến K11) đạt, không phải quay lại bản cũ. Báo cáo chuyển tới không kèm số liệu RAM. Chưa thử: điện thoại thật, Windows thật, Safari, Firefox | |
| R7m | `v2.6.0`: `v2.5.0` cộng thanh trên còn sáu mục chính, bảng Thêm chia bốn nhóm (#217), logo và icon trang theo màu chàm, có `favicon.ico` và icon cho iPhone (#219), tài liệu và test theo tên miền `mystic.qhome.cloud`. Chủ dự án chốt đưa vào hàng chờ deploy ngày 29/12/2026 | Xong | GIAO_DIEN.md § 2, § 3.2. Chưa thử: điện thoại thật, Safari, Firefox | #217, #219 |
| R7n | Deploy `v2.6.0` (commit `5c3eba59ceb9`) lên LXC `web`, nâng từ `v2.5.0` | Xong | Chủ dự án báo ngày 29/12/2026: đã gắn tag và cài trong lượt chiều cùng ngày. GitHub release đủ sáu tệp. Số liệu kiểm sau cài nằm ở báo cáo của lượt đó, chưa chuyển tới đây. Chưa thử: điện thoại thật, Safari, Firefox | |
| R7o | `v2.7.0`: `v2.6.0` cộng sửa giao diện, chuyển động và KB theo audit (#226), đăng nhập QHome và Sổ của tôi (#223, #224, #225; tắt sẵn, chưa có `QID_CLIENT_ID` thì trang như chưa có đăng nhập), nâng Q Kit 4.2.0 (#222, không đổi trang). Chủ dự án cho vào hàng chờ deploy ngày 30/12/2026, cùng ngày đồng ý giữ lại đến sáng 31/12 để gộp thêm: lịch sử xem tắt sẵn (#228), soát lời Việt với câu Hán (#229), soát lịch và lá số (#230, dòng R7p), sửa lỗi trên Safari (#231), nâng `qid-client` lên 0.2.2 (#232, đăng nhập vẫn tắt) | Xong | GIAO_DIEN.md § 23, § 24, § 25. Safari (WebKitGTK) và Firefox đã thử trên máy ảo. Chưa thử: điện thoại thật; đăng nhập với `id.qhome.cloud` thật |
| R7p | Soát lịch và lá số với nguồn độc lập: ba tháng âm lịch 1914, 1916, 1920 theo lịch in; người quá 12 đại hạn vẫn lập được lá Tử Vi; đại vận Bát Tự của người trên khoảng 80 tuổi; lưu ý lịch miền Nam 1968–1975 | Xong, nằm trong `v2.7.0` | KIEM_CHUNG.md, mục Âm lịch, Bát Tự, Tử Vi; KHAC_BIET.md mục 38 đến 41 | #230 |
| R7q | `v2.8.0`: `v2.7.0` cộng đọc trọn bảy bộ sách ảnh còn lại và phiếu đối chiếu (#234), trang Hôm nay của tôi (tắt sẵn cùng đăng nhập). Chủ dự án duyệt mẫu và cho vào hàng chờ deploy ngày 31/12/2026 | Xong | GIAO_DIEN.md § 26. Sổ 30 người: 0,11 giây ở bản debug. Trang mới đã thử với đăng nhập giả trên WebKitGTK và Firefox (R7s). Chưa thử điện thoại thật |
| R7r | Deploy `v2.7.0` rồi `v2.8.0` (commit `29e6e433e701`) lên LXC `web`, nâng từ `v2.6.0` | Xong | Theo báo cáo của phiên cài ngày 31/12/2026: `v2.8.0` cài lúc 15:12, chữ ký khớp, K1 đến K13 đạt, đỉnh RAM 56 MB trên giới hạn 128 MB. Đăng nhập tắt. Còn giữ `v2.7.0`, `v2.6.0` trên máy. Chưa thử: điện thoại thật | |
| R7s | Bật đăng nhập trên `v2.8.0`, chỉ đổi cấu hình. Chủ dự án viết ngày 31/12/2026: "muốn bật luôn login toàn bộ" | Xong | Theo báo cáo của phiên cài: bật từ 00:02 đến 00:13 ngày 01/01/2027, nút Đăng nhập hiện ở đầu trang (`KHK_LOGIN_BUTTON=1`), K1 đến K8 đạt, chủ dự án đăng nhập được. Hồ sơ `khk-dang-nhap-20261231.md` ở `qhome-network`. Trọn vòng với nơi đăng nhập giả đạt trên Firefox 162 và WebKitGTK 2.52; đỉnh RAM 82 MB khi mở 32 năm lịch. Với `id.qhome.cloud` thật: chuyển sang đăng nhập và quay về khi hết phiên đạt. Chưa thử: lưu lá số bằng tài khoản thật, điện thoại thật | |
| R7t | `v2.8.1`: `v2.8.0` cộng icon chữ Q có cán kính lúp, giữ âm dương và tám quẻ, thay huy hiệu bát giác ở tab trình duyệt, đầu trang, Trang chủ, icon iPhone và ảnh chia sẻ. Phép tính không đổi. Chủ dự án viết ngày 01/01/2027: "cho các phiên sửa xong deploy luôn" | Xong | GIAO_DIEN.md § 3.2. Theo báo cáo của phiên cài: cài lúc 10:34 ngày 01/01/2027, K1 đến K8 đạt, cấu hình đăng nhập giữ nguyên; còn giữ `v2.8.0`, `v2.7.0` trên máy. Lượt phát hành đầu hỏng vì một test chập chờn (`hom_nay_cua_toi_trang_chung_va_phan_rieng`), chạy lại thì đạt. Chưa thử: iPhone thật | #237 |
| R7u | `v2.9.0`: `v2.8.1` cộng header theo chuẩn chung của các trang QHome và tự vào không nháy trang (`qid-client` 0.3.0); sửa lỗi phần giữa trang Phong thủy có khi trống lúc máy bận. Phép tính không đổi. Chủ dự án chốt header ngày 01/01/2027 | Chờ lượt cài | GIAO_DIEN.md § 2, § 23. Chưa thử: Safari, Firefox, điện thoại thật, đăng nhập thật | #238 |

## Số đo

Trong container, 19/12/2026, bản build release:

| Phép đo | Python | Rust |
|---|---|---|
| Một lệnh `lich pillars` (chạy tiến trình mới, trung bình 20 lần) | 81 ms | 1,7 ms |
| 4.187 ca `lich` trong một tiến trình |  | 0,10 s (khoảng 24 µs mỗi ca) |
| Một lệnh `luc-hao` (tiến trình mới, trung bình 10 lần) | 111 ms | 2,4 ms |
| Một lệnh `mai-hoa` (tiến trình mới, trung bình 10 lần) | 113 ms | 2,7 ms |
| Một lệnh `bat-tu` (tiến trình mới, trung bình 10 lần) | 96,2 ms | 2,1 ms |
| Một lệnh `tu-vi` (tiến trình mới, trung bình 10 lần) | 92,3 ms | 3,1 ms |
| Một lệnh `tam-thuc` Kỳ Môn / Thái Ất / Thất Chính (tiến trình mới, trung bình 10 lần) | 124,8 / 71,1 / 326,8 ms | 1,9 / 1,4 / 25,4 ms |
| Một lệnh `trach-nhat` (tháng 12/2026, việc cưới, 400 dòng) | 279,5 ms | 2,7 ms |
| Một lệnh `van-menh` JSON / Markdown | 235,6 / 241,5 ms | 6,3 / 4,8 ms |
| Một lệnh `phong-thuy` (phi tinh có năm, tháng) / `van-khan` / `the-co-thu` | 301 / 124 / 123 ms | 2,7 / 1,7 / 1,6 ms |

## Cách chạy

```bash
cd rust
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p khk-cli
cd ..
node web/tests/tu_dien_tim.cjs
```

## Bộ mẫu đóng băng

Test Rust đối chiếu với kết quả của bản Python mà không cần Python. Trước khi gỡ, `golden.py <môn> --chup` và `golden_web.py --chup` đã ghi kết quả của bản Rust thành tệp mẫu, chỉ khi mọi ca vừa khớp bản Python (trừ khác biệt đã biết trong `KHAC_BIET.md`):

| Tệp mẫu | Test đọc | Nội dung mỗi dòng |
|---|---|---|
| `rust/crates/khk-cli/tests/mau/<môn>.jsonl.gz` | `cargo test -p khk-cli --test doi_chieu_mau` | Đầu vào, mã băm kết quả; 10 dòng mỗi môn giữ kết quả đầy đủ |
| `rust/crates/khk-web/tests/mau/<hồ sơ>.jsonl.gz` | `cargo test -p khk-web --features test-hooks --test doi_chieu_mau` | Yêu cầu API, mã trạng thái, các header được so, mã băm thân |

- Hai test nằm trong bước `cargo test` của `rust.yml`. Kết quả được so theo từng byte.
- Số phiên bản trong thân API được thay bằng chữ cố định trước khi băm, nên tăng `VERSION` không làm lệch mẫu.
- Trang HTML và tệp tĩnh không nằm trong mẫu; các test `giao_dien*.rs` kiểm phần đó.
- Hồ sơ `ket-noi` (trần kết nối, thời gian chờ) là test `ket_noi` trong `khk-web`, không có tệp mẫu.
- Khi cố ý đổi kết quả: còn bản Python thì sửa cả hai bên rồi chạy `--chup`; đã gỡ Python thì chạy test với `KHK_GHI_MAU=1`. PR phải nêu lý do đổi mẫu.

## Số đo máy chủ web

Trong container, 19/12/2026, 100 đến 200 yêu cầu nối tiếp, `KHK_RESULT_CACHE=0`, p50 / p95:

| Yêu cầu | `web/server.py` | `khk-web` |
|---|---|---|
| GET /api/health (kết nối mới) | 0,57 / 0,78 ms | 0,16 / 0,20 ms |
| POST /api/bat-tu | 136 / 160 ms | 0,94 / 1,11 ms |
| POST /api/xem-ngay (2 người, 46 ngày) | 481,3 / 575,6 ms | 3,89 / 5,05 ms |
| POST /api/lich-thang (mỗi lần một tháng khác) | 340,1 / 375,9 ms | 6,21 / 8,15 ms |

Tệp chạy `khk-web` bản release: 4.651.712 byte.

