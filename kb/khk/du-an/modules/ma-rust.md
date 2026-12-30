# Mã Rust

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/` · State: current

## khk-bat-tu

Bát Tự (Tử Bình): tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, thần sát

- `rust/crates/khk-bat-tu/src/bang.rs`: Bảng chữ của phần bổ sung, sinh từ `bo_sung.py` (chép đúng từng chữ).
- `rust/crates/khk-bat-tu/src/bo_sung.rs`: Phần bổ sung cho lá Bát Tự: nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát. Bản Rust của `bo_sung.py` (theo 三命通會 quyển 1 đến 3); chỉ nêu "an ở đâu", không phán cát hung.
- `rust/crates/khk-bat-tu/src/can_chi.rs`: Can, chi, ngũ hành và cặp can chi, dùng chỉ số (can 0..10, chi 0..12).
- `rust/crates/khk-bat-tu/src/engine.rs`: Các operator Bát Tự của engine KHK (Run22504-28104), chép lại logic từ `*.py`. Bản Python nạp các tệp đó sau khi kiểm SHA-256; bản Rust biên dịch sẵn logic nên không đọc tệp lúc chạy.
- `rust/crates/khk-bat-tu/src/lib.rs`: Bát Tự (Tử Bình): tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, nạp âm, thập nhị trường sinh, tuần không, hợp xung hình hại, thần sát.

## khk-cli

Lệnh `khk`: cùng đầu vào, đầu ra JSON với các CLI Python của skill KHK

- `rust/crates/khk-cli/src/am_lich.rs`: `khk am-lich`: lệnh dò dùng cho bộ ca mẫu, gọi thẳng các hàm âm lịch.
- `rust/crates/khk-cli/src/bat_tu.rs`: `khk bat-tu`: cùng hợp đồng với `bat_tu_cli.py`.
- `rust/crates/khk-cli/src/dich_chung.rs`: Phần chung của `khk luc-hao` và `khk mai-hoa`: cách Python đổi giá trị JSON sang chuỗi, kiểu lỗi của hai CLI (`DichError`, `ValueError` bắt ở `main()`, ngoại lệ không bắt) và tứ trụ từ `cast_time`.
- `rust/crates/khk-cli/src/lib.rs`: Lệnh `khk`: mỗi môn của KHK là một lệnh con.
- `rust/crates/khk-cli/src/lich.rs`: `khk lich`: cùng hợp đồng với `lich_cli.py`.
- `rust/crates/khk-cli/src/luc_hao.rs`: `khk luc-hao`: cùng hợp đồng với `luc_hao_cli.py`.
- `rust/crates/khk-cli/src/mai_hoa.rs`: `khk mai-hoa`: cùng hợp đồng với `mai_hoa_cli.py`.
- `rust/crates/khk-cli/src/main.rs`: Lệnh `khk`: mỗi môn của KHK là một lệnh con.
- `rust/crates/khk-cli/src/py.rs`: Đọc giá trị JSON theo đúng cách các CLI Python của KHK đọc (`float()`, `int()`, `strptime`).
- `rust/crates/khk-cli/src/tam_thuc.rs`: `khk tam-thuc`: cùng hợp đồng với `tam_thuc_cli.py`.
- `rust/crates/khk-cli/src/trach_nhat.rs`: `khk trach-nhat`: cùng hợp đồng với `trach_nhat_cli.py`.
- `rust/crates/khk-cli/src/tri_thuc.rs`: `khk phong-thuy`, `khk van-khan`, `khk the-co-thu`: bản Rust của `phong_thuy_api.py`, `van_khan_api.py` và `cards.py` (crate `khk-tri-thuc`).
- `rust/crates/khk-cli/src/tu_vi.rs`: `khk tu-vi`: cùng hợp đồng với `tuvi_cli.py`.
- `rust/crates/khk-cli/src/van_menh.rs`: `khk van-menh`: cùng hợp đồng với `so_van_menh.py`.

## khk-cong-cu

Công cụ của repo KHK: sinh dữ liệu nhúng từ YAML, kiểm sổ nguồn và kho tri thức

- `rust/crates/khk-cong-cu/src/doi_chieu.rs`: Bảng đối chiếu chéo giữa các sách: kiểm `doi_chieu.yaml` và dựng `docs/DOI_CHIEU_SACH.md`.
- `rust/crates/khk-cong-cu/src/duong.rs`: Chỗ để các tệp nguồn và tệp sinh ra, tính từ gốc repo.
- `rust/crates/khk-cong-cu/src/gia.rs`: Đọc YAML thành [`Value`] giữ thứ tự khóa, lấy giá trị gọn, và ghi JSON đúng kiểu các tệp đã có.
- `rust/crates/khk-cong-cu/src/kb.rs`: Trang KB của dự án (`kb/khk/du-an/`), dựng từ tệp trong repo: mỗi skill một trang, thêm các trang sổ nguồn, đối chiếu, thẻ, văn khấn, phong thủy, mã Rust, web, tài liệu và `INDEX.md`.
- `rust/crates/khk-cong-cu/src/main.rs`: Công cụ của repo KHK: sinh dữ liệu nhúng, kiểm sổ nguồn, thẻ, phong thủy, văn khấn, và kiểm câu trích với Wikisource.
- `rust/crates/khk-cong-cu/src/sinh.rs`: Danh sách tệp sinh từ dữ liệu gốc: ghi lại, hoặc kiểm tệp đã commit còn khớp.
- `rust/crates/khk-cong-cu/src/so_nguon.rs`: Sổ nguồn cổ thư: kiểm `works.yaml`, `thu_muc.yaml`, bằng chứng của từng nguồn, và dựng `nguon.json` cho trang `Về QMystic`.
- `rust/crates/khk-cong-cu/src/tri_thuc.rs`: Kiểm kho tri thức: thẻ cổ thư, phong thủy, văn khấn, Lục Nhâm.
- `rust/crates/khk-cong-cu/src/truc_tuyen.rs`: Tải lại trang Wikisource, kiểm từng câu trích trong kho dữ liệu còn đúng nguyên văn.
- `rust/crates/khk-cong-cu/src/tu_dien.rs`: Từ điển và bảng chữ Hán: kiểm hai tệp YAML ở `du-lieu/tu-dien`, dựng JSON cho giao diện.
- `rust/crates/khk-cong-cu/src/yaml.rs`: Đọc YAML thành [`Value`] giữ thứ tự khóa. `serde-saphyr` chỉ đọc vào kiểu có sẵn, không có kiểu giá trị chung; `serde_json::Value` thì sắp lại khóa, nên crate này có kiểu riêng.

## khk-dich

Lõi quẻ Dịch dùng chung cho Lục Hào và Mai Hoa: 8 quái, 64 quẻ bát cung, nạp giáp, thế ứng, lục thân

- `rust/crates/khk-dich/src/lib.rs`: Lõi quẻ Dịch dùng chung cho Lục Hào và Mai Hoa (KHK).
- `rust/crates/khk-dich/src/luc_hao_sau.rs`: Lục Hào, phần xét sâu theo Tăng San Bốc Dịch (增刪卜易) và Bốc Phệ Chính Tông (卜筮正宗): tiến thoái thần, ám động, nhật phá, phản ngâm, phục ngâm, quái thân ở hào ẩn, các ngày có thể ứng.
- `rust/crates/khk-dich/src/ten_que.rs`: Tên 64 quẻ theo 八宮. Bảng cố định, đã khớp bản Python (KHK v2.0.1-python).

## khk-giao-dien

Dựng HTML của giao diện mới QMystic (bản D): bộ dựng HTML thoát chữ mặc định, khung trang, các màn

- `rust/crates/khk-giao-dien/src/bieu_mau.rs`: Biểu mẫu và phần chung của các trang tra cứu (Hỏi một việc, Công cụ khác): ô nhập dựng từ bảng khai báo (như `FORMS` của bản cũ), nút Tính và Điền ví dụ, ghi chú nguồn, dữ liệu JSON thô.
- `rust/crates/khk-giao-dien/src/chon_ngay.rs`: Chọn ngày (`/chon-ngay`): biểu mẫu chọn việc, người liên quan (vai, ngày sinh dương lịch), hướng lưng nhà, khoảng tháng; kết quả (đoạn HTML của `POST /phan/chon-ngay`) gồm tóm tắt, chú giải năm mức, ngày tốt nhất, tục lệ Việt, lịch từng tháng có điểm và màu theo mức, và bảng chi tiết của từng ngày (thần tốt xấu, hợp xung tuổi, tục lệ, giờ dùng được, giờ hoàng đạo, tháng đại lợi của lễ cưới).
- `rust/crates/khk-giao-dien/src/cong_cu.rs`: Công cụ khác (`/cong-cu`, bản D2): mọi môn của `GET /api/mon` không có trang riêng. Mỗi công cụ một thẻ chọn (Lục Hào, Mai Hoa, Tam Thức, Lịch tiết khí, thẻ cổ thư), biểu mẫu dựng từ bảng khai báo và mô tả của `/api/mon`, thẻ hướng dẫn riêng; kết quả hiện ở cột bên phải. Các môn đã có trang riêng (Tử Vi, Bát Tự, Sổ vận mệnh, Trạch Nhật) có liên kết ở cuối trang.
- `rust/crates/khk-giao-dien/src/dung_chung.rs`: Hàm nhỏ dùng chung cho các màn Chọn ngày, Lịch, Văn khấn: đọc trường JSON, ngày trong tháng, rút gọn giờ, bỏ mã nguồn trong câu, tách mã máy khỏi ghi chú của engine.
- `rust/crates/khk-giao-dien/src/giai_nghia.rs`: Thẻ "Hướng dẫn và giải nghĩa" của mọi trang và mọi công cụ: đây là gì, cách dùng, đọc kết quả, từ hay gặp. Mỗi tính năng mới phải có một thẻ (test `moi_trang_co_the_huong_dan` của khk-web kiểm từng trang).
- `rust/crates/khk-giao-dien/src/hoi.rs`: Hỏi một việc (`/hoi`, bản D2): gieo một quẻ cho việc đang hỏi, bằng Mai Hoa (theo giờ hoặc theo số), Lục Hào (sáu số của sáu lần gieo, có nút gieo bằng ba đồng xu) Đại Lục Nhâm (theo giờ hỏi) hoặc Tiểu Lục Nhâm (bấm nhanh). Biểu mẫu gửi tới `POST /phan/{mai-hoa,luc-hao,luc-nham,bam-nhanh}`; kết quả (xem [`crate::que`], [`crate::luc_nham`]) chèn vào cột bên phải.
- `rust/crates/khk-giao-dien/src/hop_tuoi.rs`: Hợp tuổi (`/hop-tuoi`): so tuổi hai người cho việc cưới hoặc làm ăn. Biểu mẫu gửi tới `POST /phan/hop-tuoi`; ngày sinh chỉ nằm trong thân yêu cầu, trình duyệt nhớ ở máy (`hop-tuoi.js`).
- `rust/crates/khk-giao-dien/src/html.rs`: Bộ dựng HTML nhỏ: mọi chữ và mọi giá trị thuộc tính được thoát (`& < > " '`) khi ghi; chèn HTML thô phải gọi [`Html::chen_html_khong_thoat`] (tên dài có chủ ý, để dễ soát).
- `rust/crates/khk-giao-dien/src/huong_dan.rs`: Thẻ hướng dẫn của Hỏi một việc và Công cụ khác: "Cách đọc" và "Đọc theo thứ tự nào" cạnh kết quả, lời sách đi kèm. Thẻ trên biểu mẫu nằm ở [`crate::giai_nghia`]. Nội dung giữ nguyên từ `huong-dan.js`.
- `rust/crates/khk-giao-dien/src/khoa_hoc/nang_gio.rs`: Nắng và gió thật theo tám hướng nhà: hoa nắng, hoa gió, cột theo giờ và theo tháng, hình mặt trời đi quanh nhà, và tấm nhỏ đặt cạnh Bát Trạch ở trang Phong thủy.
- `rust/crates/khk-giao-dien/src/khoa_hoc/nghien_cuu.rs`: Nghiên cứu nói gì: thẻ theo từng môn (có cơ sở, không ủng hộ, chưa ai kiểm) và bốn biểu đồ ví dụ.
- `rust/crates/khk-giao-dien/src/khoa_hoc/phieu.rs`: Phiếu xem nhà: mười hai mục tự kiểm, chấm Ổn / Cần hỏi / Không ổn cho tối đa ba căn. Kết quả chỉ nằm trong `localStorage` của máy người dùng (`khoa-hoc.js`), không gửi đi.
- `rust/crates/khk-giao-dien/src/khoa_hoc/thu_mu.rs`: Thử mù lá số: mười hai câu, mỗi câu một lời của lá số thật trộn với bốn lời của lá số khác. Người làm chọn lời giống mình nhất rồi xem mình trúng nhiều hơn đoán mò không.
- `rust/crates/khk-giao-dien/src/khoa_hoc.rs`: Khoa học (`/khoa-hoc`): số đo và nghiên cứu đặt cạnh lời sách, không cộng thành một điểm chung.
- `rust/crates/khk-giao-dien/src/khung.rs`: Khung trang dùng chung cho mọi trang (bản D2): `<head>` (chỉ liên kết tệp, hợp CSP), thanh trên (logo, `QMystic`, thanh điều hướng kính lỏng hiện từ 1024 px, nút bánh răng mở bảng cài đặt), trời sao, cực quang, `<main>`, thanh dưới kính lỏng (dưới 1024 px, bốn mục và "Thêm"), bảng "Thêm", bảng cài đặt và popover giải nghĩa. Giọt kính nằm trong mục đang mở; chuyển trang trượt nó sang mục mới.
- `rust/crates/khk-giao-dien/src/khuon_mat.rs`: Bản đồ khuôn mặt (`/khuon-mat`): vùng nào trên mặt ứng với tuổi nào, cung nào theo hai sách tướng (`du-lieu/tri-thuc/tuong_phap/khuon_mat.yaml`). Chỉ tra vị trí, không chép lời đoán.
- `rust/crates/khk-giao-dien/src/la_so/bat_tu.rs`: Thẻ Bát Tự: bốn trụ (thập thần, can chi, hành, nạp âm, Trường Sinh, tuần không, tàng can), hợp xung, thần sát (Dương Nhận chỉ can dương; Nhận can âm ở mục Tham khảo, không tính điểm), đại vận, năm đang xem. Giữ nội dung của `renderBatTu` và `batTuHelp` (`app-render.js`), `battuDoc` (`huong-dan.js`).
- `rust/crates/khk-giao-dien/src/la_so/giai.rs`: Tra từ điển thuật ngữ ở máy chủ (`web/giao-dien/du-lieu/tu-dien.json`, cùng tệp trình duyệt tải khi chạm): chỉ gạch chấm những chữ có trong từ điển, và in lời thường của ô, của sao trong bảng giải thích từng ô (như `plainOf` của `huong-dan.js`).
- `rust/crates/khk-giao-dien/src/la_so/huong_dan.rs`: Lời hướng dẫn của trang Lá số, giữ nguyên chữ của `huong-dan.js` (`HELP["la-so"]`, `HELP_TAB`, `HELP_DOC`, `DOC_SAI`, `DOC_Q`).
- `rust/crates/khk-giao-dien/src/la_so/khong_gio.rs`: Kết quả khi không rõ giờ sinh: Bát Tự với ba trụ năm, tháng, ngày. Tử Vi và Sổ vận mệnh phải có giờ nên chỉ có lời giải thích và nút nhập giờ.
- `rust/crates/khk-giao-dien/src/la_so/luu.rs`: Phần "Lưu vào sổ" ở đầu kết quả lá số. HTML giống nhau với mọi người xem; CSS chọn phần của khách hay của người đã đăng nhập, `la-so.js` gửi `POST /api/so-cua-toi`.
- `rust/crates/khk-giao-dien/src/la_so/mod.rs`: Trang Lá số (`/la-so`, bản D2): nhập ngày giờ sinh một lần, xem Tử Vi, Bát Tự, Sổ vận mệnh; hướng dẫn đọc theo thứ tự; xuất Markdown. Nội dung giữ như bản cũ (`app-laso.js`, `app-render.js`, `huong-dan.js`, `xuat-md.js`), trình bày lại theo D2.
- `rust/crates/khk-giao-dien/src/la_so/nhap.rs`: Biểu mẫu ngày giờ sinh của trang Lá số: đọc, kiểm, dựng dữ liệu gửi cho Tử Vi, Bát Tự, Sổ vận mệnh đúng như `submitLaSo` của `app-laso.js`.
- `rust/crates/khk-giao-dien/src/la_so/so_md.rs`: Markdown tối giản cho Sổ vận mệnh (như `renderMd` của `app-render.js`): tiêu đề, danh sách, bảng, chữ đậm, mã, trích dẫn. Mọi chữ được thoát; không chèn HTML thô. `gap`: mỗi mục lớn (tiêu đề cấp 2) thành một khối gập được, đóng sẵn.
- `rust/crates/khk-giao-dien/src/la_so/tu_vi.rs`: Thẻ Tử Vi: lá số 12 ô (4×4, thiên bàn ở giữa), bảng giải thích từng ô, ba cách xem (Gọn, Đủ sao, Đọc từng ô), chú thích, hai thẻ hướng dẫn và hai phần chỉ từng bước. Giữ nội dung của `renderTuVi` (`app-render.js`), `palaceCard`, `tuviTour`, `tuviDoc` (`huong-dan.js`); bố cục theo D2.
- `rust/crates/khk-giao-dien/src/lib.rs`: Giao diện mới của `QMystic` (bản D2: kính lỏng dưới trời sao, bố cục gần bản cũ), dựng sẵn ở máy chủ.
- `rust/crates/khk-giao-dien/src/lich.rs`: Lịch (`/lich`): lịch tháng âm dương và lịch năm, dựng từ `POST /api/lich-thang`. Không có dữ liệu cá nhân nên chuyển tháng bằng liên kết thường (`/lich?thang=2027-01`, `/lich?nam=2027`) và chọn ngày bằng `?ngay=2027-01-15`; JavaScript chỉ làm cho việc chọn ngày tức thì (mọi ngày của tháng có sẵn bảng chi tiết trong trang).
- `rust/crates/khk-giao-dien/src/luc_nham.rs`: Kết quả Đại Lục Nhâm của Hỏi một việc: bàn mười hai cung (Ngọ ở trên, Tý ở dưới) có ba truyền ở giữa, bốn khóa, sáu bước đọc kèm câu sách, các khóa mà bàn trúng, nút chỉ từng ô.
- `rust/crates/khk-giao-dien/src/man_cho.rs`: Khung chờ của các trang chưa dựng: tiêu đề và một dòng ngắn, không có dữ liệu mẫu. Các chặng R4b–R4e thay bằng trang thật.
- `rust/crates/khk-giao-dien/src/mong_diem.rs`: Mộng và điềm (`/mong-diem`): tra điềm mộng theo 周公解夢 và điềm lạ theo giờ theo 玉匣記. Hai biểu mẫu gửi tới `POST /phan/giai-mong` và `POST /phan/diem-la`; thứ đã tìm không nằm trong địa chỉ trang.
- `rust/crates/khk-giao-dien/src/ngay.rs`: Ngày dương lịch dạng `YYYY-MM-DD`: đọc, thứ trong tuần, cách viết `dd/mm/yyyy`.
- `rust/crates/khk-giao-dien/src/nhac_ngay.rs`: Nhắc ngày (`/nhac-ngay`): chọn mùng 1, rằm, Tết và lễ, giỗ, ngày tốt; xem trước rồi tải tệp lịch `.ics` cho điện thoại. Xem trước gửi tới `POST /phan/nhac-ngay`; nút tải gửi thẳng cùng biểu mẫu tới `POST /phan/nhac-ngay-tep`. Tên người được giỗ chỉ nằm trong thân yêu cầu.
- `rust/crates/khk-giao-dien/src/o_ngay.rs`: Ô ngày dùng chung: một khung chứa ba ô Ngày / Tháng / Năm (hoặc hai ô cho ngày giỗ). `web/giao-dien/ngay.js` thêm nút mở lịch, tự sang ô kế và lời báo tiếng Việt; không có JavaScript thì các ô vẫn gõ và gửi được.
- `rust/crates/khk-giao-dien/src/phan.rs`: Đoạn HTML cho `POST /phan/<ten>`: biểu mẫu gửi bằng `fetch` nhận đoạn này và chèn vào trang; không có JavaScript thì máy chủ trả cả trang có đoạn này ở chỗ kết quả.
- `rust/crates/khk-giao-dien/src/phong_thuy/bep.rs`: Tấm "Cửa, phòng, bếp" của bước ba và đoạn `POST /phan/phong-thuy-bep`: ba chỗ theo Dương Trạch Tam Yếu, bếp, giường, bàn thờ theo mệnh và các thế nhà nên tránh theo Bát Trạch Minh Kính.
- `rust/crates/khk-giao-dien/src/phong_thuy/chung.rs`: Hàm và bảng dùng chung của màn Phong thủy: đọc trường JSON, định dạng số kiểu Việt, tám cung, nhãn sao, ghi chú "Suy luận" của công cụ.
- `rust/crates/khk-giao-dien/src/phong_thuy/doan.rs`: Đoạn kết quả của `POST /phan/phong-thuy`: từng phần mang `data-o="<chỗ>"` (`t1`–`t5` dòng tóm tắt của năm bước, `sao` tên sao tám phương cho vòng la bàn và ô chọn phương, `kl` thẻ Kết luận, `s1`, `s2`, `do`, `van`, `nien`, `hk`, `s5`). JavaScript chuyển mỗi phần vào chỗ `#pt-o-<chỗ>` của trang; không có JavaScript thì các phần hiện liền nhau, mỗi phần có tiêu đề riêng.
- `rust/crates/khk-giao-dien/src/phong_thuy/quet.rs`: Tự tìm thuật ngữ trong một đoạn chữ (như `data-gloss-scan` của bản cũ): lần đầu mỗi thuật ngữ xuất hiện trong đoạn thì thành nút gạch chấm mở giải nghĩa. Chỉ tìm tên có từ hai chữ trở lên và không có ngoặc (tên một chữ dễ khớp nhầm); tên trùng ở nhiều nhóm thì lấy mục của nhóm Phong thủy. Danh sách tên lấy từ `web/giao-dien/du-lieu/tu-dien.json`, đọc một lần.
- `rust/crates/khk-giao-dien/src/phong_thuy/tests.rs`: Thoát chữ trong các hàm dựng của màn Phong thủy.
- `rust/crates/khk-giao-dien/src/phong_thuy/thuoc.rs`: Đoạn kết quả của `POST /phan/phong-thuy-thuoc`: số đo rơi vào cung nào trên Thước Lỗ Ban (như `ptThuoc` của bản cũ). Sách không ghi thước thợ dài bao nhiêu cm, nên đo bằng cm thì người dùng tự cho độ dài thước thợ; trang không chọn sẵn.
- `rust/crates/khk-giao-dien/src/phong_thuy/trang.rs`: Trang `GET /phong-thuy`: biểu mẫu năm bước của bản cũ (người ở, hướng nhà, trong và ngoài nhà, thời vận, tổng hợp), thẻ Kết luận, các danh mục không có dữ liệu cá nhân (thế đất, trong nhà, sông rạch, bồi bổ và giữ mạch, Thước Lỗ Ban) và vòng 24 sơn. Kết quả tính đi bằng `POST /phan/phong-thuy` (xem [`super::doan`]); JavaScript chuyển từng phần của đoạn vào chỗ của nó trong các bước.
- `rust/crates/khk-giao-dien/src/phong_thuy/vao.rs`: Đọc biểu mẫu Phong thủy (`POST /phan/phong-thuy`) và lập thân yêu cầu cho các phép tính, như bản cũ gửi `POST /api/phong-thuy` và `POST /api/bat-trach`. Hàm thuần, không tính gì.
- `rust/crates/khk-giao-dien/src/phong_thuy/xuat.rs`: Tờ tổng hợp để lưu: tệp .md và bản in (như `ptBlocks`, `ptMd`, `ptPrint` của bản cũ). Máy chủ dựng sẵn cả hai trong đoạn kết quả (thẻ `<template>`); JavaScript chỉ tải tệp hoặc gọi lệnh in.
- `rust/crates/khk-giao-dien/src/phong_thuy.rs`: Màn Phong thủy (`/phong-thuy`, bản D2): toàn bộ phần phong thủy của bản cũ (`phong-thuy.js`) theo thứ tự cũ, năm bước từ trên xuống cho việc mua nhà, xem hướng nhà, sửa nhà:
- `rust/crates/khk-giao-dien/src/que.rs`: Kết quả Mai Hoa và Lục Hào của "Hỏi một việc": hình quẻ chủ và quẻ biến (vạch động màu đỏ), Thể và Dụng, quẻ hỗ; với Lục Hào là bảng sáu hào (lục thần, lục thân, nạp giáp, thế ứng, ghi chú theo tháng ngày gieo), quái thân, dụng thần và phục thần. Bản chữ đầy đủ do máy dựng nằm dưới, gập sẵn.
- `rust/crates/khk-giao-dien/src/so_cua_toi.rs`: Sổ của tôi (`/so-cua-toi`): lá số đã lưu theo tài khoản. HTML giống nhau với mọi người xem, không có dữ liệu của ai; `so.js` lấy sổ từ `GET /api/so-cua-toi`. Trang này không nằm trong [`crate::Man`] nên không có trong menu và `sitemap.xml`; máy chủ giữ `noindex`.
- `rust/crates/khk-giao-dien/src/tam_thuc.rs`: Kết quả Tam Thức của "Công cụ khác": bàn Kỳ Môn chín cung (Nam ở trên, Bắc ở dưới; thiên bàn, địa bàn, sao, cửa, thần, cách; nhãn Trực phù, Trực sử), thẻ "Cách đọc bàn Kỳ Môn" và "Đọc theo thứ tự nào" của bản cũ kèm lời sách và nút chỉ từng ô; Thái Ất và Thất Chính hiện câu tóm tắt và dữ liệu JSON như bản cũ.
- `rust/crates/khk-giao-dien/src/tieu_luc_nham.rs`: Kết quả Tiểu Lục Nhâm (thẻ "Bấm nhanh" của Hỏi một việc): sáu cung, dấu tháng, ngày, giờ đang đếm tới, câu sách của cung cuối.
- `rust/crates/khk-giao-dien/src/tim_kiem.rs`: Phần đầu trang cho công cụ tìm kiếm và khi chia sẻ liên kết: tiêu đề, lời mô tả, Open Graph, dữ liệu có cấu trúc (JSON-LD). Open Graph và JSON-LD cần địa chỉ công khai nên chỉ có khi máy chủ khai báo ([`BoiCanh::voi_dia_chi`]). Địa chỉ chuẩn (canonical) gửi bằng header `Link`, do `khk-web` ghi.
- `rust/crates/khk-giao-dien/src/trang_chu.rs`: Trang chủ (`/`, bản D2): huy hiệu âm dương và tên 考玄經 của bản cũ (chạm chữ để xem nghĩa); thẻ Hôm nay (ngày dương, âm lịch, can chi, ngày hoàng đạo hay hắc đạo, vòng 12 giờ hoàng đạo); sáu ô có hình động của bản cũ với icon nét (chữ Hán của ô chỉ hiện khi rê chuột, đưa tiêu điểm hoặc giữ tay); mục "Trong ngày": tứ trụ, tiết khí, quẻ giờ, Kỳ Môn giờ, ô Ngày (nên làm, kiêng), sắp tới (rằm, mùng một, tiết) kèm văn khấn.
- `rust/crates/khk-giao-dien/src/tu_dien.rs`: Từ điển (`/tu-dien`, bản D2): toàn bộ thuật ngữ dựng sẵn ở máy chủ (nhóm, lời thường, lời sách, nguồn) và bảng chữ Hán (âm Hán Việt, nghĩa). Ô tìm (không phân biệt dấu), nút lọc nhóm và bộ đếm do `tu-dien.js` lo; không có JavaScript thì cả danh sách vẫn đọc được.
- `rust/crates/khk-giao-dien/src/van_khan.rs`: Văn khấn (`/van-khan`): danh sách 20 lễ theo nhóm và trang một lễ (`/van-khan?bai=<mã>&ngay=<yyyy-mm-dd>`): bài khấn đã điền ngày âm và can chi, sắm lễ theo miền, trình tự, ghi chú, chỗ các bản khác nhau, nguồn.
- `rust/crates/khk-giao-dien/src/ve.rs`: Về `QMystic` (`/ve`, bản D2): giới thiệu, các mục của trang, con số của sổ đọc sách, cách làm, toàn bộ thư tịch chia theo môn (lọc bằng nút, `ve.js`) và các nhóm nguồn khác, liên kết GitHub nhỏ ở cuối.

## khk-lich

Lịch KHK: 24 tiết khí (bảng JPL DE440s), tứ trụ, khoảng cách tới tiết

- `rust/crates/khk-lich/src/am_lich.rs`: Âm lịch Việt Nam (UTC+7), bản Rust của `vn_lunar.py`.
- `rust/crates/khk-lich/src/lib.rs`: Lịch KHK: 24 tiết khí, tháng tiết, tứ trụ (Bát Tự) và khoảng cách tới tiết.
- `rust/crates/khk-lich/src/thoi_gian.rs`: Ngày giờ dân sự không múi giờ, tính bằng micro giây kể từ 1970-01-01 00:00.

## khk-ngon-ngu

Dịch trang và đoạn HTML của QMystic sang tiếng Anh, tiếng Nhật bằng bảng câu (du-lieu/ngon-ngu)

- `rust/crates/khk-ngon-ngu/src/bang.rs`: Bảng câu, đọc một lần từ các tệp `du-lieu/ngon-ngu/*.tsv` nhúng lúc build.
- `rust/crates/khk-ngon-ngu/src/chu.rs`: Dịch một đoạn chữ: tra cả đoạn, tách câu, khớp câu mẫu, tách vế, ghép tên riêng.
- `rust/crates/khk-ngon-ngu/src/html.rs`: Đi qua HTML do `khk-giao-dien` dựng (thẻ đóng đủ, giá trị thuộc tính luôn trong nháy kép) và dịch phần chữ. Mọi chữ dịch được thoát lại trước khi ghi.
- `rust/crates/khk-ngon-ngu/src/lib.rs`: Tiếng Anh và tiếng Nhật cho `QMystic`.

## khk-tam-thuc

Tam Thức KHK: Kỳ Môn Độn Giáp (siêu thần tiếp khí), Thái Ất 歲計, Thất Chính Tứ Dư

- `rust/crates/khk-tam-thuc/src/ky_mon.rs`: Kỳ Môn Độn Giáp: địa bàn và bảng cục của engine, thiên bàn, cửu tinh, bát môn, bát thần (phép 轉盤).
- `rust/crates/khk-tam-thuc/src/ky_mon_cuc.rs`: Kỳ Môn: định tiết cho từng khối 15 ngày theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏).
- `rust/crates/khk-tam-thuc/src/lib.rs`: Tam Thức KHK: Kỳ Môn Độn Giáp (siêu thần tiếp khí), Đại Lục Nhâm, Thái Ất 歲計, Thất Chính Tứ Dư.
- `rust/crates/khk-tam-thuc/src/luc_nham.rs`: Đại Lục Nhâm (大六壬): bốn khóa, ba truyền, mười hai thiên tướng, nguyệt tướng, ngày và đêm.
- `rust/crates/khk-tam-thuc/src/luc_nham_hoan_canh.rs`: Các khóa thể Đại Lục Nhâm cần thêm mùa, năm, tháng, bản mệnh hoặc hành niên (六壬大全 quyển 7 đến 10).
- `rust/crates/khk-tam-thuc/src/so.rs`: Phép tính số thực theo đúng cách Python làm (`%`, `//`, `round`), để kết quả trùng từng bit.
- `rust/crates/khk-tam-thuc/src/thai_at.rs`: Thái Ất 歲計 theo 太乙金鏡式經 (王希明, bản 四庫全書).
- `rust/crates/khk-tam-thuc/src/that_chinh.rs`: Thất Chính Tứ Dư: vị trí 七政 và 羅 計 孛 trên hoàng đạo, 二十八宿, 十二次 và cung theo sách.

## khk-trach-nhat

Trạch Nhật KHK: chọn ngày giờ theo 欽定協紀辨方書 (chuỗi operator engine run 42854)

- `rust/crates/khk-trach-nhat/src/chon_ngay.rs`: Xét từng ngày và tìm ngày: bản Rust của chuỗi operator mà gate `practical_source_operator_gate_p1` gọi qua `search_dates_safe`: `planner_search_j3` → `planner_core_j3` → `future_date_api_d3` (`action_evaluator_d3`, `date_decision_d2` gồm `balance_resolver_d2`, `adjudicator_d2`, `formal_ranker_d2`), `compatibility_envelope_j2` (`personal_time_compat_j2`, `site_action_compat_j2`), `user_constraints_j3`, `hour_table_j1` (bảng giờ quyển 32 đã kiểm, hoặc `hour_selector_d3`).
- `rust/crates/khk-trach-nhat/src/du_lieu.rs`: Bảng của engine (YAML trong `artifact/ENGINE`), đã đổi sang `data/xjbf.json` bởi `sinh_trach_nhat.py` và nhúng vào tệp chạy.
- `rust/crates/khk-trach-nhat/src/lib.rs`: Trạch Nhật KHK: tìm ngày giờ cho một việc theo 欽定協紀辨方書.
- `rust/crates/khk-trach-nhat/src/mui_gio.rs`: Múi giờ theo `zoneinfo.ZoneInfo` của Python, đủ cho engine Trạch Nhật.
- `rust/crates/khk-trach-nhat/src/than_sat.rs`: Thần sát của một ngày: bản Rust của `CURRENT_RUN21354/XJBF/unified_factor_engine_d1.py` (`UnifiedXJBFFactorEngineD1.generate`) và `CURRENT_RUN21454/XJBF/special_context_engine_d1.py` (伏日, 社日, 土王用事 theo các profile mặc định của planner J3).
- `rust/crates/khk-trach-nhat/src/thien_van.rs`: Lịch của engine: kinh độ Mặt Trời từ bảng tiết khí JPL (shim thay `swisseph`), tháng tiết lúc trưa, và thời điểm giao các tiết mốc trong năm.

## khk-tri-thuc

Tri thức KHK: phong thủy (24 sơn, Huyền Không, Bát Trạch, Thước Lỗ Ban), văn khấn, thẻ cổ thư

- `rust/crates/khk-tri-thuc/src/api.rs`: Hai API mỏng của web: `POST /api/phong-thuy` (`phong_thuy_api.py`) và `POST /api/van-khan` (`van_khan_api.py`). Kiểm trường, gọi hàm tri thức, đổi lỗi.
- `rust/crates/khk-tri-thuc/src/du_lieu.rs`: Dữ liệu nhúng: JSON sinh từ YAML bởi `khk-cong-cu -- sinh` (`cargo test` kiểm khớp).
- `rust/crates/khk-tri-thuc/src/lib.rs`: Tri thức KHK: phong thủy, văn khấn, thẻ cổ thư.
- `rust/crates/khk-tri-thuc/src/nhac_ngay.rs`: Nhắc ngày: mùng 1, rằm, Tết và lễ, giỗ, ngày tốt đã chọn, xuất ra tệp lịch `.ics` (RFC 5545) cho lịch điện thoại, kèm bài văn khấn.
- `rust/crates/khk-tri-thuc/src/phong_thuy/cua_bep.rs`: Cửa, phòng chính, bếp theo 陽宅三要, bếp, giường, bàn thờ theo mệnh và các thế nhà nên tránh theo 八宅明鏡. Chỉ kể lời sách, không chấm nhà. Không có trong `/api`.
- `rust/crates/khk-tri-thuc/src/phong_thuy/huyen_khong.rs`: Huyền Không phi tinh theo Thẩm Thị Huyền Không Học (tttkh), dữ liệu ở `huyen_khong.yaml`; sao tháng (月紫白). Bản Rust của phần `phi_tinh` trong `phong_thuy.py`.
- `rust/crates/khk-tri-thuc/src/phong_thuy/lo_ban.rs`: Thước Lỗ Ban theo Lỗ Ban Kinh, Sự Lâm Quảng Ký, Dương Trạch Thập Thư.
- `rust/crates/khk-tri-thuc/src/phong_thuy/mod.rs`: Phong thủy: 24 sơn, Tam nguyên cửu vận, sao năm (Tử Bạch), Bát Trạch, phi tinh Huyền Không, Thước Lỗ Ban. Khung tra cứu, không chấm nhà.
- `rust/crates/khk-tri-thuc/src/phong_thuy/xem_nha.rs`: `xem_nha`: gộp các bước Bát Trạch cho một căn nhà (người ở, hướng, cửa, bếp, phòng, thế đất, trong nhà, thế nước), kèm cách sửa có sách và tục lệ (nhãn chưa có sách).
- `rust/crates/khk-tri-thuc/src/py.rs`: Phép tính và cách in theo đúng Python, để kết quả trùng từng bit với bản gốc.
- `rust/crates/khk-tri-thuc/src/tap_chiem.rs`: Điềm mộng (周公解夢), điềm lạ theo giờ và Tiểu Lục Nhâm (玉匣記). Chỉ tra và đếm, không luận thêm.
- `rust/crates/khk-tri-thuc/src/the_co_thu.rs`: Thẻ tri thức cổ thư (`du-lieu/tri-thuc/cards.yaml`): tra theo sao, thập thần; kiểm cấu trúc.
- `rust/crates/khk-tri-thuc/src/van_khan.rs`: Văn khấn KHK: điền sẵn bài khấn (ngày âm, can chi, Hành khiển) và liệt kê các lễ.

## khk-tu-vi

Tử Vi Đẩu Số KHK: lá số gốc, sao phụ, độ sáng, đại hạn và lưu niên theo engine Run4304-6404

- `rust/crates/khk-tu-vi/src/can_chi.rs`: Can, chi và phép đếm cung. Chi là chỉ số 0 (Tý) .. 11 (Hợi); can là 0 (Giáp) .. 9 (Quý).
- `rust/crates/khk-tu-vi/src/do_sang.rs`: Độ sáng sao (廟旺) theo bảng 7 bậc của Toàn Thư quyển 2, bản Rust của `quanshu_brightness.py`.
- `rust/crates/khk-tu-vi/src/dong_co.rs`: Các toán tử Tử Vi của engine niêm phong, chuyển nguyên logic sang Rust.
- `rust/crates/khk-tu-vi/src/la_so.rs`: Lập lá số và dựng JSON đầu ra, theo `build()` của `tuvi_cli.py`.
- `rust/crates/khk-tu-vi/src/lib.rs`: Tử Vi Đẩu Số KHK: lá số gốc tất định, bản Rust của `tuvi_cli.py`.
- `rust/crates/khk-tu-vi/src/sao_phu.rs`: Tạp diệu và các vòng sao an ngoài engine, bản Rust của `sao_phu.py`.
- `rust/crates/khk-tu-vi/src/ten.rs`: Tên tiếng Việt và lời lưu ý, giống các bảng trong `tuvi_cli.py`.

## khk-van-menh

Sổ vận mệnh cá nhân: ghép lá Tử Vi, Bát Tự, lời sách và nhật ký

- `rust/crates/khk-van-menh/src/lib.rs`: Sổ vận mệnh cá nhân KHK: bản Rust của `so_van_menh.py`.
- `rust/crates/khk-van-menh/src/markdown.rs`: Sổ Markdown cho người đọc (`render_md` của bản Python): mã máy đổi thành lời thường, can chi đọc tiếng Việt kèm chữ Hán, ngày viết dd/mm/yyyy. Chỉ đổi cách viết; số liệu giữ như JSON.
- `rust/crates/khk-van-menh/src/nhat_ky.rs`: Nhật ký: đọc (`_journal`) và đặt cạnh vận hạn đang chạy (`_align`), không chấm điểm.
- `rust/crates/khk-van-menh/src/py.rs`: Cách Python đọc và in giá trị JSON mà Sổ vận mệnh cần: `str()`, `repr()`, `bool()`, `strip()`, `strptime(..., "%Y-%m-%d")`.
- `rust/crates/khk-van-menh/src/the.rs`: Chọn thẻ lời sách hợp với lá số (`_cards` của bản Python).

## khk-web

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
- `rust/crates/khk-web/src/xu_ly/so_cua_toi.rs`: `/api/so-cua-toi`: đọc và sửa sổ của người đang đăng nhập (xem [`crate::so`]). Chỉ có khi máy chủ khai báo đăng nhập.
- `rust/crates/khk-web/src/xu_ly/tim_kiem.rs`: Công cụ tìm kiếm: trang nào được đưa vào kết quả tìm kiếm, địa chỉ chuẩn, `/robots.txt`, `/sitemap.xml`.
- `rust/crates/khk-web/src/xu_ly.rs`: Xử lý một yêu cầu HTTP như `Handler` của `server.py`: định tuyến theo đường dẫn thô (không giải mã `%`), mã truy cập, giới hạn tần suất, CORS, header bảo mật, tệp tĩnh và API tính. Các trang ở mô-đun con [`giao_dien`].
