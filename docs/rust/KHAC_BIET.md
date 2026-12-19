# Khác biệt có chủ ý giữa bản Rust và bản Python

Bản Rust phải cho cùng kết quả với bản Python trên bộ ca mẫu (`rust/tools/golden.py`). Các khác biệt dưới đây là cố ý, được `golden.py` tính riêng thành "khác biệt đã biết". Thêm mục mới phải ghi lý do và được chủ dự án duyệt.

| # | Trường hợp | Python | Rust | Lý do |
|---|---|---|---|---|
| 1 | JSON có `NaN`, `Infinity`, `-Infinity` | Nhận như số | `INPUT_INVALID` | Không phải JSON chuẩn (RFC 8259); trình duyệt không bao giờ gửi |
| 2 | JSON gốc không phải object (`[]`, `null`, `1`) | Sập (`AttributeError`), mã thoát 1 | `INPUT_INVALID`, mã thoát 2 | Báo lỗi có mã thay vì sập |
| 3 | Lời báo của lỗi `INPUT_INVALID` | Nguyên văn lỗi của thư viện Python | Lời của Rust | Mã lỗi giống nhau; lời chỉ để người đọc |
| 4 | Chữ số không phải ASCII trong ngày giờ (ví dụ `١٩٩٠`) | `strptime` nhận | Từ chối | Không ai nhập; giữ bộ đọc đơn giản |
| 5 | Năm (`year`) lớn quá 38 chữ số | Báo `YEAR_OUT_OF_RANGE` kèm số | `INPUT_INVALID` | Ngoài phạm vi `i128` |
| 6 | Thứ tự khóa khi in JSON | Theo thứ tự trong mã | Theo bảng chữ cái | Người dùng API đọc theo khóa; nội dung giống nhau |
| 7 | JSON hỏng, không đọc được (ví dụ `{`), ở môn mà bản Python trả lỗi có vỏ (`bat-tu`) | `INVALID_INPUT` kèm `schema`, `ask_user: []`, lời của thư viện `json` | `INPUT_INVALID` của `khk` | Lời báo của thư viện `json` Python không chép lại được; mã thoát giống nhau (2). JSON đọc được nhưng không phải object thì Rust trả đúng như Python |
