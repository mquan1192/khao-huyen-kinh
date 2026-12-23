# Đề xuất: chuyển QMystic (KHK) sang Rust và làm lại giao diện

Ngày 19/12/2026. Trạng thái: ĐỀ XUẤT, chờ anh Quân duyệt.

Em đề xuất viết lại toàn bộ phần chạy của KHK bằng Rust thành một tệp chạy duy nhất `khk-web`, cùng nền với qdash và QPlat. Kết quả mọi môn phải khớp bản Python hiện tại ở từng trường JSON trước khi bỏ bản Python. Giao diện làm lại sau khi phần tính đã khớp, theo một trong 2 đến 3 bản mockup anh chọn. Toàn đợt chia 6 chặng, mỗi môn một PR, và chỉ deploy một lượt khi xong hết.

## 1. Mục đích và phạm vi

Mục đích:

- Tăng tốc: mỗi phép tính trả lời trong vài mili giây thay vì khoảng 100 đến 300 ms.
- Triển khai gọn: một tệp chạy tĩnh, có chữ ký, cài và quay về bằng đổi symlink, như sổ tay deploy của QPlat.
- Làm lại giao diện theo một hệ thiết kế thống nhất với trang nhà QHome.

Phạm vi:

- Trong phạm vi: 8 môn (Tử Vi, Bát Tự, Lịch, Lục Hào, Mai Hoa, Trạch Nhật, Tam Thức, Sổ vận mệnh), 6 API ghép (xem ngày, lịch tháng, Bát Trạch, xuất Markdown, văn khấn, phong thủy), thẻ Hôm nay, lịch ngày, máy chủ web với đủ lớp phòng vệ hiện có, toàn bộ giao diện.
- Giữ nguyên: đường dẫn `/khk/`, tên API `/api/*` và dạng JSON trả về, biến `KHK_*`, nội dung lời giải, nguồn sách, dữ liệu trong `knowledge/` và `sources/`.
- Không đổi: `artifact/` (niêm phong, giữ làm nguồn gốc), KB dự án, quy tắc chọn dị bản.

## 2. Hiện trạng (số đo ngày 19/12/2026)

Đo trong container, máy chủ Python hiện tại, tắt bộ đệm kết quả (`KHK_RESULT_CACHE=0`), mỗi API 3 lần:

| API | Thời gian | Cỡ trả về |
|---|---|---|
| `bat-tu` | 99 đến 115 ms | 27.864 byte |
| `mai-hoa` | 98 đến 103 ms | 3.088 byte |
| `tam-thuc` (Kỳ Môn) | 110 đến 117 ms | 6.201 byte |
| `trach-nhat` (một tháng) | 280 đến 298 ms | 25.791 byte |
| `lich-thang` (lần đầu) | 336 ms | 61.925 byte |

Nhận xét: phần lớn thời gian là khởi động tiến trình Python con cho mỗi yêu cầu (`web/khk_api.py` gọi CLI bằng `subprocess`), không phải phép tính.

Khối lượng mã cần chuyển:

- Mã chạy Python khoảng 10.800 dòng (`skills/*/scripts`, `web/*.py`, `knowledge/tools`), cộng khoảng 2.100 dòng của 51 module engine trong `artifact/ENGINE` mà các CLI nạp.
- 1.808 test pytest đang đạt (theo `docs/luu-tru/TRANG_THAI-python.md`, đợt 17/12/2026).
- Giao diện: `web/static` 2,5 MB (gồm phông), JS và CSS 8.547 dòng, 9 mục.
- Lịch dùng bảng tiết khí JPL DE440s đã tính sẵn; lúc chạy không cần `swisseph` hay `skyfield`.

## 3. Kiến trúc đề xuất

### 3.1. Workspace Rust trong repo KHK

Thư mục `rust/` (Cargo workspace, edition 2024, `unsafe_code = "forbid"`):

| Crate | Việc | Thay cho |
|---|---|---|
| `khk-lich` | Âm lịch, can chi, tiết khí từ bảng JPL, giờ hoàng đạo | `skills/khk-lich`, `vn_lunar.py` |
| `khk-mon` | Lõi 8 môn, mỗi môn một module | `skills/*/scripts`, 51 module engine |
| `khk-tri-thuc` | Phong thủy, văn khấn, thẻ cổ thư, Thước Lỗ Ban, tra nghĩa Hán Việt | `knowledge/tools`, `web/han_viet.py` |
| `khk-api` | Các API ghép, thẻ Hôm nay, xuất Markdown | `web/xem_ngay.py`, `lich_thang.py`, `xuat_md.py`… |
| `khk-web` | Máy chủ HTTP, phòng vệ, tài sản tĩnh, trang | `web/server.py` |
| `khk` (CLI) | Một lệnh cho skill Claude: `khk bat-tu --json …` | các `*_cli.py` |

Dữ liệu YAML (`knowledge/*.yaml`, `sources/*.yaml`) được một công cụ chuyển sang JSON lúc build và nhúng vào tệp chạy. Không thêm thư viện đọc YAML vào Rust. CI kiểm tệp JSON sinh ra luôn khớp YAML gốc.

### 3.2. Máy chủ web

- axum 0.8 và tokio, cùng bộ thư viện qdash đã duyệt (`Cargo.toml` của qdash). Không thêm thư viện ngoài danh sách đó khi chưa hỏi anh.
- Dùng lại crate `qplat-web` của qdash (phòng vệ, tài sản băm tên kèm nén br/gzip, đọc IP sau proxy, log) qua git dependency ghim commit. Cả hai repo đều Apache-2.0.
- Giữ đủ các lớp phòng vệ của `web/server.py`: giới hạn theo IP và trần chung mỗi phút, giới hạn kết nối và thời gian chờ, bộ đệm kết quả trong RAM, CSP không có mã nội tuyến, không log nội dung yêu cầu, IPv6 gom theo /64, khóa sau khi sai mã.
- Phép tính chạy trong cùng tiến trình, không còn tiến trình con.

### 3.3. Bản Python trong thời gian chuyển

Bản Python là bản đối chiếu. Nó chỉ bị gỡ sau khi Rust khớp toàn bộ bộ ca mẫu và anh duyệt. Skill Claude (`skills/khk-*`) chuyển sang gọi lệnh `khk` ở chặng cuối.

## 4. Cách kiểm tương đương

Theo skill `code-port` (Q Kit) và `rust-port` (BeautifulRust):

1. Ghi kết quả bản Python thành bộ ca mẫu (golden) cho từng môn: ngày sinh trải từ 1900 đến 2100, đủ 12 giờ, nam và nữ, năm nhuận, tháng nhuận, giờ giao tiết, đầu vào sai. Mỗi môn vài trăm đến vài nghìn ca.
2. Rust phải ra JSON giống từng trường (so bằng `golden_diff.py`). Mỗi chỗ khác nhau hoặc được sửa, hoặc được ghi lý do và anh duyệt.
3. Mỗi PR chạy 4 bước kiểm của README cộng `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`.
4. Đo lại bảng ở mục 2 trên bản Rust và ghi vào PR.

## 5. Thiết kế lại giao diện

Hướng (đề xuất, chờ anh chọn bản mockup):

- Gọn còn 5 mục ở thanh đáy điện thoại: Hôm nay, Lá số, Chọn ngày, Nhà cửa, Tra cứu. Văn khấn nằm trong Chọn ngày và Hôm nay; Từ điển, nguồn sách, Về QMystic nằm trong Tra cứu.
- Trang dựng sẵn ở máy chủ (HTML), JavaScript chỉ cho phần tương tác. Trang mở nhanh hơn trên điện thoại.
- Một hệ thiết kế dùng chung với qdash (màu, chữ, khoảng cách, kính), mang chất huyền bí riêng của QMystic.
- Giữ gu anh đã chốt: nhiều kính và hiệu ứng có tương tác, khoảng thở giữa các mục, ít chữ; cụm nút riêng cho Sáng, Tối, Tự động và cho cỡ chữ; giải nghĩa chữ Hán và thuật ngữ khi chạm.
- Ngân sách đo được như qdash (`docs/brief/06-BUDGETS.md` của qdash): JS tải lần đầu tối đa 60 KB nén, CSS tối đa 40 KB, LCP dưới 1 giây trên 4G mô phỏng, tối đa 3 lớp kính mỗi màn, không hiệu ứng lặp vô hạn khi không có tương tác.

Quy trình: em làm 2 đến 3 mockup chạy được (sáng, tối, 390 và 1440 px), anh chọn một, rồi mới làm thật.

## 6. Triển khai

- Build bằng GitHub Actions: repo KHK đã công khai và workflow `verify-khao-huyen-kinh` chạy đạt ngày 17/12/2026. Tệp chạy tĩnh x86_64 musl, ký minisign, đẩy lên bucket R2 `qplat-releases` dưới `khk/`, giống `release.yml` của qdash.
- Cài trên máy chủ theo sổ tay QPlat: tải, kiểm SHA-256 và chữ ký, giải nén vào `/opt/khk/releases/<bản>`, đổi symlink `current`, khởi động lại `khk-web`, chờ `/api/health` 200, lỗi thì trỏ về bản trước. Chạy được trên LXC hiện tại và trên LXC `qplat` khi dựng xong.
- Chi tiết mạng nội bộ không ghi vào repo công khai; chỉ ghi ở repo vận hành riêng.
- Deploy một lượt khi xong toàn đợt, anh duyệt trong phiên, như quy tắc ngày 28/11/2026.

## 7. Lộ trình

| Chặng | Việc | PR dự kiến |
|---|---|---|
| R0 | Cài skill Rust (Q Kit `q-code`, BeautifulRust), đưa kế hoạch vào repo | 1 |
| R1 | Workspace Rust, bộ ca mẫu, công cụ chuyển YAML sang JSON, CI Rust | 1 đến 2 |
| R2 | Chuyển lõi theo thứ tự lá trước: Lịch → Bát Tự → Tử Vi → Lục Hào, Mai Hoa → Trạch Nhật → Tam Thức → Sổ vận mệnh → phong thủy, văn khấn, thẻ | 8 đến 10, mỗi môn một PR |
| R3 | `khk-web` giữ giao diện hiện tại, đủ API và phòng vệ; đo tốc độ | 1 đến 2 |
| R4 | Mockup 2 đến 3 hướng, anh chọn; làm giao diện mới | 3 đến 5 |
| R5 | Pipeline phát hành, chuyển skill Claude sang lệnh `khk`, gỡ bản Python, prompt deploy gộp | 1 đến 2 |

Mỗi PR tự merge khi kiểm đạt (quy tắc ngày 26/11/2026). Model chọn theo việc (lời anh ngày 19/12/2026): Fable cho kiến trúc và đánh giá độc lập, Opus cho phần chuyển mã chính, Sonnet hoặc Haiku cho việc lặp như sinh ca mẫu; lựa chọn ghi trong PR.

## 8. Rủi ro

| Rủi ro | Cách xử lý |
|---|---|
| Lệch kết quả nhỏ do làm tròn số thực, thứ tự sắp xếp, ranh giới giờ | Bộ ca mẫu phủ ranh giới; so từng trường; giữ cùng công thức và bảng |
| Engine gốc trải trên nhiều lượt `CURRENT_RUN*`, có phần chồng nhau | Chuyển đúng module mà CLI đang nạp (danh sách 51 module), không chuyển phần không dùng |
| Khối lượng lớn, kéo dài nhiều phiên | Chia PR nhỏ theo môn, mỗi PR tự đứng được; tiến độ ghi trong `docs/rust/TRANG_THAI.md` |
| Giao diện mới lệch gu anh | Mockup chạy được trước, anh chọn rồi mới làm |
| Phụ thuộc vào crate `qplat-web` của repo khác | Ghim commit; nếu vướng thì chép phần cần dùng vào KHK |

## 9. Điểm cần anh quyết

1. Duyệt kế hoạch và thứ tự: Rust giữ nguyên kết quả trước, giao diện mới sau (em đề xuất).
2. Tạo secrets phát hành cho repo KHK như qdash (R2 ghi, minisign) ở chặng R5. Chưa cần ngay.

Định hướng: khi anh duyệt, em làm tiếp R1 rồi R2 liên tục, chỉ dừng ở bước chọn mockup.
