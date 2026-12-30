# KHK web và API

`khk-web` (crate `rust/crates/khk-web`) là một tệp chạy, không cần cài thêm gì:

- **Trang web** dựng sẵn ở máy chủ (crate `khk-giao-dien`), JavaScript chỉ lo phần tương tác. Đặc tả giao diện, ngân sách dung lượng và cách làm từng màn: [`docs/rust/GIAO_DIEN.md`](../docs/rust/GIAO_DIEN.md).
- **API JSON** cho mọi môn, cùng kết quả với lệnh `khk`.

Trong thư mục này:

| Thư mục | Nội dung |
|---|---|
| `giao-dien/` | CSS, JavaScript và dữ liệu tra nghĩa của trang, nhúng vào `khk-web` lúc build. `giao-dien/du-lieu/` do `khk-cong-cu -- sinh` ghi, trừ `tim-loi-thuong.json` viết tay |
| `static/` | Icon trang và `assets/` (phông Inter, logo, icon dùng chung với dashboard) |
| `tests/` | Câu thử cho ô tìm của Từ điển: `node web/tests/tu_dien_tim.cjs` |

## Chạy trên máy

```bash
cd rust && cargo run --release -p khk-web   # mở http://127.0.0.1:8787
```

Mặc định chỉ nghe ở `127.0.0.1` (chỉ máy này). Máy chủ không ghi đĩa và không log ngày sinh, câu hỏi hay nhật ký (kết quả tính chỉ nằm trong bộ đệm RAM tối đa 10 phút, xem `KHK_RESULT_CACHE`); log chỉ có phương thức, đường dẫn, mã trạng thái và thời gian. Cài trên máy chủ: [`docs/rust/PHAT_HANH.md`](../docs/rust/PHAT_HANH.md).

## Cấu hình (biến môi trường)

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `KHK_HOST` | `127.0.0.1` | Địa chỉ lắng nghe. Đặt `0.0.0.0` để máy khác trong mạng truy cập. |
| `KHK_PORT` | `8787` | Cổng. |
| `KHK_TOKEN` | (trống) | Mã truy cập. Khi đặt, mọi `/api/*` trừ `/api/health` cần `Authorization: Bearer <mã>` hoặc `?token=<mã>`. Web hỏi mã một lần và nhớ trong trình duyệt. |
| `KHK_ALLOW_NO_TOKEN` | (trống) | Máy chủ **từ chối khởi động** nếu `KHK_HOST` mở ra mạng mà chưa có `KHK_TOKEN`. Đặt `1` chỉ khi phía trước đã có lớp bảo vệ khác (Tailscale, Cloudflare Access…). |
| `KHK_CORS_ORIGINS` | (trống) | Origin được phép gọi API trực tiếp từ JavaScript trang khác, phân tách dấu phẩy. Không đặt thì lấy `QHOME_URL_DASHBOARD` nếu có; đặt rỗng là không cho origin nào. |
| `KHK_FRAME_ANCESTORS` | `'self'` | Trang nào được nhúng web bằng iframe, vd `https://nha.vn https://*.nha.vn`. |
| `KHK_MAX_CONCURRENCY` | `4` | Số phép tính chạy cùng lúc. |
| `KHK_TIMEOUT_S` | `30` | Giới hạn thời gian mỗi phép tính. |
| `KHK_BASE_PATH` | (trống) | Chạy sau reverse proxy dưới đường dẫn con, vd `/khk`. Proxy cắt hay giữ tiền tố đều được; `/khk` tự chuyển về `/khk/`. |
| `KHK_AUTH_MAX_FAILS` | `5` | Số lần nhập sai mã trong một cửa sổ trước khi IP đó bị khóa. |
| `KHK_AUTH_LOCK_S` | `900` | Thời gian khóa (giây), cũng là độ dài cửa sổ đếm. Trong lúc khóa, mã đúng cũng bị từ chối (`429`). |
| `KHK_AUTH_GLOBAL_MAX_FAILS` | `30` | Tổng số lần sai mã của mọi IP cộng lại trong một cửa sổ trước khi khóa chung. Khi khóa chung, chỉ IP đã từng nhập đúng mới vào được. |
| `KHK_TRUST_PROXY` | (trống) | Đặt `1` khi chạy sau reverse proxy của mình (NPM…), để khóa theo IP thật trong `X-Forwarded-For`. Không bật khi không có proxy, vì header này giả được. |
| `KHK_CLIENT_IP_HEADER` | (trống) | Header chứa IP thật do proxy đặt (ví dụ `CF-Connecting-IP` khi qua Cloudflare). Cần `KHK_TRUST_PROXY=1`. |
| `KHK_RATE_PER_MIN` | `240` | Số yêu cầu tối đa mỗi IP mỗi phút (mọi đường dẫn). |
| `KHK_COMPUTE_PER_MIN` | `30` | Số phép tính (`POST /api/*`) tối đa mỗi IP mỗi phút. IPv6 đếm theo dải /64. |
| `KHK_COMPUTE_GLOBAL_PER_MIN` | `120` | Số phép tính tối đa mỗi phút của cả máy (mọi IP cộng lại); quá thì trả `503 BUSY`. Chặn kiểu dội từ nhiều IP khi trang mở công khai. |
| `KHK_RESULT_CACHE` | `256` | Số kết quả giữ trong bộ đệm RAM (không ghi đĩa); yêu cầu lặp lại trả ngay, không tính lại, không tốn suất. `0` = tắt. Tổng cỡ giữ tối đa 16 MB, vượt thì bỏ kết quả cũ nhất. Sổ vận mệnh và xuất `.md` không đi qua bộ đệm. |
| `KHK_RESULT_CACHE_S` | `600` | Thời gian giữ mỗi kết quả trong bộ đệm (giây). |
| `KHK_MAX_CONNECTIONS` | `64` | Số kết nối mở cùng lúc tối đa; quá thì đóng ngay kết nối mới. |
| `KHK_IO_TIMEOUT_S` | `15` | Thời gian chờ đọc/ghi socket (giây), chống giữ kết nối kiểu slowloris. |
| `KHK_HOM_NAY_FILE` | (trống) | File JSON tính sẵn của `/api/hom-nay`. Đúng canh giờ thì đọc file, sai hoặc hỏng thì tự tính. |
| `KHK_SITE_URL` | (trống) | Địa chỉ công khai của trang, dùng cho header `Link: …; rel="canonical"`, `robots.txt`, `sitemap.xml` và thẻ chia sẻ liên kết. Có địa chỉ và không đặt `KHK_TOKEN` thì công cụ tìm kiếm được đưa trang vào kết quả. Không đặt thì lấy `QHOME_URL_KHK`. |
| `QID_CLIENT_ID`, `QID_CLIENT_SECRET`, `QID_REDIRECT_URL` | (trống) | Đăng nhập chung của QHome. Không có `QID_CLIENT_ID` thì trang không có đăng nhập. Có mà thiếu hai biến kia, hoặc `KHK_BASE_PATH` khác trống, thì máy chủ dừng lúc khởi động. Tùy chọn: `QID_IDP_HINT`, `QID_ISSUER`. |
| `KHK_STATE_DIR` | `STATE_DIRECTORY` của systemd | Thư mục lưu Sổ của tôi và bảy bản sao hằng ngày. Bắt buộc khi có đăng nhập. |
| `KHK_LOGIN_BUTTON` | (trống) | `1`: khách thấy nút Đăng nhập. Để trống thì chỉ người đã đăng nhập thấy nút tài khoản; vào bằng `/auth/login`. |
| `KHK_STATIC_DIR` | (trống) | Chỉ khi phát triển: đọc `web/static` từ thư mục này thay cho bản nhúng. |

## API

| Phương thức | Đường dẫn | Mô tả |
|---|---|---|
| GET | `/healthz` | `200` khi sẵn sàng; dành cho proxy và giám sát, không ghi log. |
| GET | `/api/health` | Trạng thái, phiên bản, có cần mã hay không. |
| GET | `/api/mon` | Danh sách môn, mô tả, ví dụ đầu vào. |
| POST | `/api/<môn>` | Thân là JSON đầu vào của lệnh `khk <môn>` (xem `SKILL.md` từng skill). |
| POST | `/api/<môn>?format=text` | Bản văn bản dựng sẵn (Lục Hào, Mai Hoa, Trạch Nhật). |
| POST | `/api/van-menh?format=md` | Sổ vận mệnh dạng Markdown. |
| GET | `/api/trach-nhat/actions` | 93 việc của Trạch Nhật (Hán → Việt). |
| POST | `/api/xem-ngay` | Chọn ngày dạng lịch: `{action, start_date, end_date, people:[{role, name, birth_date}], site?}` (tối đa 400 ngày, 6 người). Trả mọi ngày kèm điểm 0–10, mức, thần sát nghi/kỵ (âm Hán Việt), giờ, giờ hoàng đạo, xung hợp tuổi theo vai, và lớp tục lệ Việt tách riêng. |
| GET | `/api/xem-ngay/roles` | Bảng vai người theo từng việc (`roles`, `default`, `max_people`) để dựng form. |
| POST | `/api/lich-thang` | Lịch vạn niên một tháng: `{year, month}` (1901–2100). Mỗi ngày có âm lịch, can chi ngày/tháng/năm, nạp âm, tiết khí, trực, thần hoàng đạo hay hắc đạo của ngày, tuổi xung, ngày kỵ dân gian, thần sát trong ngày; kèm bảng giờ hoàng đạo theo chi ngày. Không có dữ liệu cá nhân, không chọn ngày cho việc nào. |
| POST | `/api/bat-trach` | Bát Trạch: `{year, gender, year_ganzhi_lichun?}` (năm sinh âm lịch 1864–2100). Trả cung mệnh (phúc nguyên), Đông tứ hay Tây tứ mệnh, sao du niên của tám phương theo 陽宅十書. Không chấm nhà. |
| POST | `/api/xuat-md` | Xuất Markdown: `{kind: "la-so" \| "mai-hoa", input: {…}, mermaid?: true}`; `input` giống dữ liệu gửi cho môn tương ứng. Trả `{filename, text}`. Không tính lại gì, máy chủ không lưu. |
| GET | `/api/hom-nay` | Thiên tượng canh giờ hiện tại: tứ trụ (năm đổi ở Lập Xuân), ngày âm lịch kèm tên năm âm lịch (`lunar`, năm đổi ở Tết), tiết khí, Kỳ Môn, quẻ Mai Hoa theo giờ. Tháng nhuận không lập được quẻ (sách không nói số tháng): `mai_hoa` là `null`, lý do ở `mai_hoa_note`, các phần khác vẫn đủ. **Công khai, không cần mã** (không chứa dữ liệu riêng). |
| GET | `/api/lich-ngay` | Lịch của hôm nay (giờ Việt Nam) cho thẻ Lịch của dashboard: âm lịch, can chi, nạp âm, trực, thần hoàng đạo hay hắc đạo, việc nên làm và kiêng, hướng Hỷ thần, Tài thần, Phúc thần, ngày mai hoàng đạo hay hắc đạo. **Công khai, không cần mã.** `Cache-Control: public` tối đa 5 phút (không quá nửa đêm), có `ETag`. |

`POST /api/phong-thuy` và `POST /api/van-khan` nhận cùng JSON với `khk phong-thuy`, `khk van-khan` (`du-lieu/tri-thuc/phong_thuy/README.md`, `van_khan/README.md`).

Môn: `tu-vi`, `bat-tu`, `lich`, `luc-hao`, `mai-hoa`, `trach-nhat`, `tam-thuc`, `van-menh`.

CSS, JavaScript và dữ liệu tra nghĩa của trang nằm ở `/a/<tên>.<mã băm>.<đuôi>`, nén sẵn gzip và brotli, `Cache-Control: immutable`. Tệp ở `/assets/` (dùng chung với dashboard) trả `Cache-Control: public, max-age=31536000, immutable` và `Access-Control-Allow-Origin: *`.

Mã trạng thái: `200` tính xong; `422` thiếu hoặc mâu thuẫn dữ kiện, thân trả `error` và `ask_user` (câu cần hỏi lại người dùng, như lệnh `khk`, ví dụ sinh 23 giờ phải chọn tính sang ngày sau hay giữ ngày cũ); `400` JSON sai; `401` thiếu mã; `404` không có môn; `413` quá 64 KB; `415` sai Content-Type; `503` bận; `504` quá thời gian.

```bash
curl -s http://127.0.0.1:8787/api/tu-vi -H 'Content-Type: application/json' \
  -d '{"calendar_type":"solar","birth_time":"1990-05-15 14:30","gender":"nam","query_year":2026}'
```

## Lịch của ngày cho dashboard và tệp dùng chung

`GET /api/lich-ngay` trả lịch của ngày hôm nay theo giờ Việt Nam; mô-đun không đặt quy tắc chọn ngày mới:

- Âm lịch, can chi, nạp âm, trực, thần hoàng đạo hay hắc đạo, ngày kỵ dân gian, `alt` của ngày giao tiết: lấy nguyên một dòng của Lịch vạn niên.
- `hop`, `ky`: `khk-trach-nhat` chạy cho 26 việc thường ngày, theo thứ tự hiện trên thẻ. Hợp là việc chỉ có nghi khớp (`YI`), Kỵ là việc chỉ có kỵ khớp (`JI`); việc vừa nghi vừa kỵ (`BOTH`) không xếp vào bên nào. Máy chủ nhớ theo tháng và theo ngày. Phần này lỗi thì `hop`, `ky` là `null`, có cảnh báo `YIJI_UNAVAILABLE`, phần lịch vẫn trả.
- `huong`: Hỷ thần theo Hiệp Kỷ quyển 7 (喜神) và Ngọc Hạp Ký (喜神方位歌), hai sách chép như nhau; Tài thần, Phúc thần theo Ngọc Hạp Ký (財神方位歌, 福神方位歌), Hiệp Kỷ không chép nên ghi `FOLK_CUSTOM`.
- `truc.nghia`, `truc.tot`: lời 考原 ở Hiệp Kỷ quyển 4; `y_nghia`: lời 神樞經 ở Hiệp Kỷ quyển 7.
- Nguyên văn các câu trích ở `ruleset` của kết quả.

`web/static/assets/` chứa tệp dùng chung với dashboard qhome.cloud, URL công khai dưới `/assets/`. Đổi đường dẫn hay định dạng ở đây hoặc ở `/api/lich-ngay` phải báo bên dashboard trước.

| Thư mục | Tệp | Nguồn |
|---|---|---|
| `fonts/` | `inter-core.woff2`, `inter-rest.woff2`, `InterVariable.woff2`, `OFL-Inter.txt` | Inter 4.1 (SIL OFL 1.1), hai tệp tách từ `qhome-homepage/images/fonts` |
| `brand/` | `favicon-180.png`, `pwa-192.png`, `pwa-512.png`, `pwa-maskable-512.png`, `qn-dock-96.png`, `qn-dock-on-light-96.png`, `qn-home.svg`, `qn-home-on-light.svg` | logo QN, `qhome-homepage/images/brand` |
| `icons/` | `bitwarden.svg`, `chung-khoan.svg`, `immich.svg` | icon thẻ dashboard, `qhome-homepage/images/icons` |

Sửa tệp ở repo `qhome-homepage` thì chép lại vào đây và đổi tham số `?v=` ở phía dashboard. Test của `khk-web` giữ kiểu nội dung, header cache và CORS.

## Phòng vệ trước tấn công từ ngoài

Phòng vệ nằm ở nhiều lớp, lớp sau vẫn đứng được khi lớp trước hỏng:

| Lớp | Chặn gì | Ở đâu |
|---|---|---|
| 1. Cloudflare (proxy cam) | DDoS, bot quét, IP xấu; luật WAF có sẵn; luật giới hạn tần suất cho `/api/*` | Bảng điều khiển Cloudflare (cần chủ nhà duyệt) |
| 2. Reverse proxy | Ép HTTPS; `khk-web` chỉ nghe `127.0.0.1`, chỉ proxy cùng máy gọi được | Cấu hình proxy (cần chủ nhà duyệt) |
| 3. Máy chủ KHK | Dò mã theo IP (5 lần/15 phút) và dò mã phân tán (30 lần sai chung thì khóa chung, chỉ IP đã từng vào đúng mới qua); giới hạn tần suất mỗi IP, IPv6 theo dải /64 (240 yêu cầu, 30 phép tính mỗi phút); trần chung 120 phép tính mỗi phút cho cả máy; bộ đệm kết quả; trần 64 kết nối và 4 phép tính cùng lúc; ngắt kết nối treo sau 15 giây; giới hạn kích thước dữ liệu; không tin mục đầu `X-Forwarded-For`; header CSP chặt, `noindex`, `Permissions-Policy`, HSTS khi qua HTTPS | `khk-web`, biến môi trường ở mục Cấu hình |
| 4. Hệ điều hành | Người dùng riêng không quyền, chỉ đọc mã nguồn, không leo quyền, trần RAM/CPU/luồng | `release/khk-web.service` |
| 5. Giám sát | Dòng log `SECURITY AUTH_FAIL / AUTH_LOCK / AUTH_GLOBAL_LOCK / RATE_LIMIT ip=…` | `journalctl -u khk-web`; có thể cho fail2ban đọc |

Trang đang mở công khai: đặt `KHK_ALLOW_NO_TOKEN=1` và không đặt `KHK_TOKEN`, khi đó lớp 3 còn giới hạn tần suất, trần chung và bộ đệm. Muốn dùng mã thì đặt `KHK_TOKEN` trong file cấu hình lúc chạy (`release/khk.env.example`), không ghi vào Git; trang hỏi mã một lần. Sau reverse proxy phải bật `KHK_TRUST_PROXY=1`, nếu không mọi người dùng chung IP của proxy. Chỉ đặt `KHK_CLIENT_IP_HEADER=CF-Connecting-IP` khi mọi đường vào đều qua Cloudflare, vì người trong mạng tự ghi được header đó.

## Kiểm tra

`cargo test -p khk-web --features test-hooks` (chạy trong `rust/`): bộ mẫu API đã khớp bản Python, từng màn của trang, ngân sách dung lượng, mã lỗi, mã truy cập, CORS, trần kết nối.
