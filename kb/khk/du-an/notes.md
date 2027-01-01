# khk/du-an: quyết định và điểm còn mở

Trang viết tay. Ghi quyết định của chủ dự án và điểm còn mở mà mã nguồn không tự nói ra. Sửa trang này qua PR; lệnh `khk-cong-cu -- sinh` không đụng tới.

## Thứ tự ưu tiên nguồn

- Mã và dữ liệu trong repo > tài liệu trong `docs/` > trang KB. Trang KB lệch với repo thì repo đúng, và phải sinh lại KB.
- Giữa các sách cổ: theo quy tắc ở `topics/quy-tac-chon-di-ban.md`.

## Điểm còn mở

Đóng một điểm thì xóa dòng ở đây và ghi kết quả vào quyết định tương ứng. Ngày trong ngoặc là ngày ghi điểm đó.

Kiểm trên máy thật:

- iPhone thật với bản `v2.7.0`: gõ ngày sinh, nút Chép, la bàn Phong thủy, in PDF. Safari và Firefox mới thử trên máy ảo (30/12).
- Samsung Internet; nhập tệp lịch `.ics` trên điện thoại (22/12, 23/12, 29/12).
- IP khách sau Cloudflare và Caddy: `docs/rust/PHAT_HANH.md` mục 7 còn ghi là suy luận (15/12, 20/12).
- Âm lịch 1901–1967 đã khớp bảng của Đài thiên văn Hồng Kông (30/12); chưa so với một cuốn lịch Việt Nam in thời đó.

Nội dung theo sách:

- OPEN-002: bản dịch thẻ cổ thư chưa có người hiệu đính (`du-lieu/tri-thuc/cards.yaml`). Bản dịch câu sách ở Lục Nhâm, giải mộng, điềm lạ, Lục Hào, tướng pháp và bản tiếng Anh, tiếng Nhật cũng vậy (22/12, 23/12); riêng giải mộng, điềm lạ, Lục Hào và lời thử mù lá số đã được Claude soát lại với câu Hán ngày 31/12/2026.
- Huyền Không mới theo một sách; cần sách thứ hai như 地理辨正疏 hoặc 宅運新案 (12/12). Còn thiếu bảng nhập tù của đả kiếp, thu sơn xuất sát (11/12).
- Kỳ Môn chưa tính nhập mộ, vượng suy của cửa và sao, nên hướng dẫn đọc chưa chỉ được (12/12).
- Lục Nhâm còn sáu khóa 繁昌, 解離, 二煩, 天寇, 迍福, 災厄 và câu gốc cho cách khởi hành niên (22/12).
- 天德 ở tháng 2, 5, 8, 11; sáu cung sau của mười hai cung ở 神相全編; cách đổi bên cho nữ ngoài phần tai; tứ hóa can Canh (22/12).
- Khoa học: 13 trong 18 nguồn mới đọc bản tóm tắt (23/12).

Việc chờ bên khác hoặc chờ chủ dự án:

- Đăng nhập đã bật ngày 01/01/2027. Còn chờ chủ dự án thử lưu lá số, đăng xuất và mở trên iPhone (01/01).
- Chuyển hướng tên miền cũ từ 302 sang 301 do `qhome-network` quyết định (29/12).
- Tiếng Anh, tiếng Nhật chưa có địa chỉ riêng nên công cụ tìm kiếm chưa thấy (23/12).

## Quyết định (mới nhất ở trên)

Cũ hơn 24/12/2026:

- [Từ 20/12 đến 23/12/2026](topics/quyet-dinh-2026-12-20-den-23.md)
- [Từ 01/12 đến 19/12/2026](topics/quyet-dinh-2026-12-01-den-19.md)
- [Tháng 11/2026](topics/quyet-dinh-2026-11.md)
- [Điểm mở đã đóng](topics/diem-mo-da-dong.md)

Trang này dài quá 12 KB thì chuyển các dòng cũ sang một trang mới trong `topics/` và thêm link ở trên.

- 2027-01-01 · Chủ dự án chốt header chung cho các trang QHome (`contracts/header.md` của `qhome-network`): đủ chỗ thì bày sẵn Chữ to, sáng tối, ngôn ngữ trên thanh trên, hẹp thì gom vào bánh răng; menu rê chuột là mở; lựa chọn sáng tối và chữ to dùng chung mọi trang. Cỡ chữ ba mức thành bật tắt, thay quyết định ngày 27/11/2026 về ba nút cỡ chữ. Cách làm: `docs/rust/GIAO_DIEN.md` mục 2. Vào bản `v2.9.0`, cùng `qid-client` 0.3.0 để tự vào mà trang không nháy (`GIAO_DIEN.md` mục 23).
- 2027-01-01 · Chủ dự án chốt bộ icon chữ Q có cán kính lúp cho mọi trang QHome, thay khung cũ, và cho "các phiên sửa xong deploy luôn" (viết ở project QHome-Network). QMystic giữ âm dương và tám quẻ, nền chàm `#322A7C`, `#19124A`; bỏ viền bát giác. Vào bản `v2.8.1`. Cách dùng: `docs/rust/GIAO_DIEN.md` mục 3.2.
- 2026-12-31 · Chủ dự án viết ở project QHome-Network: "muốn bật luôn login toàn bộ". Bật trên `v2.8.0` bằng cấu hình; khách chưa thấy nút Đăng nhập ở đầu trang (`KHK_LOGIN_BUTTON=0`, theo kế hoạch đã duyệt).
- 2026-12-31 · Chủ dự án duyệt mẫu trang Hôm nay của tôi ("Ok duyệt hêt", "nếu xanh hết thì đưa hàng chờ deploy"). Trang hiện mọi lá số trong Sổ của tôi, không chỉ người đăng nhập; đây là đề xuất đi kèm mẫu, khác lời dặn 25/11 "mỗi cá nhân tự coi". Vào bản `v2.8.0`, tắt sẵn cùng đăng nhập. Cách làm: `docs/rust/GIAO_DIEN.md` mục 26.
- 2026-12-31 · Soát lời Việt giải mộng, điềm lạ, Lục Hào, trang Khoa học với câu Hán. Chỗ 周公解夢 chép sai chữ thì dịch theo 夢解全書 (`chep_sai`, 39 câu); chỗ hai sách nói ngược nhau thì giữ cả hai (`noi_nguoc`, 17 câu). Điềm 大吉, 大凶 dịch là "rất tốt", "rất xấu"; 小吉 không nâng lên.
- 2026-12-30 · Đọc trọn bảy bộ sách ảnh còn lại (việc thứ tư trong đêm, chủ dự án cho chạy lúc 23:14). Không đổi phép tính; chỗ sách khác KHK ghi ở [trang sách ảnh 30/12](topics/sach-anh-2026-12-30.md). Phần này không nằm trong bản `v2.7.0`. Còn mở: tiểu vận chưa tính, sách có hai cách khởi.
- 2026-12-30 · Chủ dự án đồng ý (23:14, "ok cho chạy hết") giữ `v2.7.0` lại đến sáng 31/12, gộp thêm việc làm trong đêm (PR #228 đến #232) rồi cài một lượt. Cùng tối dặn: xong các phiên thì cập nhật KB, README và hình demo theo bản mới nhất.
- 2026-12-30 · Chủ dự án cho soát lịch và lá số với nguồn độc lập. Đã sửa ba lỗi: ba tháng âm lịch trước 1921, người quá 12 đại hạn, đại vận sau vận thứ 8. Cách hiểu của phiên làm: người sinh ở miền Nam 1968–1975 vẫn tính theo UTC+7, chỉ thêm lưu ý. Số liệu: `docs/KIEM_CHUNG.md`.
- 2026-12-30 · Chủ dự án cho gộp hết vào hàng chờ deploy: bản `v2.7.0` gồm PR #222 đến #226. Cách hiểu của phiên làm: đăng nhập lên ở trạng thái tắt, vì phía QHome chưa khai báo xong.
- 2026-12-30 · Chủ dự án cho sửa toàn bộ 26 điểm của đợt audit bằng Q Kit 4.2 (báo cáo ngoài repo). Quy ước giao diện mới: `docs/rust/GIAO_DIEN.md` mục 24. Trang KB này tách quyết định cũ ra `topics/`, trang mã Rust tách theo crate.
- 2026-12-30 · Chủ dự án chọn "Tự do xem, đăng nhập để lưu": mọi mục xem được không cần đăng nhập; đăng nhập (qua QId, `id.qhome.cloud`) để lưu lá số, lịch sử xem, nhắc ngày và đồng bộ giữa các máy. Cùng ngày duyệt thêm thư viện `qid-client` và chọn không lưu lá số của người dưới 16 tuổi lên tài khoản (vẫn xem bình thường). Cùng ngày đồng ý lưu cả ba loại, riêng lịch sử xem tắt sẵn, ai muốn thì tự bật. Tính năng để tắt sẵn; cách làm: `docs/rust/GIAO_DIEN.md` mục 23. Còn mở: cài đặt chờ phần nền của `qhome-network` và chủ dự án chốt.
- 2026-12-29 · Chủ dự án chốt mỗi trang QHome một màu logo và cho thay logo trên các trang; QMystic màu chàm (`#381F78`, `#150B40`), hình bát quái giữ nguyên. Cỡ nhỏ dưới 64 px dùng bản không có tám quẻ. Bản gốc: `qhome-network`, `logo/khk/`; cách dùng: `docs/rust/GIAO_DIEN.md` mục 3.2.
- 2026-12-29 · Chủ dự án dặn sửa link cũ và SEO sang `mystic.qhome.cloud` (tên miền mới từ 27/12/2026, tên hiển thị QMystic giữ nguyên). Tài liệu ghi lịch sử giữ tên cũ. Còn mở: khai báo tên miền mới ở Google Search Console; đổi chuyển hướng tên cũ từ 302 sang 301 do bên `qhome-network` quyết định.
- 2026-12-29 · Chủ dự án chốt gắn tag và deploy chung một lượt: nộp hồ sơ cài vào `cho-deploy/` của `qhome-network` khi tag chưa có, QHome-ALLinONE tạo tag, kiểm gói rồi cài; phiên KHK không tự gắn tag. Cách làm: `docs/rust/PHAT_HANH.md` mục 4.
- 2026-12-27 · Chủ dự án thấy thanh menu dàn đủ 15 mục là quá nhiều và chọn: thanh trên còn sáu mục chính (Trang chủ, Lá số, Lịch, Chọn ngày, Phong thủy, Văn khấn), chín trang còn lại vào "Thêm" chia bốn nhóm (thay yêu cầu dàn hết ngày 25/12). Cách làm: `docs/rust/GIAO_DIEN.md` mục 2.
- 2026-12-26 · Chủ dự án yêu cầu sửa giao diện cho màn 1920×1080 zoom 150% (khung nhìn khoảng 1280×600) mà không đổi màn khác; chữ dễ đọc được ưu tiên hơn vừa một màn. Mọi chỉnh nằm trong một điều kiện `@media`, mô tả ở `docs/rust/GIAO_DIEN.md` mục 22. Cách hiểu của phiên làm: Cỡ chữ "Lớn" có sẵn đủ thay nút "Chữ to" riêng.
- 2026-12-25 · Chủ dự án chốt: Tự động chỉ theo giờ mặt trời của trang, kể cả khi Chrome ép tối (thay yêu cầu ngày 23/12 về việc chuyển sang màu tối khi bị ép). Áp dụng luôn cho Night Eye, Midnight Lizard, Dark Mode là cách hiểu của phiên làm, chủ dự án chưa nói tên ba tiện ích này. Cách làm: `docs/rust/GIAO_DIEN.md` mục 3.5.
- 2026-12-25 · Chủ dự án báo người nhà sinh 1964, 1965 không xem được Tử Vi. Lá số, Sổ vận mệnh, bài thử mù nay nhận người sinh từ 1900: ngày dương 1900–1967 đổi âm lịch theo UTC+8, từ 1968 theo UTC+7. Sổ vận mệnh in được cho trẻ chưa vào đại hạn đầu. Còn mở: âm lịch trước 1968 chưa so với lịch in.
- 2026-12-25 · Chủ dự án yêu cầu: ô nhập ngày tháng dùng component hợp lý hơn bằng tiếng Việt; cho bỏ trống giờ sinh ở chỗ tính được; thanh menu trên dàn hết các mục nếu đủ chỗ. Cách làm: `docs/rust/GIAO_DIEN.md` mục 2 và 21. Cách hiểu của phiên làm: thiếu giờ chỉ xem Bát Tự ba trụ, không đoán giờ cho Tử Vi và Sổ vận mệnh. Còn mở: chưa thử trên điện thoại thật.
- 2026-12-24 · Chủ dự án duyệt thứ tự menu mới (Khoa học ra thanh trên; Từ điển, Khuôn mặt, Nhắc ngày vào Thêm), nút bánh răng với công tắc gạt, kinh luân khuất một phần ba ngoài mép và mờ hơn. Cùng ngày dặn: màn 1080p, 2K thêm cột hoặc vùng nội dung thay vì kéo giãn thẻ; đoạn văn tiếng Việt giãn dòng 1.7, bảng và nút giữ 1.5. Cách làm: `docs/rust/GIAO_DIEN.md` mục 2. Còn mở: chưa thử trên điện thoại thật.
