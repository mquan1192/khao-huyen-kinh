# Mã Rust: khk-web

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-web/` · State: current

## Tệp

Máy chủ `khk-web`: cùng API và trang tĩnh với server.py, tính ngay trong tiến trình

- `rust/crates/khk-web/src/api.rs`: Lớp API của `khk_api.py`: bảng môn, lỗi API và cách một yêu cầu tính đổi thành kết quả (`run_mon`). Bản Rust gọi thẳng `khk_cli::chay_mon` trong tiến trình thay vì chạy CLI Python.
- `rust/crates/khk-web/src/bo_dem.rs`: Bộ đệm kết quả tính trong RAM (`ResultCache` của `server.py`): LRU có hạn giờ, khóa là SHA-256 của (môn, format, thân yêu cầu). Không ghi đĩa, không log.
- `rust/crates/khk-web/src/cau_hinh.rs`: Cấu hình từ biến môi trường `KHK_*`, cùng mặc định và cùng cách chặn giá trị với `Config` của `server.py`.
- `rust/crates/khk-web/src/ghep/bat_trach.rs`: Bát Trạch (hướng nhà) theo 陽宅十書, như `bat_trach.py`: cung mệnh (phúc nguyên), nhóm Đông tứ hay Tây tứ, sao du niên của tám phương. Chỉ an theo sách, không chấm nhà.
- `rust/crates/khk-web/src/ghep/han_viet.rs`: Đọc tên thần sát, quan hệ can chi (chữ Hán) ra âm Hán Việt, như `han_viet.py`.
- `rust/crates/khk-web/src/ghep/hom_nay.rs`: "Hôm nay theo KHK" (`GET /api/hom-nay`), như `hom_nay.py`: can chi, tiết khí, bàn Kỳ Môn và quẻ Mai Hoa của canh giờ hiện tại. Không có dữ liệu cá nhân. Kết quả giữ theo canh giờ; có thể đọc từ tệp tính sẵn (`KHK_HOM_NAY_FILE`) nếu đúng canh giờ.
- `rust/crates/khk-web/src/ghep/hop_tuoi.rs`: Xem hợp tuổi hai người (`POST /phan/hop-tuoi`): cưới hỏi hoặc làm ăn. Mỗi cách xem ghi riêng kết quả và câu sách, không cộng điểm vì không sách nào cộng.
- `rust/crates/khk-web/src/ghep/lich_ngay.rs`: Lịch một ngày cho thẻ "Lịch" (`GET /api/lich-ngay`), như `lich_ngay.py`: âm lịch, can chi, hoàng đạo hay hắc đạo, trực, việc nên làm và kiêng theo Trạch Nhật, hướng Hỷ thần, Tài thần, Phúc thần. Không có dữ liệu cá nhân; kết quả giữ theo ngày (giờ Việt Nam).
- `rust/crates/khk-web/src/ghep/lich_thang.rs`: Lịch vạn niên dạng lịch tháng (`POST /api/lich-thang`), như `lich_thang.py`: mỗi ngày có dương lịch, âm lịch, can chi, nạp âm, tiết khí, trực, thần hoàng đạo hay hắc đạo của ngày, tuổi xung, sao trực ngày và ngày kỵ dân gian. Không tự đặt quy tắc: gom từ Trạch Nhật, `khk-lich`, `khk-bat-tu`.
- `rust/crates/khk-web/src/ghep/luc_hao.rs`: Phần xét sâu của Lục Hào (`POST /phan/luc-hao`) và 14 quẻ trong sách (`POST /phan/que-mau`).
- `rust/crates/khk-web/src/ghep/luc_nham.rs`: Hỏi một việc bằng Đại Lục Nhâm (`POST /phan/luc-nham`): lập bàn theo giờ hỏi rồi soạn sáu bước đọc.
- `rust/crates/khk-web/src/ghep/mod.rs`: Các API ghép nhiều môn của `server.py` (`COMPOSITE`): xem-ngay, lich-thang, bat-trach, xuat-md, van-khan, phong-thuy; cùng hai thẻ không cần mã `GET /api/hom-nay`, `GET /api/lich-ngay`.
- `rust/crates/khk-web/src/ghep/py.rs`: Vài hàm có sẵn của Python mà các API ghép dùng: `str()`, `date.fromisoformat`, `bool()`, `format(x, "g")`.
- `rust/crates/khk-web/src/ghep/xem_ngay.rs`: Xem ngày theo việc (`POST /api/xem-ngay`), như `xem_ngay.py`: ghép Trạch Nhật với tuổi người làm việc theo vai, gắn thang điểm hiển thị và lớp tục lệ Việt (Kim Lâu, Hoang Ốc, Tam Tai, Tam Nương, Nguyệt Kỵ) tách riêng. Chọn ngày, thần sát, giờ lấy hoàn toàn từ Trạch Nhật.
- `rust/crates/khk-web/src/ghep/xuat_md.rs`: Xuất kết quả thành một tệp Markdown (`POST /api/xuat-md`), như `xuat_md.py`: gọi đúng các môn đã có (Tử Vi, Bát Tự, Hướng nhà, Sổ vận mệnh, Mai Hoa) rồi trình bày lại. Bảng Markdown thường, quẻ vẽ bằng ký tự, Mermaid chỉ là phần thêm.
- `rust/crates/khk-web/src/ket_noi.rs`: Nhận kết nối: trần số kết nối mở cùng lúc (quá trần thì đóng ngay, như `Server.process_request` của `server.py`) và thời gian chờ đọc / ghi socket (`KHK_IO_TIMEOUT_S`, chống slowloris).
- `rust/crates/khk-web/src/lib.rs`: Máy chủ `khk-web`: cùng API và trang tĩnh với `server.py` + `khk_api.py`, nhưng tính ngay trong tiến trình bằng các crate Rust (qua `khk_cli::chay_mon`) thay vì chạy CLI Python. Các API ghép (`xem-ngay`, `lich-thang`, `bat-trach`, `xuat-md`, `van-khan`, `phong-thuy`), thẻ "Hôm nay" và lịch ngày ở module `ghep`, port từ các tệp cùng tên trong `web/`.
- `rust/crates/khk-web/src/main.rs`: `khk-web`: máy chủ web + API của KHK (thay `server.py`).
- `rust/crates/khk-web/src/phong_ve.rs`: Các lớp phòng vệ của `server.py`: khóa khi dò mã (`Throttle`, `GlobalThrottle`), giới hạn tần suất (`RateLimit`) và khóa đếm theo IP (`ip_key`). Thời gian là giây đơn điệu.
- `rust/crates/khk-web/src/so.rs`: "Sổ của tôi": dữ liệu mỗi người lưu theo tài khoản, mỗi người một tệp JSON trong thư mục trạng thái của dịch vụ. Tên tệp là SHA-256 của mã tài khoản (`sub`); tệp không có email hay tên trong tài khoản.
- `rust/crates/khk-web/src/tai_san.rs`: Tài sản của giao diện mới (`web/giao-dien`), nhúng lúc build với tên băm (`build.rs`), phục vụ dưới `/a/<tên>.<10 hex>.<đuôi>`: chọn bản brotli, gzip hay bản gốc theo `Accept-Encoding`, giữ một năm (`immutable`), `Vary: Accept-Encoding`, `ETag` theo nội dung và mã hóa.
- `rust/crates/khk-web/src/tinh.rs`: Tệp tĩnh từ `web/static` (favicon, `/assets/*`): kiểu nội dung như `mimetypes` của Python, `ETag` theo SHA-256 nội dung, `If-None-Match` theo RFC 9110.
- `rust/crates/khk-web/src/xu_ly/giao_dien/hop_nhac.rs`: Hai trang Hợp tuổi và Nhắc ngày: `POST /phan/hop-tuoi`, `POST /phan/nhac-ngay` (xem trước) và `POST /phan/nhac-ngay-tep` (tệp `.ics`). Ngày sinh và tên chỉ nằm trong thân yêu cầu.
- `rust/crates/khk-web/src/xu_ly/giao_dien/khoa_hoc.rs`: Trang Khoa học và hai đoạn của phần Thử mù lá số: `POST /phan/thu-mu` ra đề, `POST /phan/thu-mu-cham` chấm.
- `rust/crates/khk-web/src/xu_ly/giao_dien/la_so.rs`: Đoạn của trang Lá số: `POST /phan/la-so` (Tử Vi, Bát Tự, chỗ tải Sổ, thanh xuất Markdown) và `POST /phan/so` (Sổ vận mệnh). Tính như `submitLaSo` của bản cũ: Tử Vi trước (đổi ngày âm sang ngày dương), rồi Bát Tự với ngày giờ sinh thật theo dương lịch; cùng `run_mon` với `/api/tu-vi`, `/api/bat-tu`, `/api/van-menh?format=md`.
- `rust/crates/khk-web/src/xu_ly/giao_dien/ngay_lich.rs`: Ba trang R4c của giao diện mới: Chọn ngày, Lịch, Văn khấn.
- `rust/crates/khk-web/src/xu_ly/giao_dien/phong_thuy.rs`: Màn Phong thủy của giao diện mới: danh mục tĩnh cho `GET /phong-thuy`, phép tính của `POST /phan/phong-thuy` , `POST /phan/phong-thuy-thuoc` và `POST /phan/phong-thuy-bep`. Gọi đúng các hàm mà `POST /api/phong-thuy` và `POST /api/bat-trach` gọi (cùng thân yêu cầu như bản cũ gửi), rồi đưa kết quả cho `khk_giao_dien::phong_thuy` dựng HTML.
- `rust/crates/khk-web/src/xu_ly/giao_dien/tra_cuu.rs`: Bảy trang tra cứu của giao diện mới: Từ điển, Hỏi một việc, Mộng và điềm, Khuôn mặt, Khoa học (đoạn của phần Thử mù ở `khoa_hoc.rs`), Công cụ khác, Về `QMystic`.
- `rust/crates/khk-web/src/xu_ly/giao_dien.rs`: Các trang: dựng ở máy chủ bằng `khk-giao-dien`, tài sản băm tên ở `/a/*`, đoạn HTML ở `POST /phan/<ten>`.
- `rust/crates/khk-web/src/xu_ly/hom_nay_cua_toi.rs`: Hôm nay của tôi: trang `/hom-nay-cua-toi` (giống nhau với mọi người xem) và phần riêng `GET /api/hom-nay-cua-toi` của người đang đăng nhập. Chỉ có khi máy chủ khai báo đăng nhập.
- `rust/crates/khk-web/src/xu_ly/so_cua_toi.rs`: `/api/so-cua-toi`: đọc và sửa sổ của người đang đăng nhập (xem [`crate::so`]). Chỉ có khi máy chủ khai báo đăng nhập.
- `rust/crates/khk-web/src/xu_ly/tim_kiem.rs`: Công cụ tìm kiếm: trang nào được đưa vào kết quả tìm kiếm, địa chỉ chuẩn, `/robots.txt`, `/sitemap.xml`.
- `rust/crates/khk-web/src/xu_ly.rs`: Xử lý một yêu cầu HTTP như `Handler` của `server.py`: định tuyến theo đường dẫn thô (không giải mã `%`), mã truy cập, giới hạn tần suất, CORS, header bảo mật, tệp tĩnh và API tính. Các trang ở mô-đun con [`giao_dien`].
