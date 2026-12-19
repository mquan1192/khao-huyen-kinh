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
