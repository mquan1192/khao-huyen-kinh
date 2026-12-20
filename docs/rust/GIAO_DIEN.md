# QMystic: giao diện mới trên máy chủ Rust (chặng R4)

Tài liệu này là đặc tả chặng R4 của `docs/rust/KE_HOACH.md`. Ngày 20/12/2026 anh Quân chọn hướng giao diện: "C đẹp / Nhưng cho thêm thiên văn, chòm sao như A". Bản mẫu chốt là bản D trong `/mnt/project-files/khk-rust/mockup/d/` (kính lỏng của bản C dưới trời sao của bản A). Mọi màn của giao diện mới bám theo bản D về màu, chữ, khoảng cách, kính và hiệu ứng.

## 1. Mục tiêu và phạm vi

- Thay toàn bộ giao diện `web/static` (khoảng 8.700 dòng JavaScript và CSS dựng trang ở trình duyệt) bằng trang dựng sẵn ở `khk-web`. JavaScript chỉ lo phần tương tác.
- Giữ đủ chức năng của bản hiện tại. Không bỏ môn nào, không đổi kết quả tính. Lời giải, chú giải ⓘ, giải nghĩa chữ Hán, hướng dẫn đọc giữ nguyên nội dung, chỉ đổi cách trình bày.
- Giữ nguyên mọi đường dẫn `/api/*` (qdash và dashboard qhome đang gọi `/api/lich-ngay`, `/api/hom-nay`).
- Ngoài phạm vi: đổi kết quả các môn, thêm môn mới, deploy.

## 2. Bố cục năm mục

Thanh dưới (dock kính lỏng, giọt kính trượt theo mục đang mở) có năm mục. Màn rộng từ 900 px vẫn dùng dock ở đáy như bản D.

| Mục | Đường dẫn | Nội dung |
|---|---|---|
| Hôm nay | `/` | Ngày dương, âm lịch, can chi; vòng 12 giờ (giờ hoàng đạo, xoay bằng tay); tứ trụ; tiết khí; quẻ giờ (Mai Hoa theo giờ); Kỳ Môn giờ; sắp tới (rằm, mùng một, tiết); văn khấn hợp ngày; lối vào "Hỏi một việc" |
| Lá số | `/la-so` | Tử Vi, Bát Tự, Sổ vận mệnh (ba nút trên đầu như bản D), hướng dẫn đọc theo thứ tự, xuất Markdown |
| Chọn ngày | `/chon-ngay` | Chọn ngày theo việc và vai người; lịch tháng và lịch năm có điểm, chú giải, nhị thập bát tú, tuổi xung; văn khấn (20 lễ) |
| Nhà cửa | `/nha-cua` | Toàn bộ phong thủy hiện có: tọa hướng, Bát Trạch, Huyền Không, vận, thủy pháp, Thước Lỗ Ban, trấn mạch, cải tạo, chung cư |
| Tra cứu | `/tra-cuu` | Từ điển, chữ Hán, công cụ khác (Lục Hào, Mai Hoa, Tam Thức, thẻ cổ thư và các môn trong `/api/mon`), nguồn sách, Về QMystic, cách dùng |

"Hỏi một việc" (`/hoi`) gieo quẻ Mai Hoa hoặc Lục Hào cho một câu hỏi; mở từ Hôm nay và từ Tra cứu.

## 3. Kiến trúc

### 3.1. Dựng trang ở máy chủ

- Trang không chứa dữ liệu cá nhân dựng bằng GET: Hôm nay, lịch, từ điển, nguồn sách, Về QMystic, các biểu mẫu nhập.
- Kết quả có dữ liệu cá nhân (ngày giờ sinh, tuổi, hướng nhà) đi bằng POST tới `/phan/<ten>` và trả về một đoạn HTML. JavaScript gửi biểu mẫu bằng `fetch` rồi chèn đoạn đó vào trang. Không có JavaScript thì biểu mẫu POST thẳng và máy chủ trả cả trang. Ngày sinh không nằm trong URL, không vào lịch sử trình duyệt, không vào log.
- `/phan/*` đi qua cùng các lớp phòng vệ với `/api/*`: mã 6 số khi bật, giới hạn theo IP và trần chung, giới hạn thân yêu cầu, thời gian chờ, bộ đệm kết quả. Phép tính gọi thẳng hàm Rust của các crate môn (như `khk-web` đang làm cho `/api/*`), không gọi tiến trình con.
- Mã dựng HTML nằm trong crate mới `rust/crates/khk-giao-dien` (thư viện thuần, không phụ thuộc axum): nhận dữ liệu đã tính (`serde_json::Value` hoặc kiểu của các crate môn), trả `String`. `khk-web` chỉ định tuyến và gọi crate này.
- Viết HTML bằng một bộ dựng nhỏ tự viết trong `khk-giao-dien` (thoát `& < > " '` mặc định, chèn HTML thô phải gọi tên riêng). Không thêm thư viện mẫu trang.

### 3.2. Tài sản (CSS, JS, dữ liệu tra cứu)

- Nguồn ở thư mục mới `web/giao-dien/`. Không sửa `web/static` trong chặng R4; thư mục đó bị gỡ ở R5.
- `build.rs` của `khk-web` nhúng `web/giao-dien`, đặt tên kèm 10 ký tự hex đầu của SHA-256 (`/a/qm.3f9c0a1b2d.css`), nén sẵn gzip (flate2) và brotli (crate `brotli` 9.1.6, đã có trong danh sách thư viện của qdash). Trả theo `Accept-Encoding`, `Cache-Control: public, max-age=31536000, immutable`, `Vary: Accept-Encoding`.
- Dữ liệu từ điển (`web/static/glossary-data.js`) và chữ Hán (`web/static/han.js`) chuyển thành JSON trong `web/giao-dien/du-lieu/` bằng một script sinh có `--check` (đặt ở `rust/tools/`, chạy trong CI). Trang tải JSON này khi người dùng chạm thuật ngữ đầu tiên, không tải lúc mở trang.
- Không phông web: dùng phông hệ thống như bản D (chữ Hán dùng phông Serif CJK của máy).

### 3.3. Bật giao diện mới

Biến `KHK_GIAO_DIEN=moi|cu`. Trong chặng R4 mặc định là `cu` (giao diện `web/static`, để `rust/tools/golden_web.py` vẫn so khớp với `web/server.py`). Khi xong R4 và qua rà soát, đổi mặc định sang `moi`. Ở chế độ `moi`, đường dẫn tệp cũ (`/index.html`, `/app.js`...) trả 404, `/api/*` giữ nguyên. `KHK_BASE_PATH` (ví dụ `/khk/`) áp dụng cho mọi liên kết trong trang mới: liên kết trong HTML viết tương đối với tiền tố, không viết cứng `/`.

### 3.4. Bảo mật

- CSP như hiện tại: `script-src 'self'`, `style-src 'self'`, không mã nội tuyến, không `style=""` trong HTML (đặt biến CSS qua JS hoặc lớp). `form-action 'self'`.
- Mọi chữ do người dùng nhập được thoát khi in ra. Có test cho thoát HTML.
- Không lưu ngày sinh ở máy chủ; trình duyệt nhớ ở `localStorage` như bản hiện tại (người dùng xóa được).

## 4. Hệ thiết kế (theo bản D)

- Biến màu, bo góc, bóng, khoảng cách lấy từ `mockup/d/d.css` (`:root` sáng, `:root[data-mode=dark]` tối). Khoảng cách 8 đến 12 / 18 / 24 / 40 px, giữ khoảng thở giữa các mục.
- Kính: tối đa 3 lớp kính trên một màn (dock và tấm chính của màn, như `lg.js`). Ô dữ liệu là lớp màu trong, không làm mờ nền. Khúc xạ ở mép chỉ bật trên Chromium; trình duyệt khác giữ kính mờ.
- Trời sao (`sky.js`): canvas cố định dưới cực quang; chạm vào khoảng trời trống thì Bắc Đẩu hoặc Nam Đẩu sáng rồi tắt; chỉ vẽ khung hình khi đang có hiệu ứng, xong là dừng.
- Lá số Tử Vi: chạm cung thì tam phương tứ chính nối như chòm sao (`.ls-lines`).
- Giao diện Sáng, Tối, Tự động là ba nút riêng; cỡ chữ Nhỏ, Vừa, Lớn là ba nút riêng (gu anh ngày 27/11/2026). `boot.js` đặt giao diện trước khi vẽ để không nháy màu.
- Chữ có gạch chấm mở giải nghĩa khi chạm (popover). Chữ Hán chạm để xem âm Hán Việt và nghĩa.
- Giảm chuyển động (`prefers-reduced-motion`), giảm trong suốt, tương phản cao, `forced-colors` đều có nhánh riêng như bản D.
- Chữ trên giao diện ngắn, không lời thừa; theo `writing-style-check` và `references/style-guide-vi.md`.

## 5. Ngân sách và cách đo

| Hạng mục | Ngưỡng |
|---|---|
| JavaScript tải lúc mở một trang (gzip) | ≤ 60 KB |
| CSS tải lúc mở một trang (gzip) | ≤ 40 KB |
| HTML một trang (gzip) | ≤ 60 KB |
| Lớp kính trên một màn | ≤ 3 |
| Hiệu ứng lặp vô hạn khi không chạm | 0 |
| LCP, 4G mô phỏng, 390 px | < 1 giây |
| Tương phản chữ (WCAG 2.2 AA) | ≥ 4,5:1 chữ thường, ≥ 3:1 chữ lớn |

- `rust/tools/ngan_sach.py`: đo kích thước gzip theo từng trang, đếm lớp kính, báo vượt ngưỡng (mã thoát 1).
- `rust/tools/chup_giao_dien.js` (Playwright có sẵn trong container): chụp mọi màn ở 390 và 1440 px, sáng và tối, ghi lỗi console. Ảnh không commit; ảnh đưa vào báo cáo PR.

## 6. Kiểm

- `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (test dựng HTML: thoát chữ, đủ các mục, liên kết theo `KHK_BASE_PATH`, CSP không có nội tuyến).
- `golden.py` 16 khóa và `golden_web.py` 7 hồ sơ vẫn đạt ở `KHK_GIAO_DIEN=cu`.
- Kiểm nội dung: với cùng đầu vào, các trường chính trên trang mới (sao từng cung, tứ trụ, điểm ngày, sơn hướng, phi tinh...) khớp JSON của `/api/<mon>`. Mỗi màn có test so vài ca.
- `ngan_sach.py` đạt; ảnh chụp 390 và 1440, sáng và tối, không lỗi console.
- Bốn bước kiểm của README.

## 7. Chia việc

| PR | Nội dung |
|---|---|
| R4a | Nền: crate `khk-giao-dien` (bộ dựng HTML, khung trang, dock, trời sao), tài sản băm tên và nén sẵn, `KHK_GIAO_DIEN`, `/phan/*`, công cụ đo và chụp; màn Hôm nay đầy đủ; bốn màn còn lại để khung |
| R4b | Lá số: Tử Vi, Bát Tự, Sổ vận mệnh, hướng dẫn đọc, xuất Markdown |
| R4c | Chọn ngày: theo việc, lịch tháng và năm, văn khấn |
| R4d | Nhà cửa: phong thủy |
| R4e | Tra cứu và Hỏi một việc: từ điển, chữ Hán, công cụ khác, nguồn sách, Về QMystic |
| R4f | Rà soát độc lập (ngữ cảnh mới), sửa, đổi mặc định sang `moi` |

R4b đến R4e chạy song song sau khi R4a merge. Mỗi PR tự merge khi kiểm đạt (anh chọn ngày 19/12/2026). Deploy một lượt sau R5.
