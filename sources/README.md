# Sổ nguồn cổ thư KHK

Danh mục các bộ cổ thư mà KHK dựa vào hoặc định dựa vào. Nằm ngoài `artifact/`, không đổi gói niêm phong.

- `works.yaml`: mỗi bộ sách có tên Hán/Việt, môn, người soạn (kèm mức tin cậy), giai đoạn lộ trình, bản công khai đã kiểm, trạng thái.
- `engine_index.json`: sinh tự động, liệt kê file nào trong `artifact/ENGINE` nhắc tới từng sách.
- `tools/check_sources.py`: kiểm `works.yaml` và kiểm chỉ mục còn khớp engine. `--online` hỏi lại zh.wikisource.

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

## Chưa định vị được bản công khai (2026-11-22)

子平真詮, 紫微斗數全集, 果老星宗, 八宅明鏡 không có trên zh.wikisource. ctext.org chặn truy cập tự động từ môi trường làm việc, cần kiểm tay.

## Nguồn ngoài cổ thư

Lịch thiên văn, thư viện đối chiếu và sách Việt ghi ở `web/nguon_khac.yaml`; trang "Về KHK" của web đọc từ `web/static/nguon.json` (sinh bằng `python web/tools/gen_nguon.py --write`, gộp cả `works.yaml`).

Mã nguồn mở đã xem để tham khảo theo yêu cầu của chủ nhà (KHK là nền, chỉ học phần hay, không lấy làm nguồn quy tắc): `FANzR-arch/Numerologist_skills`, `Nhat-Nguyet/nhatnguyet-lunar-ziwei-bazi-numerology`, `hhszzzz/taibu`.

## Thư mục kinh điển (`thu_muc.yaml`)

Khác `works.yaml`: đây là sách nền và sách hay được dẫn của từng môn mà KHK **chưa** trích vào phép tính. Trang "Về KHK" hiện chúng cùng sổ nguồn nhưng không gắn nhãn "Đang trích" hay "Trong sổ nguồn".

- Chỉ ghi sách có trang riêng trên zh.wikisource (`ws`) hoặc zh.wikipedia (`wp`) đã mở kiểm. Sách có tiếng mà chưa kiểm được trang nào thì không ghi.
- Người soạn ghi theo lối thường dẫn; chỗ chỉ đề tên thì viết "Đề…", "Tương truyền…".
- Kiểm: `python sources/tools/check_thu_muc.py` (thêm `--online` để mở lại từng trang).
- Khi một sách bắt đầu được trích vào skill, chuyển nó sang `works.yaml` (đủ trường, có bản đã kiểm) và xóa khỏi thư mục.
