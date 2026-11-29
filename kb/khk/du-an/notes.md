# khk/du-an: quyết định và điểm còn mở

Trang viết tay. Ghi quyết định của chủ dự án và điểm còn mở mà mã nguồn không tự nói ra. Sửa trang này qua PR; `kb_dong_bo.py` không đụng tới.

## Thứ tự ưu tiên nguồn

- Mã và dữ liệu trong repo > tài liệu trong `docs/` > trang KB. Trang KB lệch với repo thì repo đúng, và phải sinh lại KB.
- Giữa các sách cổ: theo quy tắc ở `topics/quy-tac-chon-di-ban.md`.

## Quyết định (mới nhất ở trên)

- 2026-11-28 · Thước cửa: đã đọc mục 用門尺法 (dttt quyển 676). Sách cho thứ tự 8 phần mặt trước (Tài, Bệnh, Ly, Nghĩa, Quan, Kiếp, Hại, Cát), 8 phần mặt sau (Quý Nhân tới Tể Tướng) và cách dùng, nhưng không cho độ dài theo đơn vị ngày nay. Theo kế hoạch: không làm phép đo, chỉ ghi vào Từ điển (Thước Lỗ Ban, Môn Quang) và một dòng ở bước 3 trang Phong thủy.
- 2026-11-28 · Rà lời giải cho người mới: 287 mục Từ điển đều có câu lời thường (đã viết lại từ 26/11, lint văn phong 0 gợi ý); mười thập thần thêm ví dụ với Nhật chủ Giáp; bốn trang công cụ (Lục Hào, Trạch Nhật, Tam Thức, Lịch tiết khí) có thẻ Cách dùng riêng; thẻ hướng nhà ở Xem lá số dẫn sang trang Phong thủy. Ca kiểm mới: mọi chữ gắn data-gloss trên trang đều tra được. Lục Hào không tự gán mặt đồng xu.
- 2026-11-28 · Bước 4 Phong thủy có tấm "Giải thích vận" (vòng 180 năm, ba nguyên, chín vận, tên chín sao là số và màu; phần vận 20 năm ghi là suy luận) và tách phần sao năm riêng. Chú giải cho phép một tên thuộc hai nhóm và chọn theo nhóm của trang (data-gloss-group); hiện chỉ có Thượng, Trung, Hạ nguyên (Kỳ Môn 5 ngày, Phong thủy 60 năm).
- 2026-11-28 · Tờ tổng hợp Phong thủy có nút Tải file .md và In hoặc lưu PDF; cả hai soạn trên máy người xem từ kết quả bước 5, không gửi gì lên máy chủ. Bảng so các căn tô màu theo lời sách cho từng chỗ (bếp ở sao tốt là kỵ), không theo sao tốt xấu.
- 2026-11-28 · Trang Phong thủy bỏ bốn thẻ rời, thay bằng một luồng năm bước từ trên xuống (Người ở, Hướng nhà, Trong và ngoài nhà, Thời vận, Tổng hợp và cách sửa) với hai lối vào riêng: Đang chọn nhà (so tối đa 3 căn theo từng mục, không cộng điểm) và Nhà đang ở. Trang dùng lại kết quả đã tính cho cùng câu hỏi vì máy chủ giới hạn 30 phép tính mỗi phút cho mỗi máy.
- 2026-11-28 · Tra nghĩa mới: chạm vào chữ có gạch chấm (bỏ nút ⓘ rời), thẻ nghĩa có dòng "Ở đây", từ liên quan và nút quay lại; điện thoại mở tấm trượt từ dưới lên. Nút 典 nổi góc phải mở danh sách "Từ trên trang này" và hai nút riêng Gọn / Kèm nghĩa (Kèm nghĩa ghi nghĩa ngắn ngay sau từ, trừ bảng dày). Từ điển thêm 34 mục Phong thủy theo Dương Trạch Thập Thư.
- 2026-11-28 · Phong thủy thêm ngũ hành sao và phương (五行生剋訣, 25 cặp), bảng kiểm trong nhà (19 câu thiên 8), 12 cách sửa có câu sách, và phép gộp `xem_nha` cho một căn. Theo đề xuất trong kế hoạch: không cộng điểm cho căn nhà, không có vật phẩm hóa giải dân gian, chung cư lấy cửa căn hộ làm cửa chính (suy luận). Toàn bộ câu Hán đã so với bản Wikisource quyển 675 đến 677.
- 2026-11-28 · Chủ dự án yêu cầu thiết kế lại Phong thủy thành một luồng từ trên xuống cho việc mua nhà và định hướng nhà, có cách cải tạo, lớp ngũ hành, giải thích Tam nguyên cửu vận; viết lại lời giải toàn web cho người mới và làm cách tra nghĩa tiện hơn nút ⓘ; xong hết mới deploy một lượt. Kế hoạch 9 PR đang chờ duyệt. Nguồn chính: Dương Trạch Thập Thư thiên 1 đến 9 (Cổ kim đồ thư tập thành, Nghệ thuật điển quyển 675 đến 677).
- 2026-11-28 · Bố trí nhà theo cung mệnh (`knowledge/phong_thuy/bo_tri.yaml`): chép và dịch thiên 論福元第二, 8 cung, mỗi cung 9 việc; 89 câu Hán đã so từng chữ với bản Wikisource. Chỉ một sách, chưa có sách thứ hai đối chiếu.
- 2026-11-28 · Thế đất (Loan đầu dương trạch) làm thành bảng kiểm 37 câu của Dương Trạch Thập Thư (論宅外形第一), chỉ đếm câu khớp, không chấm điểm. Thước Lỗ Ban chưa làm: Lỗ Ban Kinh chưa có bản công khai, số đo thước ở Việt Nam chưa tìm được sách gốc.
- 2026-11-28 · Phong thủy P0 (đọc kho sách, 1.696 phiếu): chốt 24 sơn chia đều 15 độ, Tý ở giữa chính Bắc; Tam nguyên 180 năm; năm đổi ở Lập Xuân; sao năm bay thuận theo Lạc thư (Hiệp Kỷ Biện Phương Thư quyển 8, 12, 33). Vận 20 năm vẫn ghi suy luận. Anh Quân chốt: chờ tìm được Thẩm Thị Huyền Không Học rồi mới đọc và làm vận bàn, sơn tinh, hướng tinh.
- 2026-11-28 · Cài bộ skill KB 2.0.5 và gói văn phong 1.2.0 vào repo. KB dự án nằm ở `kb/khk/du-an/`, sinh lại bằng `python sources/tools/kb_dong_bo.py --write`; pytest kiểm KB còn khớp repo. Gói quy trình nhóm 1.1.1 không cài (cần PowerShell 7 và nhiều phiên theo vai, dự án đang chạy theo PR).
- 2026-11-27 · Văn khấn lấy lối miền Nam làm gốc, ghi chỗ miền Bắc làm khác. Âm trạch chỉ làm văn khấn tạ mộ, cải táng và thẻ tri thức, không chấm huyệt. Làm Văn khấn trước, Phong thủy sau.
- 2026-11-27 · Nút bấm: mỗi lựa chọn một nút riêng (Sáng, Tối, Tự động; cỡ chữ cũng vậy), không dùng nút xoay vòng.
- 2026-11-26 · Dương Nhận: luận Bát Tự chỉ dùng Nhận của 5 can dương (theo Tử Bình). Nhận can âm chỉ là dòng tham khảo dị bản, không tính điểm. Xem `bt_duong_nhan` trong `sources/doi_chieu.yaml`.
- 2026-11-26 · Sách lệch nhau: lấy cách trùng nhiều sách nhất; lệch nhiều thì suy luận kỹ và ghi lý do (`sources/doi_chieu.yaml`, khóa `rule`).
- 2026-11-26 · Kho sách đã đọc và KB cổ thư để trên máy riêng của chủ dự án, không nằm trong repo. Repo chỉ giữ sổ tổng hợp `sources/doc_sach_tong_hop.json`.
- 2026-11-25 · Chữ Hán trên web có âm đọc và giải nghĩa. Vận năm cả nhà và Hồ sơ người nhà không làm, mỗi người tự xem.
- 2026-11-24 · Web vào bằng mã 6 số để hạn chế người lạ, không coi là bảo mật; mã không ghi vào git. Lịch xem ngày có dạng lịch, xem được theo năm, có chú giải và thang điểm.
- 2026-11-23 · Điểm dị bản khó kiểm chứng: tự kiểm rồi chọn cách có cơ sở nhất, ghi chú dị bản.
- 2026-11-22 · GitHub Actions không chạy được; trước khi merge kiểm tay 4 bước trong `README.md`.
- 2026-11-21 · Tứ hóa giữ bảng theo Tử Vi Đẩu Số Toàn Thư, ghi chú dị bản cho can Canh, Nhâm, Tân.
- 2026-11-21 · Sản phẩm dùng cho gia đình; lời giải chỉ tiếng Việt. KHK là nền, repo khác chỉ học phần hay.

## Điểm còn mở

- **OPEN-001** · Trạng thái: mở · Ảnh hưởng: `skills/khk-tam-thuc/scripts/khk_qimen.py` · Nguồn: đối chiếu sách 2026-11-26. Kỳ Môn: 6 sách chép phép siêu thần tiếp khí, KHK đang theo phép sách bổ; chưa kiểm số ngày khác cục.
- **OPEN-002** · Trạng thái: mở · Ảnh hưởng: `knowledge/cards.yaml` · Nguồn: `knowledge/README.md`. Bản dịch thẻ cổ thư chưa có người hiệu đính.
- **OPEN-003** · Trạng thái: đóng 2026-11-28 · Ảnh hưởng: `knowledge/phong_thuy/huyen_khong.yaml` · Nguồn: Thẩm Thị Huyền Không Học (bản shicihui, bản diancangwang). Vận 20 năm, vận bàn, sơn tinh, hướng tinh, nguyên long, sao thế đã chốt theo một sách này, ghi rõ là một nguồn, một phái. Thành môn, chính thần và linh thần, Ngũ Hoàng và Thái Tuế của năm đã thêm 2026-11-28. Còn mở: sao tháng, thất tinh đả kiếp, tam ban quái; ví dụ "Thái Tuế tịnh lâm" trong sách chưa đọc rõ nên chỉ ghi phương Thái Tuế.
- **OPEN-004** · Trạng thái: đóng 2026-11-29 · Ảnh hưởng: `web/static/phong-thuy.js` (`ptGoto`) · Nguồn: kiểm bản `ec3858a` ngày 29/11/2026, `docs/TRANG_THAI.md` mục 3. Chạm một dòng ở thẻ Kết luận thì mở đúng dòng nhưng tên dòng nằm ngoài màn hình. Đã sửa ở PR #106, lên trong bản `7f4206e`.
- **OPEN-005** · Trạng thái: đóng 2026-11-29 · Ảnh hưởng: `web/static/phong-thuy.css` (`.pt-kl`) · Nguồn: kiểm bản `ec3858a` ngày 29/11/2026, `docs/TRANG_THAI.md` mục 3. Từ 960px trở lên, thẻ Kết luận không dính khi cuộn và lệch xuống 16px. Đã sửa ở PR #106, lên trong bản `7f4206e`.
- **OPEN-006** · Trạng thái: đóng 2026-11-29 · Ảnh hưởng: `web/static/phong-thuy.js` (`ptHouseBar`) · Nguồn: kiểm bản `ec3858a` ngày 29/11/2026, `docs/TRANG_THAI.md` mục 3. Căn mới thêm không có `xay` nên `phi_tinh` trả 422; `6a241f3` cũng bị. Đã sửa ở PR #106, lên trong bản `7f4206e`.
- 2026-11-28: anh Quân duyệt (thẻ, rồi nhắn "chung cư nếu thời nay người ta xem ban công thì cũng nên có chế độ đó"): Phong thủy thêm đá trấn theo thiên 10 論符鎮 (quyển 678), mục tục lệ dân gian nhãn "Tục lệ, chưa có sách" (gương bát quái, bình phong, tỳ hưu, hồ lô, chuông gió, màu hợp mệnh), và chế độ Chung cư với hai nút Theo cửa căn hộ / Theo ban công (ban công là suy luận cho nhà ngày nay).
- 2026-11-28: anh Quân hỏi về trấn mạch, khai mở mạch, chọn trên thẻ "Làm đủ A, B, C" và dặn "muốn xong hết rồi hẵng merge lên": thêm bồi bổ và giữ mạch theo chín sách (`boi_mach.yaml`), thế nước theo Thủy Long Kinh (`the_nuoc.yaml`), Huyền Không bổ sung thành môn, linh chính, lưu niên. Trấn yểm, xây tháp trấn, khai mở long mạch không thấy trong sách đã đọc nên ghi nhãn "Truyền thuyết, chưa có sách". Một nhánh gộp, merge một lượt.
- 2026-11-28: anh Quân chọn trên thẻ "Dồn sức tìm sách Huyền Không", rồi "So thêm sách rồi dựng", rồi "Dựng ngay, chuyển sang Opus": dựng phi tinh Huyền Không theo Thẩm Thị Huyền Không Học ở bước 4 trang Phong thủy, deploy gộp một lần cuối đợt.
- 2026-11-29: anh Quân thấy trang Phong thủy hiển thị nhiều quá, dễ rối; duyệt đề xuất gọn ("Ok đó, làm tiếp các trang khác luôn nhé") và dặn sửa nút Nam, Nữ ở trang Tử Vi, thống nhất cách chọn ngày tháng. Chốt: kết luận lên đầu, bước gập có dòng tóm tắt, mỗi lựa chọn một nút, điều kỵ đi liền cách sửa; mọi chỗ nhập ngày dùng một ô Ngày / Tháng / Năm (`dateBox`); thẻ hướng dẫn chỉ mở sẵn lần đầu. Không bỏ thông tin nào, chỉ đổi chỗ và cho mở dần.
