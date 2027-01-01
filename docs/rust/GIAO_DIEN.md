# QMystic: giao diện mới trên máy chủ Rust (chặng R4)

Tài liệu này là đặc tả chặng R4 của `docs/rust/KE_HOACH.md`. Ngày 20/12/2026 anh Quân chọn hướng giao diện: "C đẹp / Nhưng cho thêm thiên văn, chòm sao như A" (bản D: kính lỏng của bản C dưới trời sao của bản A). Cùng ngày anh góp ý thêm: bố cục gần cấu trúc cũ của KHK, tối ưu cho điện thoại, tablet, 1080 và 1440, chế độ sáng không quá sáng, không dùng icon là chữ Hán, vùng sáng theo chuột dịu lại, giữ hiệu ứng trang chủ cũ, chuyển cảnh theo một hướng thống nhất. Anh duyệt bản mẫu D2 theo các góp ý đó.

Bản mẫu chốt là D2 trong `/mnt/project-files/khk-rust/mockup/d2/` (ảnh ở `mockup/anh/d2-*.png`). Mọi màn của giao diện mới bám theo D2 về bố cục, màu, chữ, khoảng cách, kính và hiệu ứng.

## 1. Mục tiêu và phạm vi

- Thay toàn bộ giao diện `web/static` (khoảng 8.700 dòng JavaScript và CSS dựng trang ở trình duyệt) bằng trang dựng sẵn ở `khk-web`. JavaScript chỉ lo phần tương tác.
- Giữ đủ chức năng của bản hiện tại. Không bỏ môn nào, không đổi kết quả tính. Lời giải, chú giải ⓘ, giải nghĩa chữ Hán, hướng dẫn đọc giữ nguyên nội dung, chỉ đổi cách trình bày.
- Giữ nguyên mọi đường dẫn `/api/*` (qdash và dashboard qhome đang gọi `/api/lich-ngay`, `/api/hom-nay`).
- Ngoài phạm vi: đổi kết quả các môn, thêm môn mới, deploy.

## 2. Bố cục (theo D2, gần cấu trúc cũ)

| Trang | Đường dẫn | Nội dung |
|---|---|---|
| Trang chủ | `/` | Huy hiệu âm dương (hiệu ứng mở, quầng sáng, lấp lánh như bản cũ), tên 考玄經 chạm để xem nghĩa; thẻ Hôm nay (ngày dương, âm lịch, can chi, vòng 12 giờ); sáu ô Xem lá số, Chọn ngày, Lịch, Hỏi một việc, Văn khấn, Phong thủy có hình động như bản cũ; mục "Trong ngày": tứ trụ, tiết khí, quẻ giờ, Kỳ Môn giờ, sắp tới |
| Lá số | `/la-so` | Tử Vi, Bát Tự, Sổ vận mệnh, hướng dẫn đọc theo thứ tự, xuất Markdown |
| Lịch | `/lich` | Lịch tháng và lịch năm: âm lịch, can chi, giờ hoàng đạo, nhị thập bát tú |
| Chọn ngày | `/chon-ngay` | Chọn ngày theo việc và vai người, điểm, chú giải, tuổi xung |
| Phong thủy | `/phong-thuy` | Toàn bộ phong thủy hiện có: tọa hướng, Bát Trạch, cửa phòng bếp, Huyền Không, vận, thủy pháp, Thước Lỗ Ban, trấn mạch, cải tạo, chung cư |
| Hỏi một việc | `/hoi` | Gieo quẻ Mai Hoa, Lục Hào, lập bàn Đại Lục Nhâm hoặc bấm nhanh Tiểu Lục Nhâm cho một câu hỏi |
| Văn khấn | `/van-khan` | 20 lễ, sắm lễ |
| Hợp tuổi | `/hop-tuoi` | So tuổi hai người khi cưới hỏi hoặc làm ăn, mỗi cách xem kèm câu sách |
| Khoa học | `/khoa-hoc` | Nắng gió đo được theo hướng nhà, phiếu xem nhà, nghiên cứu, bài thử mù lá số |
| Từ điển | `/tu-dien` | Từ điển thuật ngữ, chữ Hán |
| Khuôn mặt | `/khuon-mat` | Năm nay sách tướng xem vùng nào trên mặt, tra theo năm sinh, tuổi hoặc mười hai cung |
| Mộng và điềm | `/mong-diem` | Tra điềm mộng theo từ hoặc theo mục sách; điềm lạ theo giờ (máy mắt, ù tai, hắt hơi...) |
| Nhắc ngày | `/nhac-ngay` | Rằm, mùng một, lễ, giỗ, ngày tốt đã chọn; tải tệp lịch `.ics` kèm văn khấn |
| Công cụ khác | `/cong-cu` | Lục Hào, Mai Hoa, Tam Thức, thẻ cổ thư và các môn trong `/api/mon` |
| Về QMystic | `/ve` | Giới thiệu, nguồn sách, cách dùng |

Thứ tự trong bảng là thứ tự mục từ trái sang phải; hướng chuyển cảnh theo thứ tự này.

Điều hướng:

- Dưới 1024 px (điện thoại, tablet dọc): thanh dưới kính lỏng 5 mục Trang chủ, Lá số, Lịch, Chọn ngày, Thêm. "Thêm" mở bảng mười một trang còn lại (lưới 3 cột, icon và tên).
- Từ 1024 px: thanh trên giống nhau ở mọi bề rộng: Trang chủ, Lá số, Lịch, Chọn ngày, Phong thủy, Văn khấn, "Thêm". "Thêm" mở bảng chín trang còn lại chia bốn nhóm: Xem cho người (Hợp tuổi, Khuôn mặt), Hỏi và điềm (Hỏi một việc, Mộng và điềm), Tiện ích (Nhắc ngày, Công cụ khác), Tìm hiểu (Từ điển, Khoa học, Về QMystic). Anh Quân chọn ngày 27/12/2026, thay bản hiện đủ 15 mục từ 1440 px (25/12/2026) vì quá nhiều. Không có thanh dưới.
- Thanh trên và thanh dưới có nền đục 90% và viền, chữ màu chính, mục đang mở tô tím đặc (anh Quân yêu cầu tăng tương phản, 23/12/2026).
- Cụm nút bên phải theo chuẩn chung của các trang QHome (`contracts/header.md` của `qhome-network`, anh Quân chốt ngày 01/01/2027), thứ tự: Chữ to (`A+`, bật tắt), công tắc Tự động / Sáng / Tối, Ngôn ngữ, Tài khoản. Từ 1280 px bày sẵn cả bốn; hẹp hơn thì ba nút đầu nằm trong bánh răng, nút tài khoản luôn thấy. Giờ mặt trời mọc và lặn hôm nay ở TP.HCM ghi trong bảng cài đặt; trên thanh trên thì là chú thích của nút Tự động.
- Mốc 1280 px đo bằng tiếng Việt (dài nhất) lúc bật Chữ to, chưa đăng nhập: còn thừa 21 px, đủ cho thanh cuộn 17 px của Windows. Đổi chữ trên thanh hay thêm nút thì đo lại ở 1024, 1280 và 1440 px.
- "Thêm", ngôn ngữ, bánh răng, tài khoản đều do `menu.js` mở: rê chuột, chạm hoặc bàn phím. Nút và bảng nằm chung một khối `.qh-m`, nên mỗi thanh có bảng "Thêm" riêng. `menu.js` và `qhome-ui.js` chép nguyên từ `qhome-network`, `contracts/header/`; không sửa ở đây.
- Lựa chọn sáng tối và chữ to dùng chung cho các trang `*.qhome.cloud` qua cookie `qhome_ui`. Có cookie thì theo cookie; chưa có thì theo lựa chọn cũ của trang (`qm-theme`, `qm-fs`). Chỉ ghi cookie khi người xem bấm đổi. Mức Nhỏ của bản trước thành mức thường.
- Kinh luân ở Trang chủ: mỗi cột khuất một phần ba ngoài mép màn, độ mờ `--kl-mo` .2 (điện thoại .14, chỉ một cột).
- Chuyển trang: mục mới nằm bên phải mục đang mở thì giọt kính và nội dung cùng trượt sang phải; bên trái thì ngược lại. Một thời lượng, một đường cong cho cả thanh và nội dung (View Transitions; giảm chuyển động thì đổi ngay). Đổi giao diện sáng tối giữ hiệu ứng vòng tròn loang.

Khung màn hình phải kiểm: 390 (điện thoại), 768 (tablet dọc), 1080, 1440, 1920 (1080p) và 2560 (2K), sáng và tối.

Bề rộng nội dung theo biến `--le` (lề hai bên, `css/nen.css`): màn 1280 px là 1168, 1440 là 1278, 1920 là 1608, 2560 là 2168 px (rộng nhất). Từ 1600 và 2200 px các lưới thêm cột; từ 2200 px cỡ chữ gốc tăng từ 17 lên 18,5 px (cỡ Vừa).

Từ 1600 px, thẻ "Hướng dẫn và giải nghĩa" mở sẵn thành cột riêng bên phải (rộng 360 đến 500 px, biến `--gn-w`), nên biểu mẫu và thẻ không bị giãn hết bề ngang. Người xem gập lại thì trang về như cũ và nhớ cho lần sau (`qm-gn` trong `localStorage`). Lịch chỉ có cột này từ 2200 px; Trang chủ, Từ điển và Về QMystic không dùng. Ở Hỏi một việc, Mộng và điềm, Công cụ khác, khi đã có kết quả thì màn dưới 2200 px chuyển thẻ hướng dẫn xuống dưới biểu mẫu để nhường chỗ.

Lề trên điện thoại là 12 px. Giãn dòng: đoạn văn dài theo biến `--lh` (tiếng Việt 1.7, Anh và Nhật 1.65); bảng, nút, nhãn giữ 1.5.

## 3. Kiến trúc

### 3.1. Dựng trang ở máy chủ

- Trang không chứa dữ liệu cá nhân dựng bằng GET: Trang chủ (gồm Hôm nay), lịch, từ điển, nguồn sách, Về QMystic, các biểu mẫu nhập.
- Kết quả có dữ liệu cá nhân (ngày giờ sinh, tuổi, hướng nhà) đi bằng POST tới `/phan/<ten>` và trả về một đoạn HTML. JavaScript gửi biểu mẫu bằng `fetch` rồi chèn đoạn đó vào trang. Không có JavaScript thì biểu mẫu POST thẳng và máy chủ trả cả trang. Ngày sinh không nằm trong URL, không vào lịch sử trình duyệt, không vào log.
- `/phan/*` đi qua cùng các lớp phòng vệ với `/api/*`: mã 6 số khi bật, giới hạn theo IP và trần chung, giới hạn thân yêu cầu, thời gian chờ, bộ đệm kết quả. Phép tính gọi thẳng hàm Rust của các crate môn (như `khk-web` đang làm cho `/api/*`), không gọi tiến trình con.
- Mã dựng HTML nằm trong crate mới `rust/crates/khk-giao-dien` (thư viện thuần, không phụ thuộc axum): nhận dữ liệu đã tính (`serde_json::Value` hoặc kiểu của các crate môn), trả `String`. `khk-web` chỉ định tuyến và gọi crate này.
- Viết HTML bằng một bộ dựng nhỏ tự viết trong `khk-giao-dien` (thoát `& < > " '` mặc định, chèn HTML thô phải gọi tên riêng). Không thêm thư viện mẫu trang.

### 3.2. Tài sản (CSS, JS, dữ liệu tra cứu)

- Nguồn ở thư mục mới `web/giao-dien/`. Không sửa `web/static` trong chặng R4; thư mục đó bị gỡ ở R5.
- `build.rs` của `khk-web` nhúng `web/giao-dien`, đặt tên kèm 10 ký tự hex đầu của SHA-256 (`/a/qm.3f9c0a1b2d.css`), nén sẵn gzip (flate2) và brotli (crate `brotli` 9.1.6, đã có trong danh sách thư viện của qdash). Trả theo `Accept-Encoding`, `Cache-Control: public, max-age=31536000, immutable`, `Vary: Accept-Encoding`.
- Dữ liệu từ điển (`web/static/glossary-data.js`) và chữ Hán (`web/static/han.js`) chuyển thành JSON trong `web/giao-dien/du-lieu/` bằng một script sinh có `--check` (đặt ở `rust/tools/`, chạy trong CI). Trang tải JSON này khi người dùng chạm thuật ngữ đầu tiên, không tải lúc mở trang.
- Logo (chữ Q có cán kính lúp, nền chàm, chốt ngày 01/01/2027; bản gốc ở `qhome-network`, `logo/khk/`): dưới 64 px (tab trình duyệt, đầu trang) dùng `anh/favicon.svg`, âm dương không có tám quẻ; từ 64 px (huy hiệu Trang chủ) dùng `anh/yinyang.svg` và `anh/am-duong.svg`, là `icon.svg` của bản gốc tách hai lớp vì lõi xoay, nét vẽ giữ nguyên. Đổi logo thì sửa ở bản gốc rồi chép và tách lại. `web/static` giữ `favicon.ico`, `favicon-16/32/48.png`, `apple-touch-icon.png` ở đường dẫn cố định, trả `no-cache` kèm `ETag` nên đổi tệp là trình duyệt lấy bản mới; thẻ `apple-touch-icon` còn kèm `?v=` là 10 ký tự đầu của SHA-256 (hằng `ICON_IOS` trong `khung.rs`, có test so với tệp).
- Không phông web: dùng phông hệ thống như bản D (chữ Hán dùng phông Serif CJK của máy).

### 3.3. Bật giao diện mới

Từ 22/12/2026 (chặng R6) giao diện cũ và biến `KHK_GIAO_DIEN` đã bị gỡ: biến này đặt giá trị gì cũng bị bỏ qua, `/index.html` và `/hom-nay.html` chuyển 308 về Trang chủ, `web/static` chỉ còn icon trang và `/assets/*` cho dashboard. Dữ liệu trong `web/giao-dien/du-lieu/` do `khk-cong-cu -- sinh` ghi từ `du-lieu/`.

`/assets/*` giữ cho dashboard qhome.cloud (phông, logo, có CORS). `KHK_BASE_PATH` (ví dụ `/khk/`) áp dụng cho mọi liên kết trong trang: liên kết trong HTML viết tương đối với tiền tố, không viết cứng `/`.

### 3.4. Công cụ tìm kiếm

Chủ dự án mở trang cho Google ngày 23/12/2026. Mã ở `khk-web/src/xu_ly/tim_kiem.rs` (trang nào được tìm thấy, `robots.txt`, `sitemap.xml`, địa chỉ chuẩn) và `khk-giao-dien/src/tim_kiem.rs` (tiêu đề, lời mô tả, Open Graph, JSON-LD).

- Địa chỉ công khai từ 27/12/2026 là `https://mystic.qhome.cloud/`. Mã không ghi cứng tên miền: canonical, `sitemap.xml`, dòng `Sitemap:`, Open Graph và JSON-LD đều dựng từ `QHOME_URL_KHK`, nên đổi tên miền chỉ cần đổi biến này rồi khởi động lại.
- Chỉ mở khi máy chủ biết địa chỉ công khai (`QHOME_URL_KHK` hoặc `KHK_SITE_URL`) và không đặt `KHK_TOKEN`. Bản chạy thử, bản có mã vẫn gửi `X-Robots-Tag: noindex, nofollow`.
- Được tìm thấy: mọi trang trong `Man::TAT_CA`, từng bài văn khấn (`/van-khan?bai=…`), lịch cả năm của năm nay và năm sau. Lịch từng tháng, các năm khác, API, đoạn kết quả và trang lỗi vẫn `noindex`.
- Mỗi trang một tiêu đề tối đa 60 chữ và một lời mô tả 60 đến 160 chữ; thêm màn mới thì thêm lời ở hàm `loi`, tiêu đề thêm bản dịch ở `du-lieu/ngon-ngu/giao-dien.tsv`.
- Ảnh khi chia sẻ liên kết: `web/giao-dien/anh/chia-se.jpg`, 1200 × 630 px.
- JSON-LD là khối dữ liệu `application/ld+json`, trình duyệt không chạy nên CSP giữ nguyên.
- Tiếng Anh, tiếng Nhật chọn bằng cookie, không có địa chỉ riêng, nên công cụ tìm kiếm chỉ thấy bản tiếng Việt.

### 3.5. Khi trình duyệt hoặc tiện ích ép tối

Chủ dự án chốt ngày 25/12/2026: Tự động chỉ theo giờ mặt trời của trang, chọn Sáng hoặc Tối thì giữ đúng lựa chọn; trình duyệt hay tiện ích ép tối không đổi được theme. Quyết định này thay cách làm ngày 23/12/2026 (bị ép tối thì trang chuyển sang màu tối của mình). Trang không dò ép tối và không đọc dấu của tiện ích nào. Mã ở `boot.js` (`qmMau`, `qmDatMau`), thẻ meta ở `khung.rs`, `color-scheme: only …` ở `css/nen.css`.

- Dark Reader: thẻ `<meta name="darkreader-lock">` làm tiện ích tự tắt trên trang.
- Chế độ ép tối của Chrome, Edge: `color-scheme` là `only light` hoặc `only dark` theo theme đang dùng, nên trình duyệt không tô lại màu của trang.
- Night Eye, Midnight Lizard, Dark Mode không có khóa cho trang web. Trang vẫn giữ theme của mình, nhưng tiện ích có thể tô màu tối đè lên; muốn hết thì tắt tiện ích cho trang này.

Kiểm bằng `node rust/tools/kiem_theme.js --khk-web rust/target/debug/khk-web` (cần Playwright, CI không chạy).

| Đã thử, Chromium trên Linux | Kết quả |
|---|---|
| Dark Reader 4.9.135 (23/12/2026) | Giữ đúng màu của trang ở Sáng, Tối, Tự động |
| Nền tạm và dấu trong `sessionStorage` của Dark Reader (25/12/2026) | Giữ đúng Sáng, Tối, Tự động |
| Chế độ ép tối của Chromium, `forceDarkModeEnabled` (25/12/2026) | Giữ đúng Sáng, Tối, Tự động; ảnh chụp 5 trang giống trình duyệt thường |
| Dấu của Night Eye, Midnight Lizard, Dark Mode trên `<html>` (25/12/2026, chưa thử lại với tiện ích thật) | Giữ đúng Sáng, Tối, Tự động |
| Samsung Internet, Chrome trên Android, Firefox, Safari | Chưa thử |

### 3.6. Bảo mật

- CSP như hiện tại: `script-src 'self'`, `style-src 'self'`, không mã nội tuyến, không `style=""` trong HTML (đặt biến CSS qua JS hoặc lớp). `form-action 'self'`.
- Mọi chữ do người dùng nhập được thoát khi in ra. Có test cho thoát HTML.
- Không lưu ngày sinh ở máy chủ, trừ lá số mà người đã đăng nhập tự bấm lưu vào sổ (mục 23); trình duyệt nhớ ở `localStorage` như bản hiện tại (người dùng xóa được).

## 4. Hệ thiết kế (theo D2)

- Biến màu, bo góc, bóng, khoảng cách lấy từ `mockup/d2/d2.css` (phần D cộng phần "D2" ở cuối tệp). Chế độ sáng dùng nền xám tím `#e7e5ef`, kính đục vừa, cực quang nhạt; không dùng nền gần trắng. Khoảng cách 8 đến 12 / 18 / 24 / 40 px, giữ khoảng thở giữa các mục.
- Icon là icon nét dễ hiểu (sprite SVG như D2: lá số 12 ô, lịch có ngôi sao, tờ lịch, đồng xu, nén nhang, la bàn, sách, lưới, chữ i). Không dùng chữ Hán làm icon. Chữ Hán của mục (命, 擇, 曆, 卦, 祝, 羅) chỉ hiện ở góc ô khi rê chuột, đưa tiêu điểm hoặc giữ tay.
- Kính: tối đa 3 lớp kính trên một màn (thanh điều hướng và tấm chính của màn, như `lg.js`). Ô dữ liệu là lớp màu trong, không làm mờ nền. Khúc xạ ở mép chỉ bật trên Chromium; trình duyệt khác giữ kính mờ.
- Trời sao (`sky.js`): canvas cố định dưới cực quang, có Bắc Đẩu và Nam Đẩu, đứng yên. Bấm chuột hoặc chạm không sinh vòng sáng, không làm sao và chòm sao sáng lên (anh Quân bỏ hiệu ứng này ngày 22/12/2026).
- Kinh luân (`kinh-luan.js`, anh Quân chọn ngày 22/12/2026; ngày 23/12/2026 đổi thành chỉ ở Trang chủ, sát hai mép, mờ hơn): hai canvas cố định ở hai mép, sau nội dung, vẽ trống nét vàng mờ có câu oṃ ma ṇi pa dme hūṃ chữ Tất Đàn. Từ 1024 px có hai cột ở hai mép, mỗi cột khuất một phần ba, đậm 20%; dưới 1024 px chỉ ló một cột ở mép phải, đậm 14% (biến `--kl-mo`). Quay chậm 96 đến 124 giây một vòng, 20 hình mỗi giây, dừng khi trang ẩn, đứng yên khi giảm chuyển động, ẩn khi tương phản cao, `forced-colors` và khi in. Đây là ngoại lệ thứ hai của quy tắc không lặp vô hạn. Anh đã bỏ bản trống đồng tả thực vì trông ghê rợn: giữ nét mảnh, mờ.
- Thanh menu trên (từ 1024 px) dính ở đầu trang khi cuộn; nền che chỉ hiện dần khi bắt đầu cuộn. Phần nào dính theo trang (tấm kết quả, ô tìm Từ điển) đặt `top` theo biến `--neo` ở `nen.css` để không chui dưới thanh; đổi chiều cao thanh thì đổi `--neo`.
- Không có vùng sáng theo con trỏ (anh Quân bỏ ngày 22/12/2026).
- Mặt thẻ (`--the`, `--the2`) đục khoảng 90% để đọc rõ trên nền sao: tối là xanh đen, sáng là xám tím sẫm hơn bản D2 đầu. Thẻ dữ liệu, ô trang chủ, ô lá số, mục Từ điển, tấm kính trong `<main>` và bảng nổi dùng chung độ đục này; thanh điều hướng có nền đục 90% (mục 2). `--tint`, `--tint2` chỉ dùng cho nút và ô nhỏ nằm trên thẻ.
- Hiệu ứng trang chủ giữ từ bản cũ (`web/static/home-fx.css`, `home-fx.js`, phần huy hiệu trong `fx.css`): huy hiệu mở 1,6 giây rồi quay chậm, quầng sáng thở, sao lấp lánh, dừng khi cuộn khỏi màn; mỗi ô diễn hình động một lượt khi hiện ra, khi rê chuột hoặc chạm. Đây là ngoại lệ có chủ ý của quy tắc không lặp vô hạn (anh muốn giữ); vẫn dừng khi khuất và khi giảm chuyển động.
- Lá số Tử Vi: chạm cung thì tam phương tứ chính nối như chòm sao (`.ls-lines`).
- Giao diện Tự động, Sáng, Tối là ba nút riêng (gu anh ngày 27/11/2026); cỡ chữ còn một nút bật tắt Chữ to (chuẩn chung, 01/01/2027). `boot.js` đặt giao diện trước khi vẽ để không nháy màu. Tự động theo giờ mặt trời mọc và lặn ở TP.HCM như bản cũ và qhome.cloud, không theo cài đặt của máy; trang đang mở tự đổi đúng lúc.
- Chữ có gạch chấm mở giải nghĩa khi chạm (popover). Chữ Hán chạm để xem âm Hán Việt và nghĩa.
- Giảm chuyển động, giảm trong suốt, tương phản cao, `forced-colors` đều có nhánh riêng.
- Chữ trên giao diện ngắn, không lời thừa; theo `writing-style-check` và `references/style-guide-vi.md`.

## 5. Ngân sách và cách đo

| Hạng mục | Ngưỡng |
|---|---|
| JavaScript tải lúc mở một trang (gzip) | ≤ 60 KB |
| CSS tải lúc mở một trang (gzip) | ≤ 40 KB |
| HTML một trang (gzip) | ≤ 60 KB |
| Lớp kính trên một màn | ≤ 3 |
| Hiệu ứng lặp vô hạn khi không chạm | 0, trừ huy hiệu trang chủ và kinh luân (mục 4) |
| LCP, 4G mô phỏng, 390 px | < 1 giây |
| Tương phản chữ (WCAG 2.2 AA) | ≥ 4,5:1 chữ thường, ≥ 3:1 chữ lớn |

- `rust/crates/khk-web/tests/ngan_sach.rs`: đo kích thước gzip theo từng trang, đếm lớp kính, vượt ngưỡng thì test đỏ.
- `rust/tools/chup_giao_dien.js` (Playwright có sẵn trong container): chụp mọi trang ở 390, 768, 1080 và 1440 px, sáng và tối, ghi lỗi console. Ảnh không commit; ảnh đưa vào báo cáo PR.

## 6. Kiểm

- `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (test dựng HTML: thoát chữ, đủ các mục, liên kết theo `KHK_BASE_PATH`, CSP không có nội tuyến).
- `cargo test --workspace --locked` và `cargo test -p khk-web --locked --features test-hooks`: gồm bộ mẫu đóng băng của các môn (`khk-cli/tests/doi_chieu_mau.rs`), của API (`khk-web/tests/doi_chieu_mau.rs`) và ngân sách từng trang (`ngan_sach.rs`). Cố ý đổi câu trả lời thì ghi mẫu mới bằng `KHK_GHI_MAU=1` và nêu lý do trong PR.
- Kiểm nội dung: với cùng đầu vào, các trường chính trên trang mới (sao từng cung, tứ trụ, điểm ngày, sơn hướng, phi tinh...) khớp JSON của `/api/<mon>`. Mỗi màn có test so vài ca.
- `node rust/tools/chup_giao_dien.js`: ảnh 390, 768, 1080 và 1440 px, sáng và tối, không lỗi console; đổi bố cục màn rộng thì xem thêm 1920 và 2560 px.
- Bốn bước kiểm của README.

## 7. Chia việc

| PR | Nội dung |
|---|---|
| R4a | Nền: crate `khk-giao-dien` (bộ dựng HTML, khung trang, thanh dưới, thanh trên, bảng Thêm, trời sao), tài sản băm tên và nén sẵn, `KHK_GIAO_DIEN`, `/phan/*`, công cụ đo và chụp; Trang chủ đầy đủ (gồm thẻ Hôm nay và Trong ngày); các trang còn lại để khung |
| R4b | Lá số: Tử Vi, Bát Tự, Sổ vận mệnh, hướng dẫn đọc, xuất Markdown |
| R4c | Chọn ngày, Lịch (tháng, năm), Văn khấn |
| R4d | Phong thủy |
| R4e | Từ điển, Hỏi một việc, Công cụ khác, Về QMystic |
| R4f | Rà soát độc lập (ngữ cảnh mới), sửa, đổi mặc định sang `moi` |

R4b đến R4e chạy song song sau khi R4a merge. Mỗi PR tự merge khi kiểm đạt (anh chọn ngày 19/12/2026). Deploy một lượt sau R5.

## 8. Ghi chú khi làm R4a

Các điểm R4a làm khác hoặc chi tiết hơn đặc tả, kèm lý do:

- Mục "Trong ngày" có thêm ô Ngày (hoàng đạo hay hắc đạo, trực, nên làm, kiêng, hướng xuất hành, nạp âm) lấy từ `/api/lich-ngay`; thẻ Hôm nay có thêm dòng hoàng đạo và trực. Lý do: dữ liệu đã có sẵn ở máy chủ, ô này lấp hàng thứ hai của lưới 4 cột thay cho khoảng trống bên phải mục Sắp tới.
- Giọt kính nằm sẵn trong mục đang mở (máy chủ dựng), không đo bằng JavaScript. Khi chuyển trang, View Transitions trượt giọt từ mục cũ sang mục mới. Hướng trượt do `boot.js` đặt: lúc rời trang (`pageswap`) ghi thứ tự mục vào `sessionStorage`, lúc mở trang (`pagereveal`) so với `data-tt` của trang mới.
- Liên kết "Văn khấn" ở mục Sắp tới có dạng `/van-khan?bai=<mã lễ>&ngay=<yyyy-mm-dd>`; R4c đọc hai tham số này.
- `/phan/*` mới có phần nền và một đoạn thử trong test; chưa có đoạn thật vì Trang chủ không có biểu mẫu. Khi bật mã truy cập và trình duyệt không chạy JavaScript, mã gửi trong ô `ma` của biểu mẫu nhập mã trên trang báo 401 (cách làm ở mục 13).
- `ngan_sach.rs` đếm lớp kính hiện cùng lúc: thanh điều hướng tính 1 (thanh dưới và thanh trên không cùng hiện), các tấm `lg` trong `<main>`, cộng 1 nếu có bảng nổi bằng kính. Đếm `infinite` bỏ qua luật của huy hiệu (ngoại lệ ở mục 4).

## 9. Ghi chú khi làm R4c (Chọn ngày, Lịch, Văn khấn)

- Chọn ngày: kết quả trả cả 365 bảng chi tiết ngày (ẩn) trong một mảnh HTML (khoảng 960 KB, 33 KB gzip). Bấm ngày thì JavaScript mở bảng; không có JavaScript thì liên kết `#n-<ngày>` mở bảng bằng `:target`.
- Khoảng xem là năm kèm "từ tháng, đến tháng", thay ô chọn một năm của bản cũ. Biểu mẫu không JavaScript hiện sẵn vai cưới (cô dâu, chú rể).
- Danh sách "Việc khác" là ô chọn có nhóm, kèm nhóm "Đủ N việc theo sách"; bản cũ nạp lười.
- Chọn ngày và Lịch dùng chung `css/lich.css`. Biểu tượng việc là bộ ký hiệu nằm riêng trong trang Chọn ngày (`SPRITE_VIEC`), không sửa `sprite.svg` dùng chung.
- Lịch: chuyển tháng và năm bằng liên kết GET (`/lich?thang=YYYY-MM`, `/lich?nam=YYYY`, `&ngay=`); ô chọn tháng/năm là biểu mẫu GET `?m=&y=`. Dữ liệu cá nhân không nằm trong địa chỉ.
- Văn khấn: bản đọc, tải .md và in dựng từ DOM đang hiện, không dựng từ dữ liệu như bản cũ. Văn bản `/api/trach-nhat` dạng chữ chưa hiện riêng.
- `chup_giao_dien.js`: thử chạm giải nghĩa lấy phần tử đầu tiên đang hiện (trên Lịch, phần tử đầu theo DOM nằm trong bảng ẩn).

## 10. Ghi chú khi làm R4e (Từ điển, Hỏi một việc, Công cụ khác, Về QMystic)

- Hỏi một việc có hai bảng Mai Hoa và Lục Hào; Công cụ khác có Lục Hào, Mai Hoa, Tam Thức, Lịch tiết khí và Thẻ cổ thư. Biểu mẫu Lục Hào và Mai Hoa có ở cả hai trang, cùng gửi tới một mảnh `/phan`.
- Thêm so với bản cũ: công cụ Thẻ cổ thư và nút gieo ba đồng xu cho Lục Hào.
- Tử Vi, Bát Tự, Sổ vận mệnh và Trạch Nhật chỉ hiện ở Công cụ khác dưới dạng thẻ dẫn sang Lá số và Chọn ngày.
- Ô ngày giờ: mục 21 (trước 25/12/2026 dùng ô `date`, `time`, `datetime-local` của trình duyệt).
- Trên màn từ 1024 px, cột kết quả có ô chờ "Kết quả hiện ở đây sau khi bấm Tính" để cột phải không trống; dưới 1024 px ô chờ ẩn.
- Về QMystic có liên kết `https://` ra trang nguồn của sách, nên kiểm đường dẫn gốc chấp nhận liên kết ngoài.
- Chưa thử trên trình duyệt: luồng tìm kiếm của Từ điển, gửi biểu mẫu, chuyến xem Kỳ Môn, tải Markdown. Mảnh `/phan` đã có test so với `/api`.

## 11. Ghi chú khi làm R4b (Lá số)

- Hai đoạn: `/phan/la-so` (Tử Vi, Bát Tự, chỗ tải Sổ, thanh xuất Markdown) và `/phan/so` (Sổ vận mệnh). Sổ chỉ soạn khi mở thẻ Sổ lần đầu: `la-so.js` gửi biểu mẫu ẩn `.ls-so-form` (ngày giờ sinh nằm trong trường ẩn, gửi bằng POST). Không có JS thì ba phần xếp liền nhau và Sổ mở bằng nút.
- Nút "Tải file .md", "Chép nội dung" gọi `POST /api/xuat-md` như bản cũ (`xuat-md.js`); không có JS thì thanh này ẩn.
- Thẻ "Hướng nhà" của trang Lá số bản cũ (Bát Trạch) không nằm trong ba thẻ của D2; phần này thuộc màn Phong thủy (R4d).
- Ba chế độ Gọn, Đủ sao, Đọc từng ô đổi bằng CSS (`:has()` trên ô chọn); chế độ nhớ ở khóa `khk-laso-full` như bản cũ. Ô Mệnh được chọn sẵn ở máy chủ (`is-sel`, `data-doi`, `data-hop`) để `sky.js` vẽ tam phương tứ chính ngay khi mở.
- `xu_ly/giao_dien.rs` có thêm `trang_man()` chọn hàm dựng trang theo `Man` (Lá số dùng `la_so::trang`, các màn khác vẫn dùng `man_cho`); R4c, R4d thêm nhánh của mình vào đây.

## 12. Ghi chú khi làm R4d (Phong thủy)

- Trang giữ năm bước gập và thứ tự của bản cũ. Thẻ Kết luận là tấm kính duy nhất trong `<main>`, dính bên trái từ 1080 px; hiệu ứng sáng lặp vô hạn của thẻ cũ bị bỏ vì ngân sách ở mục 5 không cho phép.
- Biểu mẫu chính gửi `POST /phan/phong-thuy`; Thước Lỗ Ban có biểu mẫu riêng `#pt-thuoc` gửi `POST /phan/phong-thuy-thuoc`, các ô đo gắn vào nó bằng thuộc tính `form`. Đoạn trả về chia thành các phần `data-o`, `phong-thuy.js` chuyển từng phần vào chỗ của nó trong năm bước.
- Không có JavaScript thì biểu mẫu vẫn gửi được, nhưng trang trả về không điền lại các ô đã nhập, kết quả nằm dưới biểu mẫu và chỉ xét một căn; so nhiều căn cần JavaScript.
- Ô chọn tháng của sao tháng nằm trong biểu mẫu (bước 4, tấm Huyền Không), phía trên bàn phi tinh, vì tháng là một ô gửi lên máy chủ.
- Thuật ngữ nhiều chữ có trong từ điển (nhóm Phong thủy được ưu tiên) được gạch chấm ngay ở máy chủ, lần xuất hiện đầu trong mỗi đoạn. Bản cũ làm việc này ở trình duyệt.
- Dưới 560 px, cụm nút chọn tấm xuống dòng thay vì cuộn ngang để thấy đủ các tấm.

## 13. Ghi chú khi làm R4f

Các điểm sửa theo rà soát độc lập R4f, kèm test hoặc cách kiểm:

- Bát Tự trên Lá số: sinh 23:00–23:59 và chọn "tính sang ngày hôm sau" thì trụ ngày trước đây lệch một ngày, vì đoạn gửi cho Bát Tự ngày Tử Vi đã cộng (`solar_date_used`) kèm quy tắc giờ Tý muộn. Nay đoạn gửi ngày dương thật (trừ lại một ngày khi `late_zi_applied`), nên tứ trụ khớp `/api/bat-tu` với cùng ngày giờ sinh. Test so hai ca: 29/02/2000 23:59 dương lịch (ngày Mậu Ngọ, giờ Nhâm Tý) và 15/8/1995 23:15 âm lịch. `POST /api/xuat-md` (tải .md) có cùng lỗi ở cả `web/xuat_md.py` lẫn `ghep/xuat_md.rs`; đã sửa cả hai cùng lúc (Bát Tự, dòng Dương lịch và tên file dùng ngày sinh thật), thêm test `test_gio_ty_muon_sang_ngay_hom_sau_dung_ngay_sinh_that` và hai ca giờ Tý muộn vào `golden_web.py` (hồ sơ ghep 340/340 khớp). Bản đang chạy (Python) có lỗi này từ trước; bản sửa lên cùng lượt deploy cuối.
- Mã truy cập không có JavaScript: trang báo 401 có biểu mẫu nhập mã `POST` về đúng `/phan/<ten>`, mang lại các ô vừa gửi dưới dạng ô ẩn và ô `ma`. Gõ mã xong là có kết quả, mã không vào URL. Cách này thay cho việc thêm ô `ma` vào mọi biểu mẫu của các trang: ô chỉ hiện khi máy chủ cần mã, không phải sửa từng trang. Có JavaScript thì `core.js` giữ mã ở `qm-ma` rồi gửi lại biểu mẫu cũ; khóa cũ `khk.token` của `web/static` được chép sang một lần.
- Trang và đoạn `/phan/*` nén lúc gửi theo `Accept-Encoding`: brotli mức 5 hoặc gzip mức 6, thân từ 1 KB, kèm `Vary: Accept-Encoding`; `ETag` có hậu tố theo mã hóa như tài sản. Kết quả Chọn ngày một năm khoảng 920 KB còn khoảng 23 KB (brotli), thời gian trả khoảng 10 ms. `flate2` và `brotli` chuyển từ phụ thuộc lúc build sang phụ thuộc thường của `khk-web`, không thêm thư viện mới.
- Lỗi của phép tính trả 422 như `/api/*` và không vào bộ đệm kết quả: `/phan/la-so` (năm ngoài lịch đã kiểm, ví dụ 01/01/1950), `/phan/phong-thuy` (vẫn trả đủ các phần, lời báo nằm ở phần có lỗi; năm sinh mà Bát Trạch không nhận nay có lời báo ở bước 1), `/phan/phong-thuy-thuoc`, `/phan/so`. Kiểu `Doan` (HTML và mã trạng thái) thay `String` làm kết quả của `Phan::tinh`. `/phan/so` không đi qua bộ đệm, như `van-menh` của `/api`.
- Ở `KHK_GIAO_DIEN=moi`: đường dẫn trang có `/` cuối chuyển 308 sang đường dẫn chuẩn; `GET /phan/<ten>` chuyển 303 về trang của màn; trang không có, lỗi 429 và 503 khi trình duyệt xin HTML là trang báo lỗi trong khung chung (`khung::trang_loi`, không mục nào sáng). `/api/*` giữ JSON. Chế độ `cu` không đổi.
- Trình đọc màn hình: bỏ `aria-live` trên các vùng kết quả lớn; `core.js` ghi "Đã có kết quả." hoặc lời báo lỗi vào dòng trạng thái ẩn `#qm-tt` (`role="status"`) của khung trang.
- Lịch dưới 520 px: hai nút tháng trước, tháng sau và các liên kết ở hàng trên, ô tháng, năm và nút Xem ở hàng dưới; kiểm ở 390 và 360 px, không còn nút đè nhau. Liên kết `rel="prev"` trượt sang trái, `rel="next"` sang phải (`boot.js`).
- Lá số Tử Vi trên điện thoại: chữ nhỏ nhất trong ô từ 10,5 px (trừ chỉ số `sup`); ô ngoài tam phương tứ chính đổi từ mờ 0,72 sang mờ 0,9 cùng nền trong hơn và sao chính màu phụ; màu Hóa Lộc, Hóa Khoa đậm hơn. Ở 390 px, chữ trong lưới đạt 4,5:1 ở cả sáng và tối (đo bằng màu tính ra).
- Vùng chạm tối thiểu 40 px: nút thẻ `.sub`, Nam/Nữ của Phong thủy, liên kết GitHub ở Về QMystic; tên QMystic ở thanh trên cao 44 px.
- Trang chủ từ 1024 px: số ngày và vòng giờ nhỏ lại để thứ và tháng không xuống dòng; "ngày Mậu Thìn", năm can chi không tách đôi. Quầng sáng `.emblem::before` dừng cùng huy hiệu khi cuộn khỏi màn.
- Tương phản ở chế độ sáng: "Đang trích" trên Về QMystic đậm hơn; số đếm trong nút lọc của Từ điển và Về QMystic bỏ độ mờ 0,7, theo màu chữ của nút. Cả hai nay trên 4,5:1.

## 14. Hợp tuổi và Nhắc ngày (22/12/2026)

- Hai trang chỉ có ở bản Rust, dùng chung `hop-nhac.js` và `css/hop-nhac.css`. Mã tính: `khk-web/src/ghep/hop_tuoi.rs`, `khk-tri-thuc/src/nhac_ngay.rs`.
- Hợp tuổi có bốn cách xem: cung mệnh (Tiểu Du Niên, chỉ khi cưới hỏi), can chi năm sinh, sao bản mệnh, mệnh nạp âm. Các cách không cộng thành điểm vì không sách nào cộng. Nạp âm chỉ ghi "Tham khảo" vì chưa thấy sách nào trong kho dạy cách xem đang phổ biến, và Hiệp Kỷ quyển 36 bác việc xét nạp âm của năm.
- Cung hợp hôn của nam theo 選擇要略 khác cách KHK đang dùng; kết quả theo cách đó nằm ở ghi chú cuối trang.
- Khi cưới hỏi, trang luôn hiện thẻ nói Hiệp Kỷ quyển 36 bác phép hợp hôn.
- Nhắc ngày: `/phan/nhac-ngay` trả bản xem trước, `/phan/nhac-ngay-tep` trả `text/calendar`. Giỗ ngày 30 rơi vào tháng thiếu thì nhắc ngày 29. Mỗi sự kiện có `UID` cố định theo ngày và loại.
- Ngày sinh, tên và ngày giỗ gửi bằng POST, máy chủ không lưu; trình duyệt nhớ ở `khk.hoptuoi`, `khk.nhacngay`. Riêng liên kết "Nhắc ngày này" từ Chọn ngày mang ngày đã chọn và tên việc trong địa chỉ.
- Chưa thử nhập tệp `.ics` trên điện thoại thật. Lời dẫn cho Google Lịch dựa trên trang trợ giúp của Google (nhập tệp chỉ làm được trên máy tính).

## 15. Đại Lục Nhâm (22/12/2026)

- Thẻ thứ ba của Hỏi một việc, chỉ có ở bản Rust. Phép tính: `khk-tam-thuc/src/luc_nham.rs`; ghép lời: `khk-web/src/ghep/luc_nham.rs`; hiển thị: `khk-giao-dien/src/luc_nham.rs`. Lời và câu sách ở `du-lieu/tri-thuc/luc_nham/`, chép sang `luc_nham.json` bằng `rust/tools/sinh_tri_thuc.py`.
- Phép tính khớp 720 khóa mẫu và 75 lá số in trong 六壬大全. Phép thiệp hại lấy độ sâu; quyển 9 có một lá số (庚辰日午时辰将) theo cách khác, bản khác của khóa này hiện ở mục ghi chú.
- Nguyệt tướng đổi đúng giờ trung khí. Quý nhân ngày hay đêm theo giờ mặt trời mọc, lặn ở nơi hỏi; người dùng tự chọn được ở Tùy chọn.
- Trang xét 56 trên 62 khóa: 31 khóa nhận ra từ bàn (`luc_nham.rs`) và 25 khóa xét thêm năm, tháng, mùa, ngày Lập, bản mệnh, hành niên (`luc_nham_hoan_canh.rs`). Cả 25 khóa có test theo ví dụ in dưới định nghĩa trong sách. Ví dụ của 刑傷 chỉ trúng khi lấy sơ truyền theo dị bản của phép thiệp hại. Sáu khóa chưa xét ghi lý do ở trường `chua_xet` của `khoa_the.yaml`; trang nêu tên sáu khóa ấy.
- Năm hỏi đổi ở Lập Xuân. Hành niên tính theo tuổi mụ: nam khởi Dần đi thuận, nữ khởi Thân đi nghịch; đây là lệ chung, chưa tìm được câu nói rõ trong các quyển đã đọc. Cần năm sinh và ô Giới tính ở Tùy chọn; thiếu thì các khóa cần hành niên không xét.
- Trang ghi điều sách nói, không kết luận việc thành hay hỏng. Bản dịch câu sách đã rà lại với nguyên văn ngày 22/12/2026, chưa có người biết chữ Hán hiệu đính.
- Việc hỏi và giờ hỏi gửi bằng POST, máy chủ không lưu.

## 16. Bốn tính năng từ đợt đọc sách 22/12/2026

- Cả bốn chỉ có ở bản Rust. `/api/*` giữ nguyên; phần mới chỉ nằm trong trang và các đoạn `/phan/*`.
- **Mộng và điềm** (`/mong-diem`, `khk-giao-dien/src/mong_diem.rs`, dữ liệu `du-lieu/tri-thuc/tap_chiem/`): `phan/giai-mong` tìm trong 988 điềm của Chu Công Giải Mộng, chỉ xét phần nói về thứ thấy trong mơ, khớp đúng dấu trước rồi mới khớp không dấu. Điềm có `nen_an` không hiện. `phan/diem-la` tra 12 loại điềm theo giờ của Ngọc Hạp Ký. Mỗi điềm một sách làm chứng, trang ghi rõ chỉ để tham khảo.
- **Bấm nhanh** (thẻ thứ tư của Hỏi một việc, `phan/bam-nhanh`): Tiểu Lục Nhâm theo tháng, ngày, giờ âm lịch. Hỏi từ 23 giờ tính sang ngày sau. Tháng nhuận tính như tháng thường; sách không nói tới.
- **Cửa, phòng, bếp** (tấm trong bước ba của Phong thủy, `phan/phong-thuy-bep`): phép tính ở `khk-tri-thuc/src/phong_thuy/cua_bep.rs`, tên sao khớp 64 cặp cửa và phòng chính của Dương Trạch Tam Yếu. Chỗ đặt gian bếp hai sách khác nhau, trang nêu cả hai.
- **Lục Hào, xét sâu**: phép xét ở `khk-dich/src/luc_hao_sau.rs`, ghép lời ở `khk-web/src/ghep/luc_hao.rs`. Kết quả thêm tiến thần, thoái thần, phản ngâm, phục ngâm, ám động, nhật phá, quái thân ở hào ẩn, các ngày có thể ứng kèm lý do. Hào tĩnh bị ngày xung ghi theo lệ vượng tướng, lời ghi nêu cả hai tên vì sách không giữ chặt lệ này.
- `phan/que-mau`: 14 quẻ có kết quả trong Tăng San Bốc Dịch và Bốc Phệ Chính Tông, an bằng cùng phép tính, kèm lời đoán của sách. Test `khk-dich/tests/luc_hao_sach.rs` đối chiếu bảng 64 quẻ, 274 quẻ chép trong sách và 14 quẻ này.
- Trang ghi điều sách nói, không kết luận việc thành hay hỏng. Bản dịch câu sách chưa hiệu đính.

## 17. Khuôn mặt (22/12/2026)

- Trang `/khuon-mat` (`khk-giao-dien/src/khuon_mat.rs`, `web/giao-dien/khuon-mat.js`, `css/khuon-mat.css`), dữ liệu `du-lieu/tri-thuc/tuong_phap/khuon_mat.yaml`: 80 vùng phủ tuổi 1 đến 99 và mười hai cung, theo Thủy Kính Tập, soát tuổi với Thần Tướng Toàn Biên. Không có trong `/api/*`.
- Mở trang thì hiện sẵn ví dụ 28 tuổi (Ấn Đường). Ô "Năm sinh âm lịch" đổi năm sinh ra tuổi mụ của năm nay rồi chọn vùng; máy chủ chỉ gửi năm âm lịch hiện tại.
- Trang chỉ tra vị trí, không chép lời đoán của sách. Chỗ hai sách ghi khác nhau nằm ở khóa `doi_chieu` của tệp dữ liệu.
- Hình là SVG viết sẵn. Mỗi điểm là liên kết tới dòng của nó trong danh sách, nên tắt JavaScript vẫn tra được. Đổi lớp và đổi bên nam nữ bằng `:has()` theo ô chọn. Khi có JavaScript, chạm hình lấy điểm gần nhất trong 34 px, thẻ kết quả chép dòng của danh sách.
- Xem cho nữ thì mọi vùng có đôi đổi bên, giữa mặt và viền mặt giữ nguyên. Sách chỉ ghi nữ tính từ tai phải; phần còn lại là cách hiểu của KHK, trang có ghi.
- Tuổi và giới tính chỉ dùng tại máy người xem, không gửi đi, không lưu.

## 18. Tiếng Anh và tiếng Nhật (22/12/2026)

- Hàm dựng trang vẫn viết tiếng Việt. Ngay trước khi gửi, `khk-web/src/xu_ly/giao_dien.rs` đưa HTML qua `khk_ngon_ngu::dich_html`, tra bảng ở `du-lieu/ngon-ngu/` (cách ghi: `README.md` trong thư mục đó). Bản dịch nằm trong bộ đệm kết quả.
- Người xem chọn bằng ba nút "Tiếng Việt", "English", "日本語" trong menu ngôn ngữ trên thanh trên hoặc trong bảng cài đặt; lựa chọn lưu ở cookie `qm_lang` trên máy họ. Mặc định tiếng Việt, không đoán theo trình duyệt. Trang có `Vary: Cookie`.
- Tệp JavaScript, từ điển và bảng chữ Hán có bản dịch ở cùng địa chỉ, thêm `?nn=<ngôn ngữ>-<mã băm của bảng>`.
- Chữ người dùng gõ mang `translate="no"` hoặc đi qua chỗ trống `{t}`, nên không bị dịch.
- Vẫn tiếng Việt: bài văn khấn, thẻ cổ thư và lời sách trích, nội dung giải mộng, thư mục sách, `/api/*`, bản Markdown của lá số và bài khấn, tệp lịch `.ics` tải về (bản Markdown của trang Phong thủy theo ngôn ngữ đang chọn). Tìm giải mộng phải gõ tiếng Việt.
- Bản dịch chưa có người hiệu đính.

## 19. Khoa học (23/12/2026)

- Trang `/khoa-hoc` (`khk-giao-dien/src/khoa_hoc.rs` và thư mục cùng tên, `web/giao-dien/khoa-hoc.js`, `css/khoa-hoc.css`), dữ liệu `du-lieu/tri-thuc/khoa_hoc/`. Lời sách, số đo và nghiên cứu để riêng, không cộng thành một điểm. Không có trong `/api/*`.
- **Nắng gió**: hai hoa tám hướng, cột theo giờ và theo tháng cho TP.HCM, Hà Nội, số NASA POWER 2022–2024. SVG vẽ ở máy chủ, đổi thành phố và hướng bằng `:has()`. Hình mặt trời đi quanh nhà cần JavaScript, chỉ chạy một lượt khi bấm. Giờ nắng gắt là giờ mặt nhà nhận từ 120 W/m² (mức do KHK đặt).
- **Xem nhà**: 12 mục, tối đa ba căn, lưu ở `localStorage` (`qm-phieu-nha`), không gửi đi.
- **Nghiên cứu**: thẻ theo môn, bốn biểu đồ. Nguồn ghi mức đã đọc trong `nghien_cuu.yaml`.
- **Thử mù**: `POST /phan/thu-mu` ra đề, `POST /phan/thu-mu-cham` chấm. Máy chủ không giữ trạng thái: đề dựng lại từ ngày giờ sinh và số `hat`, đáp án không nằm trong HTML của đề. Bốn lời mồi lấy từ lá số của ngày sinh ngẫu nhiên. Cung hai chính tinh lấy sao đứng trước theo thứ tự sách, cung trống mượn cung đối diện; đây là quy ước của KHK. Điểm các lần làm lưu ở `localStorage` (`qm-thu-mu`).
- Cuối bước 2 của trang Phong thủy có tấm "Đo được" (`data-o="do"`) cùng số liệu, chấm tím là hướng tốt theo cung chủ nhà. Chung cư tính theo cửa căn hộ thì không hiện tấm này, vì cửa thường mở vào hành lang.

## 20. Hướng dẫn và giải nghĩa (23/12/2026)

- Trang nào cũng có thẻ gập "Hướng dẫn và giải nghĩa"; trang nhiều công cụ thì mỗi công cụ một thẻ (24 thẻ). Nội dung ở `khk-giao-dien/src/giai_nghia.rs`, kiểu `.gn` trong `css/nen.css`.
- Thẻ có các phần: Đây là gì, Cách dùng, Đọc kết quả, Từ hay gặp, Câu hỏi hay gặp. Hai phần cuối bỏ trống được.
- Lời viết cho người chưa biết huyền học, câu ngắn, không hứa đoán đúng. Tính năng mới phải có thẻ; test `moi_trang_co_the_huong_dan` đếm thẻ ở từng trang.
- Thẻ thay các mục "Cách dùng" cũ ở Lá số, Phong thủy, Về và các công cụ. Các thẻ "Cách đọc", "Đọc theo thứ tự nào" cạnh kết quả giữ nguyên.
- Câu của phần tính có tên khóa và mã máy (`next_day`, `VN_AMLICH_UTC7_V1`…). Trang bỏ các mã đó bằng `dung_chung::bo_ma_may`; CLI và `/api/*` giữ nguyên.
- Trang Về có phần "Trong trang có gì": 13 mục kèm một câu giới thiệu, bảng `CO_GI` trong `ve.rs`. Thêm trang mới thì thêm một dòng (test `du_moi_trang`).

## 21. Ô ngày giờ và "Không rõ giờ sinh" (25/12/2026)

- Mọi ô ngày, giờ dùng chung `web/giao-dien/ngay.js` và phần `.dp` trong `css/nen.css`: các ô Ngày / Tháng / Năm và Giờ : Phút gõ liền tay hoặc dán cả ngày, nút mở bảng lịch, nút mở bảng canh giờ, lời báo tiếng Việt cạnh ô. Thứ tự luôn là ngày, tháng, năm, không theo ngôn ngữ của trình duyệt.
- Hai cách dùng: máy chủ dựng khung bằng `o_ngay.rs` (Lá số, Thử mù, Hợp tuổi, ngày giỗ), hoặc để ô `date`, `time`, `datetime-local` như thường và `ngay.js` thay lúc tải trang. Ô gốc thành ô ẩn, giữ tên và dạng giá trị nên máy chủ không đổi. Dòng thêm bằng JavaScript thì gọi `QM.oNgay(dòng)`.
- Trang chọn Âm lịch thì bảng lịch hiện 30 ngày, không có thứ. Bảng canh giờ ghi giờ giữa canh; giờ Tý tách hai nửa vì từ 23 giờ có thể tính sang hôm sau.
- Trình duyệt không có Popover API hoặc tắt JavaScript thì ô gốc vẫn gõ và gửi được.
- **Không rõ giờ sinh** (ô `kg` ở Lá số): xem được Bát Tự với ba trụ năm, tháng, ngày. Máy chủ tính ở 13 giờ trải đủ 12 canh (`khong_gio` trong `khk-web`), `la_so/khong_gio.rs` chỉ giữ điều đúng với mọi giờ; tuổi khởi vận ghi thành khoảng. Ngày giao tiết thì trụ tháng ghi hai khả năng và không có đại vận. Tử Vi, Sổ vận mệnh và Thử mù vẫn phải có giờ, trang không đoán giờ thay người xem.

## 22. Màn thấp: 1920×1080 zoom 150% (26/12/2026)

- Màn 1920×1080 zoom 150% có khung nhìn chỉ còn khoảng 1280×600. Mọi chỉnh cho màn này nằm trong đúng một điều kiện, đặt cuối `css/nen.css` và cuối tệp CSS của từng trang:
  `@media (min-width: 1000px) and (max-height: 699px) and (hover: hover) and (pointer: fine)`.
- Trong khối: bớt khoảng trống, thẻ hướng dẫn đang gập (hoặc cụm nút) lên cùng hàng tiêu đề, biểu mẫu dàn hết bề ngang khi chưa có kết quả. Không thu nhỏ chữ, không dùng `zoom` hay `scale`.
- Ở 1280×560, chưa bật Chữ to: Trang chủ thấy đủ sáu ô; Lá số, Chọn ngày, Hỏi một việc, Hợp tuổi, Nhắc ngày, Mộng và điềm thấy nút gửi; Lịch thấy đủ tháng năm tuần (tháng sáu tuần cần cuộn). Văn khấn, Từ điển, Khoa học, Khuôn mặt, Về QMystic và phần kết quả cuộn như thường.
- Bản đồ khuôn mặt giữ cỡ hình: thu cho vừa màn thì số trong hình nhỏ đi.
- Cần chữ to hơn thì bấm `A+` trên thanh trên (Chữ to, có từ 01/01/2027).
- Sửa khối này thì kiểm 1280×560, 1280×600, 1280×650, sáng và tối, rồi so ảnh trước sau ở 390×844, 768×1024, 1440×900, 1920×960: ngoài khối không được đổi.

## 23. Đăng nhập (30/12/2026)

- Mọi trang xem tự do. Đăng nhập chỉ để lưu dữ liệu riêng của từng người. Tắt sẵn: không có `QID_CLIENT_ID` thì trang, đường dẫn và header giống bản chưa có đăng nhập.
- Thư viện `qid-client` chép từ repo `qid` vào `rust/vendor/qid-client` bằng `tools/chep-client.sh` của repo đó. Không sửa trong `vendor`; `NGUON.txt` ghi số bản, commit và mã SHA-256.
- `/auth/login`, `/auth/callback`, `/auth/silent-done`, `/auth/logout`, `/auth/qid.js`, `/api/me` do `qid-client` trả lời, đi qua `xu_ly_dang_nhap` (`khk-web`) để có cùng giới hạn tần suất, header bảo mật và log.
- HTML giống nhau với mọi người xem. `/auth/qid.js` đặt `data-qid="in|out"` trên `<html>`; CSS chọn nút "Đăng nhập" của khách (`qid-out`, điện thoại là hình người) hay nút chữ cái đầu của tên (`qid-in`). Lúc chưa biết thì giữ chỗ theo lần trước (`localStorage` khóa `qm-qid`) để thanh trên không xô lệch. Nút của khách chỉ có khi `KHK_LOGIN_BUTTON=1`.
- Khi bật, `Referrer-Policy` là `same-origin` thay cho `no-referrer`. Với `no-referrer`, trình duyệt gửi `Origin: null` theo biểu mẫu Đăng xuất và `qid-client` từ chối (403).
- Tự vào không rời trang (`qid-client` 0.3.0, 01/01/2027): người đã đăng nhập ở trang QHome khác thì `qid.js` hỏi nơi đăng nhập trong một khung ẩn rồi đổi nút tại chỗ. CSP vì vậy có `frame-src 'self' <gốc của QID_ISSUER>`, chỉ khi bật đăng nhập; không đè header của `/auth/silent-done`. Nơi đăng nhập chưa có trạm hỏi ngầm, hoặc đặt `QID_SILENT=off`, thì chuyển cả trang như trước.
- Phần nào của trang đổi theo người đăng nhập thì chờ `window.qid`. `qid.js` chỉ đặt trạng thái một lần cho mỗi lần mở trang: phát `qid:change` ở `document` rồi trả ngay kết quả đó cho `window.qid`. Chờ `window.qid` thì không lỡ sự kiện phát trước khi tệp của trang chạy.
- Phiên nằm trong RAM; khởi động lại máy chủ thì người đang đăng nhập được đưa vào lại, không phải bấm.
- Thử trọn vòng trên máy phát triển: chạy `qid-fake` của repo `qid` (cổng 9100), đặt `QID_ISSUER=http://localhost:9100/auth/v1/`, `QID_CLIENT_ID=qid-admin`, `QID_CLIENT_SECRET=test-client-secret`, `QID_REDIRECT_URL=http://localhost:<cổng>/auth/callback`, đặt thêm `KHK_STATE_DIR` là một thư mục trống, rồi mở `http://localhost:<cổng>/auth/login`. Thử tự vào: bật trạm của `qid-fake` bằng `set_station(Station::Here)`, đặt sẵn cookie `qid_sso=1` ở `localhost` rồi mở trang.

Sổ của tôi (`/so-cua-toi`):

- Mỗi người một tệp JSON trong `KHK_STATE_DIR` (không đặt thì `STATE_DIRECTORY` của systemd, trên máy thật là `/var/lib/khk`): `so/<SHA-256 của mã tài khoản>.json`. Tệp không có email và tên trong tài khoản. Bật đăng nhập mà không có thư mục này thì máy chủ dừng lúc khởi động.
- Ghi ra tệp tạm, `fsync`, rồi đổi tên. Tệp hỏng thì báo lỗi, không ghi đè; người dùng vẫn bấm "Xóa hết" được.
- Mỗi ngày chép một bản vào `sao-luu/YYYY-MM-DD`, giữ bảy bản. Dữ liệu đã xóa còn trong bản sao tối đa bảy ngày; trang ghi rõ điều này.
- `GET /api/so-cua-toi` trả sổ của người đang đăng nhập (`?tai=1` là tệp tải về); `POST` nhận một thay đổi: `luu`, `doi-ten`, `xoa`, `xem`, `ghi-lich-su`, `xoa-lich-su`, `nhac`, `bo-nhac`, `xoa-het`. Người là ai do phiên ở máy chủ quyết định. `POST` chỉ nhận yêu cầu từ chính trang. Mọi trả lời `no-store`; log không có nội dung.
- Giới hạn 30 lá số, tên gợi nhớ 40 ký tự. Lá số được kiểm bằng cùng mã với biểu mẫu Lá số. Người dưới 16 tuổi (tính theo ngày dương lịch, giờ Việt Nam) thì máy chủ từ chối lưu, và kết quả không có nút lưu.
- Trang không nằm trong `Man` nên không có trong menu và `sitemap.xml`; lối vào là bảng tài khoản. Máy chủ giữ `noindex`.
- Lịch sử xem: `core.js` gửi tên mục (`data-man`) mỗi lần người đã đăng nhập mở một mục, trừ Trang chủ và Sổ của tôi; mở lá số từ sổ thì kèm mã lá số. Máy chủ giữ 50 lần gần nhất, gộp lần mở liền nhau của cùng một mục. Không gửi nội dung đã nhập. Lịch sử tắt sẵn, người dùng tự bật (chủ dự án chốt ngày 30/12/2026); chưa bật thì máy chủ bỏ qua yêu cầu này. "Xóa hết" đưa về tắt.
- Nhắc ngày chỉ lên tài khoản khi người dùng bấm "Bật đồng bộ". Bật rồi thì mỗi thay đổi tự gửi sau 0,7 giây, kèm số bản (`ban`); số bản cũ bị từ chối (409 `STALE`) và trang hỏi giữ danh sách nào. Khóa `khk.nhacngay.cho` báo còn thay đổi chưa gửi được. "Ngừng và xóa khỏi tài khoản" để lại danh sách trên máy đang dùng.
- Hợp tuổi có ô "Lấy từ sổ" cho từng người khi sổ có lá số; máy chủ không lưu kết quả Hợp tuổi.
- `localStorage` khóa `qm-tk` liệt kê các khóa đang giữ dữ liệu lấy từ tài khoản (`khk.laso`, `khk.hoptuoi`, `khk.nhacngay`); đăng xuất hoặc hết phiên thì `core.js` xóa các khóa ấy. Lá số nhớ từ lúc chưa đăng nhập thì trang Sổ của tôi hỏi trước, không tự đưa lên.
- Test dùng người thử qua header `X-KHK-Test-User`, chỉ có ở bản build với `test-hooks` và khi bật đồng hồ thử.

## 24. Quy ước sau đợt audit Q Kit 4.2 (30/12/2026)

Các biến và kiểu dùng chung nằm ở `css/nen.css`. Trang mới dùng lại, không đặt giá trị riêng.

| Phần | Quy ước |
|---|---|
| Cỡ chữ | Tám bậc `--chu-1` đến `--chu-8`. Bậc nhỏ nhất không dưới 11 px và chỉ dùng cho nhãn phụ; chữ cần đọc từ 12 px trở lên |
| Bo góc | `--r1` 8 px, `--r2` 14 px, `--r3` 20 px, `--r` 24 px cho thẻ, 999 px cho nút |
| Màu | Màu của tứ hóa, sao lưu, nắng gió, tia sáng là biến ở `:root`, đủ bộ sáng và tối |
| Nút đang chọn | Nền sáng nổi: chuyển mục, chuyển cách xem. Nền đậm: lựa chọn trong biểu mẫu. Tím đặc: mục đang mở ở menu |
| Núm trượt | `core.js` đo nút đang chọn và đặt `data-num`, `--nx`; nhóm một hàng có núm trượt, nhóm xuống nhiều hàng đổi màu tại chỗ |
| Dòng bấm để mở | Mọi `<summary>` có mũi tên chung, xoay khi mở. Trang không tự vẽ mũi tên riêng |
| Rê chuột | Đặt trong `@media (hover:hover)` để điện thoại không giữ màu sau khi chạm |
| Chuyển động | Kết quả hiện dần khoảng 0,25 giây, bảng nổi đóng nhanh hơn mở; chép xong nút hiện dấu tích. Giảm chuyển động thì đổi ngay |
| Ẩn khi có JavaScript | `boot.js` đặt `data-js` trên `<html>` trước khi vẽ. CSS dùng `[data-js]`; script của trang không đặt lại, nếu không trang bị nhảy lúc mở |
| Ô nhập thiếu | Lỗi hiện dưới ô (`.dp-loi`), không dùng bong bóng của trình duyệt |
| Tốt, xấu | Kèm hình: tròn là tốt, vuông là trung bình, thoi là xấu |

Lá số Tử Vi:

- Chế độ Gọn trên điện thoại ẩn sao phụ không có tứ hóa, để chữ còn lại to hơn. Đủ sao và Đọc từng ô vẫn hiện hết.
- Lần xem đầu, hai thẻ hướng dẫn mở sẵn nhưng nằm dưới lá số.

Chưa thử: điện thoại thật. Safari và Firefox: mục 25.

## 25. Safari và Firefox (30/12/2026)

Thử bản `v2.7.0` bằng Firefox 162 và WebKitGTK 2.52 (cùng bộ máy với Safari), trên máy ảo Linux, điều khiển qua WebDriver.

- Mở 18 địa chỉ ở cỡ điện thoại (giao diện tối) và 1920×1080 (giao diện sáng): không lỗi JavaScript, không tràn ngang, bố cục khớp Chromium, chỉ khác chỗ ngắt dòng.
- Thao tác ở cỡ điện thoại và 1280×800: gõ ngày giờ, bảng lịch, canh giờ, gửi biểu mẫu các môn, đổi sáng tối, cỡ chữ, ngôn ngữ, giải nghĩa, chép và tải tệp. Tất cả đạt sau khi sửa.

| Lỗi | Nguyên nhân | Quy ước từ nay |
|---|---|---|
| Tia sáng quanh logo lộ ô vuông trên Safari | `filter` và `clip-path` trên cùng một phần tử có chuyển động | Không đặt hai thuộc tính này trên cùng một phần tử |
| Ô chọn bị phủ lớp xám trên Safari | Safari vẽ kiểu ô chọn của máy đè lên nền | `nen.css` tắt kiểu của máy và vẽ mũi tên cho mọi `select`; trang chỉ đặt màu nền, viền |
| Bấm vào ô ngày đã có số rồi gõ ngày khác thì năm bị sai trên Safari | Safari bỏ bôi đen lúc nhả chuột, số gõ vào bị nhảy ô | `ngay.js` chặn hành vi mặc định của `mouseup` ở cú bấm đầu vào ô |
| Nút Chép nội dung có thể bị Safari từ chối | Gọi bộ nhớ tạm sau khi chờ máy chủ, lúc đó Safari không còn tính là cú chạm | Chữ phải chờ máy chủ thì chép bằng `QM.chep(promise)` |
| iPhone tự phóng to trang khi chạm ô nhập | Ô chữ dưới 16 px: ô ở bài văn khấn | Ô nhập trên iOS không dưới 16 px |

Hai lỗi cuối sửa theo cách iOS hoạt động, máy ảo không tái hiện được. Còn phải thử trên iPhone thật: hai lỗi này, la bàn ở Phong thủy, in ra PDF.

Khi chụp ảnh tự động: ảnh qua WebDriver của Firefox không có lớp làm mờ nền (`backdrop-filter`), nên bảng nổi trông như bị chữ phía sau xuyên qua; chụp cả màn hình thì đúng.

## 26. Hôm nay của tôi (31/12/2026)

`/hom-nay-cua-toi` gom ngày, tuổi của người trong Sổ của tôi và việc sắp tới vào một trang. Mẫu do chủ dự án duyệt ngày 31/12/2026: https://claude.ai/artifact/T2MdekisNz4hAbWAphewtU

- Trang chỉ có khi bật đăng nhập; tắt thì trả 404. Lối vào là bảng tài khoản và một dòng ở thẻ Hôm nay của Trang chủ. Trang không nằm trong `Man`, menu và `sitemap.xml`; máy chủ giữ `noindex`.
- HTML giống nhau với mọi người xem. Phần riêng do `GET /api/hom-nay-cua-toi` trả dưới dạng đoạn HTML (`?gon=1` là dòng ở Trang chủ), luôn `no-store` và không vào bộ đệm dùng chung. Trang không lưu thêm loại dữ liệu nào.
- Người trong sổ đứng ở chi năm sinh trên vòng 12 chi. Nối đỏ nét đứt là xung, nối vàng là hợp. Xung, hợp lấy từ phép tính của Chọn ngày, theo can chi năm đổi ở Lập Xuân, nên có thể khác tuổi theo Tết của người sinh giữa hai mốc.
- Bấm một ngày trong hai tuần tới thì thẻ ngày, vòng và danh sách người đổi theo; máy chủ đã gửi đủ 14 ngày nên không tải thêm.
- "Sắp tới" gồm việc trong 45 ngày: mùng 1, rằm, lễ, giỗ, ngày đã chọn lấy từ Nhắc ngày đã đồng bộ, và người sang đại hạn mới lúc Tết. Dòng Nhắc ngày đang gõ dở thì bỏ qua.
- Trang không ghi vận từng ngày theo Tử Vi, vì chưa đủ sách để chọn cách an lưu nguyệt, lưu nhật.
- Hai chi đứng ngang nhau trên vòng cùng có người thì nhãn thu hẹp, nhóm từ hai người chỉ ghi số.
- Màn từ 1600 px: ba cột, "Sắp tới" đứng suốt cột phải, hai tuần nằm một hàng.

Đã xem bằng Chromium ở 390, 768, 1440, 1920, 2560 px, sáng và tối, ba ngôn ngữ, sổ trống, sổ 4 người, sổ 30 người. Ngày 31/12/2026 thử thêm trên Firefox 162 và WebKitGTK 2.52 (1440, 1920 px và cửa sổ hẹp, sáng và tối, đăng nhập giả qua HTTPS): không tràn ngang, không lỗi script, đăng xuất rồi bấm quay lại không hiện dữ liệu cũ. Chưa thử điện thoại thật và đăng nhập thật.
