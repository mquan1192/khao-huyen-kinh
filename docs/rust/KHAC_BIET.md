# Khác biệt có chủ ý giữa bản Rust và bản Python

Bản Rust phải cho cùng kết quả với bản Python trên bộ ca mẫu (`rust/tools/golden.py`). Các khác biệt dưới đây là cố ý, được `golden.py` tính riêng thành "khác biệt đã biết". Thêm mục mới phải ghi lý do và được chủ dự án duyệt.

| # | Trường hợp | Python | Rust | Lý do |
|---|---|---|---|---|
| 1 | JSON có `NaN`, `Infinity`, `-Infinity` | Nhận như số | `INPUT_INVALID` | Không phải JSON chuẩn (RFC 8259); trình duyệt không bao giờ gửi |
| 2 | JSON gốc không phải object (`[]`, `null`, `1`) | Sập (`AttributeError`), mã thoát 1 | `INPUT_INVALID`, mã thoát 2 | Báo lỗi có mã thay vì sập |
| 3 | Lời báo của lỗi `INPUT_INVALID`, và của `INVALID_INPUT` khi JSON hỏng (môn có `schema` như Tam Thức) | Nguyên văn lỗi của thư viện Python | Lời của Rust | Mã lỗi giống nhau; lời chỉ để người đọc |
| 4 | Chữ số không phải ASCII trong ngày giờ (ví dụ `١٩٩٠`) | `strptime` nhận | Từ chối | Không ai nhập; giữ bộ đọc đơn giản |
| 5 | Năm (`year`) lớn quá 38 chữ số | Báo `YEAR_OUT_OF_RANGE` kèm số | `INPUT_INVALID` | Ngoài phạm vi `i128` |
| 6 | Thứ tự khóa khi in JSON | Theo thứ tự trong mã | Theo bảng chữ cái | Người dùng API đọc theo khóa; nội dung giống nhau |
| 7 | Lục Hào, Mai Hoa: số nguyên ngoài khoảng 64 bit trong kết quả (`leap_month_number`, `numbers`, tổng của chúng) | Tính tiếp bằng số nguyên Python | `INPUT_INVALID` | `serde_json` không giữ số nguyên lớn hơn `u64`; không ai gieo quẻ bằng số cỡ này |
| 8 | Lục Hào, Mai Hoa: `question` hay `lines` là object nhiều khóa, in lại bằng `str()` | Theo thứ tự khóa trong JSON | Theo bảng chữ cái | Cùng lý do mục 6 (`serde_json` không giữ thứ tự khóa) |
| 9 | Lục Hào, Mai Hoa: JSON hỏng hoặc `ValueError` thoát khỏi `build()` (`leap_month_number` là chữ không đổi được sang số) | `INVALID_INPUT`, lời của thư viện Python | `INVALID_INPUT`, lời của Rust | Cùng mã và cùng dạng kết quả (`schema`, `ask_user`); lời chỉ để người đọc |
| 10 | JSON hỏng, không đọc được (ví dụ `{`), ở môn mà bản Python trả lỗi có vỏ (`bat-tu`) | `INVALID_INPUT` kèm `schema`, `ask_user: []`, lời của thư viện `json` | `INPUT_INVALID` của `khk` | Lời báo của thư viện `json` Python không chép lại được; mã thoát giống nhau (2). JSON đọc được nhưng không phải object thì Rust trả đúng như Python |
| 11 | Tử Vi (`tu-vi`): JSON đầu vào hỏng (ví dụ `{`, chuỗi rỗng, dấu phẩy thừa) | `INVALID_INPUT`, lời là nguyên văn lỗi của thư viện `json` | `INVALID_INPUT`, lời của Rust | Cùng mã lỗi và cùng các trường `schema`, `ask_user`; lời chỉ để người đọc, như mục 3 và 9 |
| 12 | Tam Thức, Thái Ất: `year` hoặc `accumulated_years` là số nguyên ngoài khoảng số nguyên 64 bit (từ 2^64 trở lên, dưới -2^63), hoặc kết quả `year`, `accumulated_years` vượt 2^64 - 1 | Lập lá số như mọi năm khác | `YEAR_INVALID`, `ACCUMULATED_YEARS_INVALID` hoặc `INPUT_INVALID` | `serde_json` đọc số nguyên ngoài 64 bit thành số thực và không ghi được số nguyên lớn hơn; năm như vậy không có nghĩa lịch |
| 13 | Sổ vận mệnh (`van-menh`): `label`, `text` hoặc `tags` của nhật ký là object nhiều khóa (in lại bằng `str()`, hoặc `tags` lặp theo khóa) | Theo thứ tự khóa trong JSON | Theo bảng chữ cái | Cùng lý do mục 6 và 8 (`serde_json` không giữ thứ tự khóa); bộ ca mẫu chỉ dùng object một khóa |
| 14 | Phong thủy (`phong-thuy`): `nam`, `nam_xem` là số nguyên ngoài khoảng 64 bit hoặc viết `-0`; số có số mũ tràn (ví dụ `1e400`) | `YEAR_OUT_OF_RANGE`; số tràn đọc thành vô cực rồi báo `DEGREE_INVALID` hoặc `TLB_RANGE` | `YEAR_INVALID`; số tràn báo `INPUT_INVALID` | `serde_json` đọc số nguyên ngoài 64 bit và `-0` thành số thực, không đọc số tràn; năm như vậy không có nghĩa lịch |
| 15 | Văn khấn (`van-khan`) không kèm `ngay`: ngày "hôm nay" dùng để gợi ý ngày lễ | `date.today()` theo múi giờ của máy chủ | Ngày hiện tại theo UTC+7 | Thư viện chuẩn của Rust không đọc múi giờ của máy; âm lịch KHK tính ở UTC+7. Hai bản cho cùng kết quả khi máy chủ đặt giờ Việt Nam. Lệnh `khk van-khan` nhận thêm khóa `_today` để cố định ngày khi so bộ ca mẫu; API web không nhận khóa này |
| 16 | Văn khấn: lời báo `BAI_UNKNOWN` khi mã lễ chứa ký tự Unicode hiếm không in được (ký tự chưa gán, một số ký tự định dạng) | `repr()` thoát theo bảng Unicode đầy đủ | Thoát ký tự điều khiển, khoảng trắng và các ký tự định dạng thường gặp | Thư viện chuẩn của Rust không có bảng loại ký tự Unicode; mã lỗi giống nhau |
| 17 | Trạch Nhật (`trach-nhat`): `timezone` là tên múi giờ IANA khác `Asia/Ho_Chi_Minh`, `UTC`, `GMT` và các múi cố định `Etc/*` (ví dụ `Asia/Tokyo`, `Asia/Saigon`) | Tính theo cơ sở dữ liệu múi giờ của máy chạy | `INPUT_INVALID` | Không có thư viện múi giờ trong danh sách được duyệt; kết quả bản Python cũng tùy bản tzdata của máy. Giao diện web không gửi `timezone`; mặc định `Asia/Ho_Chi_Minh` có đủ lịch sử đổi giờ 1906-1975 |

## Máy chủ web

So `khk-web` với `web/server.py` bằng `rust/tools/golden_web.py`: cùng yêu cầu, so mã trạng thái, thân (JSON theo giá trị) và các header bảo mật, bộ đệm, CORS. Các khác biệt dưới đây là cố ý; `golden_web.py` tính riêng thành "khác biệt đã biết".

| # | Trường hợp | Python | Rust | Lý do |
|---|---|---|---|---|
| 18 | Thân yêu cầu là JSON ngoài chuẩn: `NaN`, `Infinity`, số tràn (`1e400`), surrogate lẻ (`"\ud800"`), lồng sâu hơn 128 tầng | Đọc được rồi tính tiếp (422, hoặc 500 khi không gửi được sang CLI) | 400 `JSON_INVALID` | `serde_json` theo RFC 8259 và giới hạn 128 tầng; trình duyệt không gửi JSON như vậy. Cùng hướng với mục 1 |
| 19 | CLI Python sập trên một đầu vào (lỗi không bắt) | 500 `CLI_FAILED` | 422 `INPUT_INVALID` | Phép tính chạy trong tiến trình và báo lỗi có mã, như quy tắc "Python sập" của `golden.py` |
| 20 | `Content-Length` không phải dãy chữ số (`abc`, `-1`, `+5`, `1_0`) | 400 `BAD_LENGTH`, thân JSON | 400, không có thân JSON | Thư viện HTTP (hyper) từ chối yêu cầu trước khi tới phần xử lý; cùng mã 400 |
| 21 | `Content-Length` của câu trả lời không có thân: 204 (`OPTIONS`) và 304 cho `HEAD` | 204 có `Content-Length: 0`; 304 cho `HEAD` không có `Content-Length` | 204 không có `Content-Length`; 304 cho `HEAD` có `Content-Length: 0` | hyper bỏ `Content-Length` ở 204 theo RFC 9110 § 8.6; axum tự đặt độ dài 0. Trình duyệt không đọc trường này ở 204, 304 |
| 22 | `Authorization: Bearer` (không có dấu cách sau `Bearer`) kèm `?token=` đúng | Lấy mã từ `?token=`, trả 200 | Coi như mã rỗng, trả 401 | hyper bỏ khoảng trắng cuối giá trị header nên `Bearer ` (mã rỗng) và `Bearer` thành một; Rust theo cách đọc `Bearer ` của Python |
| 23 | Kiểu nội dung tệp tĩnh (`Content-Type`) | `mimetypes` của Python, có đọc thêm `/etc/mime.types` của máy | Bảng mặc định của Python 3.13 cộng 3 kiểu `web/server.py` thêm | Kết quả không phụ thuộc máy chạy; với mọi tệp trong `web/static` hai bên như nhau (`golden_web.py`) |
| 24 | Giờ trong log (`19/Dec/2026 08:30:00 GET /api/health 200 0ms`) | Giờ địa phương của máy | Giờ UTC | Không thêm thư viện múi giờ; trên máy chủ đặt `TZ=UTC` thì hai bên như nhau |
| 25 | Header: tên viết thường, `Server: KHK` không có dấu cách cuối, `Date` đứng cuối | `Content-Type`, `Server: KHK ` | `content-type`, `Server: KHK` | Tên header không phân biệt hoa thường (RFC 9110 § 5.1); nội dung giống nhau |
| 26 | Phép tính quá `KHK_TIMEOUT_S` | Dừng tiến trình con, trả chỗ tính ngay, 504 `TIMEOUT` | 504 `TIMEOUT`; chỗ tính chỉ được trả khi phép tính chạy xong | Không dừng được một luồng đang tính; giữ chỗ để trần `KHK_MAX_CONCURRENCY` vẫn đúng |
