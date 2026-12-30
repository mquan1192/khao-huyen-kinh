# Sổ nguồn cổ thư KHK

Danh mục các bộ cổ thư mà KHK dựa vào hoặc định dựa vào.

- `works.yaml`: mỗi bộ sách có tên Hán/Việt, môn, người soạn (kèm mức tin cậy), giai đoạn lộ trình, bản công khai đã kiểm, trạng thái.
- Công cụ, chạy trong `rust/`: `cargo run -q -p khk-cong-cu -- kiem` kiểm mọi tệp ở đây; `… -- sinh` ghi lại các tệp sinh; `… -- truc-tuyen` tải lại Wikisource để so từng câu trích.

## Quy ước

1. **Trạng thái nguồn** (theo đúng tinh thần ledger của engine):
   - `PUBLIC_TRANSCRIPTION_LOCATED`: có bản chép công khai đầy đủ hoặc gần đủ.
   - `PUBLIC_TRANSCRIPTION_PARTIAL`: mới có một phần.
   - `PUBLIC_FACSIMILE_LOCATED`: có bản ảnh chụp sách gốc.
   - `SOURCE_LOCATED_ACCESS_RESTRICTED`: biết sách ở đâu nhưng chưa lấy được.
   - `SOURCE_NOT_LOCATED_PUBLIC`: chưa tìm được bản công khai.
2. **Bản chép không phải bản gốc.** Quy tắc chỉ được coi là "khớp nguyên văn" khi đã đối chiếu bản chép; muốn chắc hơn phải đối bản ảnh.
3. **Người soạn**: `established` là được giới nghiên cứu thừa nhận rộng rãi; `traditional` là tương truyền hoặc chỉ đề tên; `uncertain` là chưa rõ.
4. **Trích dẫn trong skill** ghi theo dạng `source_id` + quyển/thiên + nguyên văn ngắn, ví dụ `ziwei_quanshu 卷二 「庚：陽武陰同」`. Không trích dài, không tự sửa chữ; thấy chữ ngờ thì ghi chú, không đoán.
5. **Có nguồn không có nghĩa là chạy được.** Một quy tắc chỉ vào engine/skill sau khi có ca kiểm.

## Đối chiếu chéo giữa các sách

Chủ nhà dặn ngày 2026-11-26: không biết sách nào là chính thống, nên với mỗi bảng tính phải xem các sách chép thế nào, **lấy cách nhiều sách trùng nhất**; khi các sách lệch nhau nhiều thì suy luận kỹ và ghi lý do.

- `doi_chieu.yaml`: mỗi điểm đối chiếu gồm câu hỏi, các cách chép, từng sách đứng về cách nào kèm câu trích nguyên văn, cách KHK chọn và lý do.
- Mỗi sách một phiếu cho một cách. Sách chép lại cả hai cách thì ghi ở cả hai bên; khi đó số phiếu không phân định được và phải có lý do suy luận.
- Sách chưa có bản công khai thì không được tính phiếu (công cụ chặn).
- Đổi phép tính của KHK theo kết quả đối chiếu thì ghi `change: changed` hoặc `added`, và phải có ca kiểm.
- `khk-cong-cu` kiểm cấu trúc (`kiem`), sinh `docs/DOI_CHIEU_SACH.md` (`sinh`), và tải lại Wikisource để kiểm từng câu trích (`truc-tuyen`).

## Chưa định vị được bản công khai (kiểm lại 2026-12-22)

- Chưa có bản chép hay bản ảnh công khai: 子平真詮, 紫微斗數全集, 沈氏玄空學 (bản máy lấy được), 地理辨正疏.
- Có bản ảnh trên Internet Archive, chưa có bản chép: 卜筮正宗 (14 quyển, đã đọc quyển 1–4, 13, 14), 八宅明鏡 (đã đọc quyển thượng và phần luật quyển hạ), 陽宅三要 kèm 地理五訣 (đã đọc quyển 1–3), 羅經透解 (đã đọc phần địa bàn, nhân bàn), 地理辨正直解 (chưa đọc). Chín bộ đọc trọn ngày 2026-12-22 (陽宅愛眾篇, 陽宅大全, 陽宅大成, 玉堂通書, 五要奇書, 諏吉寶鏡圖, 大六壬秘本, 御定六壬直指, bản khắc 紫微斗數全書): mục lục theo tờ ở `kb/khk/du-an/topics/sach-anh-2026-12-22.md`. Bảy bộ đọc trọn ngày 2026-12-30 (bản khắc 淵海子平 năm 1600, 三車一覽命書詳論, 三世相, 羅經解定, 羅經頂門針, 魯班全書, 夢占類考): mục lục theo tờ ở `kb/khk/du-an/topics/sach-anh-2026-12-30.md`. Chữ OCR của các bản này không dùng được, phải đọc ảnh; câu trích chép tay từ ảnh nên phiếu loại này bắt buộc có ghi chú tờ số và `truc-tuyen` bỏ qua.
- 果老星宗 có trên Wikisource dưới tên 張果星宗. ctext.org chặn truy cập tự động từ môi trường làm việc, cần kiểm tay.

## Nguồn ngoài cổ thư

Lịch thiên văn, thư viện đối chiếu và sách Việt ghi ở `du-lieu/so-nguon/nguon_khac.yaml`; trang "Về KHK" của web đọc từ `web/giao-dien/du-lieu/nguon.json` (do `khk-cong-cu -- sinh` ghi, gộp cả `works.yaml`).

Mã nguồn mở đã xem để tham khảo theo yêu cầu của chủ nhà (KHK là nền, chỉ học phần hay, không lấy làm nguồn quy tắc): `FANzR-arch/Numerologist_skills`, `Nhat-Nguyet/nhatnguyet-lunar-ziwei-bazi-numerology`, `hhszzzz/taibu`.

## Thư mục kinh điển (`thu_muc.yaml`)

Khác `works.yaml`: đây là sách nền và sách hay được dẫn của từng môn mà KHK **chưa** trích vào phép tính. Trang "Về KHK" hiện chúng cùng sổ nguồn nhưng không gắn nhãn "Đang trích" hay "Trong sổ nguồn".

- Chỉ ghi sách có trang riêng trên zh.wikisource (`ws`) hoặc zh.wikipedia (`wp`) đã mở kiểm. Sách có tiếng mà chưa kiểm được trang nào thì không ghi.
- Người soạn ghi theo lối thường dẫn; chỗ chỉ đề tên thì viết "Đề…", "Tương truyền…".
- Kiểm cấu trúc: `khk-cong-cu -- kiem`. Thêm sách thì mở tay trang `ws` hoặc `wp` trước khi ghi.
- Khi một sách bắt đầu được trích vào skill, chuyển nó sang `works.yaml` (đủ trường, có bản đã kiểm) và xóa khỏi thư mục.
