# Kỹ thuật của QMystic (KHK)

Trang này giữ phần chi tiết tách ra từ `README.md`: lệnh `khk` và skill cho Claude, web và API, dữ liệu trong `du-lieu/`, KB dự án. Cách cài, ký, quay về bản trước ở [`rust/PHAT_HANH.md`](rust/PHAT_HANH.md); cấu hình và các lớp phòng vệ của máy chủ ở [`../web/README.md`](../web/README.md).

## Bản Python cũ

Tới ngày 22/12/2026 KHK còn một bản viết bằng Python, dựng trên gói Khảo Huyền Kinh V0.26.0-RC1 (`artifact/`). Bản Rust cho cùng kết quả trên bộ ca mẫu; các khác biệt cố ý ghi ở [`rust/KHAC_BIET.md`](rust/KHAC_BIET.md). Bản Python nằm ở commit ghi trong `REMOTE_SOURCE_PROFILE.json` và trong gói lưu trữ ([`rust/PHAT_HANH.md`](rust/PHAT_HANH.md) § 9). Tên tệp `.py` nhắc trong chú thích mã Rust là tệp của bản đó.

## Lệnh `khk` và skill cho Claude

```bash
(cd rust && cargo build --release --locked -p khk-cli)
echo '{"calendar_type":"solar","birth_time":"1990-05-15 14:30","gender":"nam","query_year":2026}' \
  | rust/target/release/khk tu-vi --input -
```

| Skill | Lệnh | Nội dung |
|---|---|---|
| `skills/khao-huyen-kinh` | | Chỉ đường tới skill hợp với câu hỏi |
| `skills/khk-tu-vi` | `khk tu-vi` | Tử Vi: hỏi trước khi lập, độ sáng 7 bậc theo bảng Toàn Thư, cặp cung Khôi Việt và Hỏa Linh, âm lịch Việt UTC+7, thứ tự đọc |
| `skills/khk-bat-tu` | `khk bat-tu` | Tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, nạp âm, trường sinh, tuần không, hợp xung hình hại, thần sát; không tự định vượng nhược hay dụng thần |
| `skills/khk-van-menh` | `khk van-menh` | Sổ vận mệnh cá nhân: gộp Tử Vi, Bát Tự, thẻ lời sách và nhật ký thành một sổ Markdown; hồ sơ để ở `profiles/` (không commit) |
| `skills/khk-luc-hao` | `khk luc-hao` | An quẻ theo 增刪卜易: bát cung, nạp giáp, thế ứng, lục thân, lục thần, tuần không, quẻ biến, phục thần; bảng 64 quẻ khớp 八卦各宮全圖 |
| `skills/khk-mai-hoa` | `khk mai-hoa` | Mai Hoa theo 梅花易數: khởi quẻ theo giờ hoặc theo số, Thể Dụng, hỗ, biến, thịnh suy theo mùa; khớp ví dụ 觀梅占, 牡丹占 |
| `skills/khk-trach-nhat` | `khk trach-nhat` | Chọn ngày cho 93 việc theo 協紀辨方書: thần sát, nghi kỵ, giờ, xung tuổi |
| `skills/khk-tam-thuc` | `khk tam-thuc` | Kỳ Môn theo 轉盤, Thái Ất 歲計 theo 太乙金鏡式經, vị trí Thất Chính Tứ Dư; nguồn và đối chiếu ở `du-lieu/nguyen-van/PROVENANCE-tam-thuc.md` |
| `skills/khk-lich` | `khk lich` | 24 tiết khí 1900–2101 từ JPL DE440s, tứ trụ, số ngày tới tiết để khởi đại vận |

Ngoài ra có `khk phong-thuy`, `khk van-khan`, `khk the-co-thu`, `khk am-lich`. Bản phát hành trên GitHub có sẵn tệp `khk` cho Linux.

## Web và API

`khk-web` là một tệp chạy gồm các trang dựng sẵn, API JSON cho mọi môn và toàn bộ dữ liệu nhúng, không cần cài thêm gì.

```bash
cd rust && cargo run --release -p khk-web   # http://127.0.0.1:8787
```

Cấu hình, danh sách endpoint và các lớp phòng vệ: `web/README.md`.

## Dữ liệu trong `du-lieu/`

- `so-nguon/works.yaml`: các bộ cổ thư KHK dựa vào, bản công khai đã kiểm và trạng thái. Quy ước trích dẫn: `du-lieu/so-nguon/README.md`.
- `so-nguon/doi_chieu.yaml`: bảng đối chiếu chéo. Cùng một bảng tính, từng sách chép thế nào, bao nhiêu sách theo mỗi cách, KHK chọn cách nào và vì sao. Bản đọc được: `docs/DOI_CHIEU_SACH.md`. Hiện có 56 điểm; sách nền đã đọc mà chưa dùng được cũng ghi ở đó kèm lý do.
- `tri-thuc/cards.yaml`: 165 đoạn nguyên văn ngắn (32 thẻ Tử Vi, 27 thẻ Bát Tự, 106 thẻ điều hậu theo Cùng Thông Bảo Giám) kèm bản dịch Việt đã rà ba lượt nhưng chưa có người hiệu đính. Tra bằng `khk the-co-thu`, xem `du-lieu/tri-thuc/README.md`.
- `tri-thuc/van_khan/`: 20 lễ, mỗi lễ một tệp (lúc cúng, sắm lễ, trình tự, bài khấn có chỗ trống), lấy lối miền Nam làm gốc, ghi chỗ miền Bắc làm khác. Trên web, bài khấn tải được ra tệp .md hoặc in; tên và nơi ở chỉ điền trên máy người dùng.
- `tri-thuc/phong_thuy/`: 24 sơn, Tam nguyên cửu vận, Bát Trạch, phi tinh Huyền Không theo Thẩm Thị Huyền Không Học, thế đất, thế nước, Thước Lỗ Ban, cách cải tạo. Không chấm nhà, không chấm huyệt; trấn yểm và khai mở long mạch ghi riêng là truyền thuyết, chưa có sách.
- `tri-thuc/luc_hao/`, `luc_nham/`, `tap_chiem/`, `tuong_phap/`: bộ mẫu và lời sách của Lục Hào, Đại Lục Nhâm, giải mộng, điềm lạ, Tiểu Lục Nhâm; bản đồ khuôn mặt.
- `tri-thuc/khoa_hoc/`: số đo nắng gió, nghiên cứu kèm mức đã đọc, phiếu xem nhà, lời của bài thử mù; cho trang Khoa học.
- `tu-dien/`: từ điển và bảng chữ Hán của trang.
- `ngon-ngu/`: bảng dịch tiếng Anh, tiếng Nhật của giao diện, kết quả và từ điển.
- `nguyen-van/`, `thien-van/`: nguyên văn cổ thư đã tải và bảng thiên văn, kèm nguồn gốc.

Sửa YAML xong, chạy trong `rust/`: `cargo run -q -p khk-cong-cu -- sinh` (ghi lại dữ liệu nhúng, `docs/DOI_CHIEU_SACH.md` và trang KB) rồi `cargo run -q -p khk-cong-cu -- kiem`. `… -- truc-tuyen` tải lại Wikisource để so từng câu trích.

Bảng kiểm chứng từng môn (đã kiểm, dị bản, lựa chọn của KHK): `docs/KIEM_CHUNG.md`.

## KB dự án và bộ skill cho Claude Code

`.claude/skills/` chứa skill của bộ Q Kit (repo `mquan1192/ai-skills`) bản 4.3.0, cài kiểu thư mục: `q-kb`, `q-write`, `q-design`, `q-code`, `q-review`, cùng ba skill Rust của BeautifulRust. Bộ này không cần Python: mọi lệnh máy nằm trong chương trình `q`. Chương trình không commit; hook mở phiên chạy `.claude/qkit/boot/q-boot.sh` để tải từ GitHub Release v4.3.0 về `.claude/qkit/bin/` và kiểm SHA-256. Máy bị chặn mạng thì skill vẫn đọc được, chỉ thiếu lệnh `q`.

- `kb/khk/du-an/`: KB của toàn dự án. `INDEX.md` và `modules/*.md` do `khk-cong-cu -- sinh` ghi; `notes.md` và `topics/*.md` viết tay. KB lệch với repo thì `cargo test` đỏ.
- Tra: `/kb-search <câu hỏi>` trong Claude Code, hoặc `q kb search "<từ khóa>" --top 5`.
- Trước khi sửa mã: `q kb brief <file hoặc tên hàm>` cho biết chỗ nào dùng hàm đó, test nào kiểm nó và KB đã quyết định gì.
- Chỉ mục tìm kiếm (`.qkb/cache/`) là của từng máy, không commit; hook mở phiên tự cập nhật.
- Cách làm: `kb/khk/du-an/topics/cap-nhat-kb.md`.
