<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&amp;color=0:1e1b4b,55:4c2a85,100:c9a227&amp;height=190&amp;section=header&amp;text=QMystic&amp;fontSize=52&amp;fontColor=ffffff&amp;fontAlignY=36&amp;desc=Kh%E1%BA%A3o%20Huy%E1%BB%81n%20Kinh%20%C2%B7%20Tra%20x%C3%A9t%20%C4%91i%E1%BB%81u%20huy%E1%BB%81n%20di%E1%BB%87u%20theo%20s%C3%A1ch%20x%C6%B0a&amp;descSize=18&amp;descAlignY=58&amp;animation=fadeIn" width="100%" alt="QMystic · Khảo Huyền Kinh · Tra xét điều huyền diệu theo sách xưa" />

<img src="https://readme-typing-svg.demolab.com?font=Be+Vietnam+Pro&amp;weight=600&amp;size=21&amp;pause=1300&amp;color=B8892B&amp;center=true&amp;vCenter=true&amp;width=760&amp;lines=117+b%E1%BB%99+c%E1%BB%95+th%C6%B0+%C4%91%C3%A3+%C4%91%E1%BB%8Dc%2C+6%2C2+tri%E1%BB%87u+ch%E1%BB%AF+H%C3%A1n;62.381+c%C3%A2u+tr%C3%ADch%2C+99%2C83%25+kh%E1%BB%9Bp+t%E1%BB%ABng+ch%E1%BB%AF+b%E1%BA%A3n+g%E1%BB%91c;M%E1%BB%97i+ph%C3%A9p+t%C3%ADnh+ghi+r%C3%B5+s%C3%A1ch+n%C3%A0o%2C+quy%E1%BB%83n+n%C3%A0o" alt="115 bộ cổ thư đã đọc; 62.381 câu trích khớp bản gốc; mỗi phép tính ghi rõ sách nào, quyển nào" />

**QMystic** (tên cũ Khảo Huyền Kinh, KHK) là web tra cứu Tử Vi, Bát Tự, lịch âm, chọn ngày, phong thủy và văn khấn cho người Việt. Mỗi phép tính lấy từ nguyên văn cổ thư và ghi rõ sách nào, quyển nào. Viết bằng Rust, chạy trên máy chủ nhà.

[![Mở web](https://img.shields.io/badge/M%E1%BB%9F_web-qhome.cloud%2Fkhk-b8892b?style=for-the-badge)](https://qhome.cloud/khk/)
[![Rust](https://img.shields.io/badge/Rust-m%E1%BB%99t_t%E1%BB%87p_ch%E1%BA%A1y-3b2a6b?style=for-the-badge&logo=rust&logoColor=white)](#web-và-api)
[![Cổ thư](https://img.shields.io/badge/C%E1%BB%95_th%C6%B0-102%2F140_b%E1%BB%99_%C4%91%C3%A3_%C4%91%E1%BB%8Dc-7a4b12?style=for-the-badge)](#-con-số)
[![Giấy phép](https://img.shields.io/badge/Gi%E1%BA%A5y_ph%C3%A9p-Apache_2.0-555?style=for-the-badge)](LICENSE)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/anh/trang-chu-sang.jpg" />
  <img src="docs/anh/trang-chu-toi.jpg" width="88%" alt="Trang chủ Khảo Huyền Kinh: logo bát quái, tên 考玄經 và sáu lối vào" />
</picture>

</div>

## ✨ Dùng để làm gì

| | |
|---|---|
| 🌌 **Xem lá số** | Nhập ngày giờ sinh một lần, xem cả lá số Tử Vi 12 cung (độ sáng sao, tứ hóa năm sinh và lưu niên, đại hạn), tứ trụ Bát Tự (thập thần, tàng can, đại vận, thần sát), hướng nhà hợp tuổi và Sổ vận mệnh. Mỗi lá số có phần "Cách đọc" và "Đọc theo thứ tự" chỉ từng bước. |
| 📅 **Lịch và chọn ngày** | Lịch vạn niên dạng tháng: âm lịch, can chi, tiết khí, trực, sao, giờ hoàng đạo, tuổi xung, thần sát của từng ngày. Chọn ngày cho 93 việc (cưới hỏi, làm nhà, khai trương...) theo Khâm Định Hiệp Kỷ Biện Phương Thư. Tiết khí tính từ lịch thiên văn JPL DE440s. |
| 🧭 **Phong thủy** | Năm bước từ người ở tới kết luận: vòng la bàn 24 sơn, Bát Trạch theo Dương Trạch Thập Thư, phi tinh Huyền Không theo Thẩm Thị Huyền Không Học, thế đất và thế nước, Thước Lỗ Ban, cách sửa khi nhà không hợp hướng. So được 2 đến 3 căn khi đang chọn nhà, có cả nhà đất và chung cư. Không chấm điểm nhà. |
| ☯️ **Hỏi một việc** | Lập quẻ Mai Hoa Dịch Số, Lục Hào hoặc bàn Đại Lục Nhâm cho việc đang hỏi, bàn Lục Nhâm có sáu bước đọc kèm câu sách, Lục Hào có 14 quẻ trong sách để học đọc; bấm nhanh Tiểu Lục Nhâm cho việc nhỏ; mục Công cụ khác có Kỳ Môn Độn Giáp, Thái Ất, Thất Chính Tứ Dư cho người đã quen. |
| 🌙 **Mộng và điềm** | Tra 988 điềm mộng của Chu Công Giải Mộng theo từ hoặc theo mục, điềm lạ theo giờ của Ngọc Hạp Ký; mỗi điềm kèm câu Hán và lời Việt, chỉ để tham khảo. |
| 👤 **Khuôn mặt** | Chạm một vùng trên mặt để xem sách tướng xếp vùng đó vào tuổi nào, cung nào; chỉ tra vị trí, không đoán hay dở. |
| 🙏 **Văn khấn** | 20 lễ theo lối miền Nam, từ Tết, giỗ tới nhập trạch, khai trương; tự điền ngày âm và can chi, tải ra file .md hoặc in. |
| 📖 **Tra nghĩa tại chỗ** | Từ điển 324 thuật ngữ viết bằng lời thường; chạm chữ có gạch chấm là ra nghĩa, chạm chữ Hán là ra âm Hán Việt và nghĩa. |
| 🔍 **Rõ nguồn** | 58 điểm tính đã đối chiếu nhiều sách; chỗ sách chép khác nhau thì nêu cả hai và nói KHK theo bên nào, vì sao. Trang chỉ lập bảng và giải nghĩa, không phán tương lai. |
| 📱 **Dễ dùng** | Chạy tốt trên điện thoại; nút riêng cho Sáng, Tối, Tự động và ba cỡ chữ. Ngày sinh chỉ nhớ trên máy người dùng, máy chủ không ghi lại. Kết quả xuất được ra Markdown kèm hình Mermaid. |

## 📸 Ảnh màn hình

<table>
<tr>
<td width="50%"><img src="docs/anh/tu-vi.jpg" alt="Lá số Tử Vi 12 cung"><br><sub><b>Lá số Tử Vi</b>: 12 cung, độ sáng sao, nhãn Lộc Quyền Khoa Kỵ năm sinh và năm đang xem; chạm một ô để đọc giải thích.</sub></td>
<td width="50%"><img src="docs/anh/bat-tu.jpg" alt="Tứ trụ Bát Tự"><br><sub><b>Bát Tự</b>: bốn trụ, ngũ hành tô màu, thập thần, tàng can, vòng trường sinh.</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/anh/lich.jpg" alt="Lịch vạn niên tháng 12/2026"><br><sub><b>Lịch vạn niên</b>: ngày hoàng đạo, tiết khí, ngày kỵ dân gian đánh dấu ngay trên lịch; chạm một ngày để xem chi tiết.</sub></td>
<td width="50%"><img src="docs/anh/phong-thuy.jpg" alt="Phong thủy: la bàn 24 sơn và kết luận"><br><sub><b>Phong thủy</b>: kéo la bàn theo độ đo được, thẻ Kết luận tóm tắt căn nhà theo từng sách.</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/anh/ve-khk.jpg" alt="Trang Về KHK: số sách đã đọc và thư tịch"><br><sub><b>Về KHK</b>: số sách đã đọc, nguyên tắc làm việc, thư tịch 153 bộ có trạng thái từng bộ.</sub></td>
<td width="50%" align="center"><img src="docs/anh/dien-thoai.jpg" alt="Trang chủ, lá số và lịch trên điện thoại"><br><sub><b>Trên điện thoại</b>: thanh lối tắt ở đáy màn hình, chữ to, chạm là ra nghĩa.</sub></td>
</tr>
</table>

## 📚 Con số

| Thư tịch | Đã đọc | Chữ Hán đã đọc | Câu trích nguyên văn | Điểm đối chiếu |
|:---:|:---:|:---:|:---:|:---:|
| **153 bộ** | **117 bộ** (80 đọc hết, 37 đọc phần dùng tới) | **6,2 triệu** | **62.381**, 99,83% khớp từng chữ với bản gốc | **58** |

Kèm theo: 165 thẻ lời sách có bản dịch Việt, 324 mục từ điển, 20 bài văn khấn. Số liệu sách lấy từ sổ đọc sách ngày 12/12/2026 (`web/giao-dien/du-lieu/nguon.json`); bảng đối chiếu từng điểm ở [`docs/DOI_CHIEU_SACH.md`](docs/DOI_CHIEU_SACH.md), bảng kiểm chứng từng môn ở [`docs/KIEM_CHUNG.md`](docs/KIEM_CHUNG.md).

> [!NOTE]
> Khảo Huyền Kinh là công cụ tra cứu cá nhân, chỉ để tham khảo. Trang kể lại điều sách cổ viết, không thay cho lời khuyên chuyên môn về sức khỏe, pháp lý, tài chính hay kết cấu nhà.

---

## 🧱 Kỹ thuật

Phần dưới dành cho người vận hành và phát triển. Toàn bộ phép tính, web và công cụ viết bằng Rust, trong workspace `rust/`:

| Thư mục | Nội dung |
|---|---|
| `rust/crates/khk-lich`, `khk-dich`, `khk-bat-tu`, `khk-tu-vi`, `khk-tam-thuc`, `khk-trach-nhat`, `khk-van-menh`, `khk-tri-thuc` | Phép tính của từng môn |
| `rust/crates/khk-cli` | Lệnh `khk`: mỗi môn một lệnh con, JSON vào, JSON ra |
| `rust/crates/khk-web`, `khk-giao-dien` | Máy chủ web và các trang dựng sẵn |
| `rust/crates/khk-cong-cu` | Công cụ của repo: sinh dữ liệu nhúng từ YAML, kiểm sổ nguồn và câu trích |
| `du-lieu/` | Dữ liệu gốc: sổ nguồn, đối chiếu sách, thẻ cổ thư, văn khấn, phong thủy, từ điển, bảng thiên văn |
| `web/giao-dien/`, `web/static/` | CSS, JavaScript của trang; phông, logo và icon dùng chung với dashboard |
| `skills/` | Skill cho Claude, gọi lệnh `khk` |
| `release/`, `docs/rust/PHAT_HANH.md` | Đóng gói, ký, cài và quay về bản trước |

Tới ngày 22/12/2026 KHK còn một bản viết bằng Python, dựng trên gói Khảo Huyền Kinh V0.26.0-RC1 (`artifact/`). Bản Rust cho cùng kết quả trên bộ ca mẫu; các khác biệt cố ý ghi ở `docs/rust/KHAC_BIET.md`. Bản Python nằm ở commit ghi trong `REMOTE_SOURCE_PROFILE.json` và trong gói lưu trữ (`docs/rust/PHAT_HANH.md` § 9). Tên tệp `.py` nhắc trong chú thích mã Rust là tệp của bản đó.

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
- `tri-thuc/luc_hao/`, `luc_nham/`, `tap_chiem/`: bộ mẫu và lời sách của Lục Hào, Đại Lục Nhâm, giải mộng, điềm lạ và Tiểu Lục Nhâm.
- `tu-dien/`: từ điển và bảng chữ Hán của trang.
- `nguyen-van/`, `thien-van/`: nguyên văn cổ thư đã tải và bảng thiên văn, kèm nguồn gốc.

Sửa YAML xong, chạy trong `rust/`: `cargo run -q -p khk-cong-cu -- sinh` (ghi lại dữ liệu nhúng, `docs/DOI_CHIEU_SACH.md` và trang KB) rồi `cargo run -q -p khk-cong-cu -- kiem`. `… -- truc-tuyen` tải lại Wikisource để so từng câu trích.

Bảng kiểm chứng từng môn (đã kiểm, dị bản, lựa chọn của KHK): `docs/KIEM_CHUNG.md`.

## KB dự án và bộ skill cho Claude Code

`.claude/` chứa ba gói skill của bộ Q Kit (repo `mquan1192/ai-skills`) bản 3.1.0, cài kiểu thư mục: `q-kb` (tìm toàn văn, engine ở `.qkb/engine/`), `q-write` (văn phong, dịch; hook nhắc ở `.writing-style/engine/`) và `q-design`. Các gói còn lại chỉ có dạng plugin nên không nằm trong repo; cài trên máy bằng `/plugin install q-review@qkit` và tương tự. Engine và hook của Q Kit cần Python trên máy làm việc; bản chạy của KHK thì không.

- `kb/khk/du-an/`: KB của toàn dự án. `INDEX.md` và `modules/*.md` do `khk-cong-cu -- sinh` ghi; `notes.md` và `topics/*.md` viết tay. KB lệch với repo thì `cargo test` đỏ.
- Tra: `/kb-search <câu hỏi>` trong Claude Code, hoặc `python -E -s -B .qkb/engine/scripts/qkb.py search "<từ khóa>" --top 5`.
- Chỉ mục tìm kiếm (`.qkb/cache/`) là của từng máy, không commit; hook mở phiên tự cập nhật.
- Cách làm: `kb/khk/du-an/topics/cap-nhat-kb.md`.

Tiến độ bản Rust và các bản phát hành: `docs/rust/TRANG_THAI.md`. Nhật ký deploy của bản Python: `docs/TRANG_THAI.md`.

## Kiểm tra trước khi merge

Chạy trong `rust/`:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy -p khk-web --all-targets --locked --features test-hooks -- -D warnings
cargo test --workspace --locked
cargo test -p khk-web --locked --features test-hooks
```

Rồi ở gốc repo: `node web/tests/tu_dien_tim.cjs` (ô tìm của Từ điển).

- `cargo test` gồm bộ mẫu kết quả của mọi môn và của API (`tests/mau`), ngân sách dung lượng của từng trang, kiểm dữ liệu gốc, và so các tệp sinh với bản đã commit.
- Cố ý đổi kết quả của một môn: chạy lại test `doi_chieu_mau` với `KHK_GHI_MAU=1` để ghi mẫu mới, nêu lý do trong PR.
- GitHub Actions chạy đúng các lệnh này (`rust.yml`, `verify-source.yml`); chỉ merge khi CI đạt.

## Giấy phép

Apache License 2.0 (`LICENSE`). Phông chữ, bộ skill và nguyên văn cổ thư giữ giấy phép gốc, xem `NOTICE`.
