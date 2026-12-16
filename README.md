# Khảo Huyền Kinh — GitHub source tree

Private source-of-truth for **Khảo Huyền Kinh V0.26.0-RC1**.

- Canonical package bytes live under `artifact/` and are preserved from the supplied A1 ZIP.
- `migration_tools/verify_source.py` validates wrapper checksum coverage, Run42854 engine checksum, and RC release gates.
- GitHub metadata / CI / Skill files live outside `artifact/` and therefore do not mutate the sealed package.
- Huyền Cơ Giới is reference/router metadata only and is not required to boot this repo.
- Default persona provider is `HOST_NATIVE`. Never fetch a private persona merely because KHK is selected.

## Skills (outside the sealed package)

| Skill | Purpose |
|---|---|
| `skills/khao-huyen-kinh` | Boot / operate KHK from this source |
| `skills/khk-tu-vi` | Tử Vi: intake-first workflow, độ sáng 7 bậc theo bảng Toàn Thư, cặp cung Khôi Việt/Hỏa Linh, `scripts/tuvi_cli.py` (JSON in/out over the Run4304–4554 Ziwei operators, engine checksum-verified, VN lunar calendar UTC+7), Vietnamese reading order and boundaries |
| `skills/khk-lich` | Lịch dùng chung: 24 tiết khí 1900–2101 từ JPL DE440s (UTC, có checksum), tứ trụ Bát Tự, số ngày tới tiết để khởi đại vận; `scripts/lich_cli.py` JSON in/out |
| `skills/khk-bat-tu` | Bát Tự: hỏi trước, `scripts/bat_tu_cli.py` (tứ trụ, tàng can, thập thần, nguyệt lệnh, đại vận, lưu niên, nạp âm, trường sinh, tuần không, hợp xung hình hại, thần sát) trên lớp lịch `khk-lich` và operator Bát Tự Run22504–28104 (kiểm checksum); không tự định vượng nhược hay dụng thần |
| `skills/khk-van-menh` | Sổ vận mệnh cá nhân: `scripts/so_van_menh.py` gộp Tử Vi, Bát Tự, thẻ lời sách và nhật ký sự kiện thành một sổ Markdown tiếng Việt, có dòng thời gian đại hạn/đại vận; hồ sơ để ở `profiles/` (không commit) |
| `skills/khk-luc-hao` | Lục Hào theo 增刪卜易: `scripts/luc_hao_cli.py` an quẻ (bát cung, nạp giáp, thế ứng, lục thân, lục thần, nguyệt kiến, nhật thần, tuần không, quẻ biến, phục thần) trên operator LIUYAO của engine; bảng 64 quẻ đối chiếu khớp 八卦各宮全圖; không phán cát hung |
| `skills/khk-mai-hoa` | Mai Hoa Dịch Số theo 梅花易數: `scripts/mai_hoa_cli.py` khởi quẻ theo năm tháng ngày giờ (operator engine) hoặc theo số, Thể Dụng, hỗ, biến, thịnh suy theo mùa; khớp ví dụ 觀梅占, 牡丹占 |
| `skills/khk-trach-nhat` | Chọn ngày theo 協紀辨方書: `scripts/trach_nhat_cli.py` gọi chuỗi operator Trạch Nhật của engine (93 việc, thần sát, nghi kỵ, giờ, xung tuổi); lịch engine chạy trên bảng JPL của `khk-lich` qua shim (khớp swisseph 8.372/8.372) |
| `skills/khk-tam-thuc` | Tam Thức: Kỳ Môn (cục theo engine, thiên bàn, cửu tinh, bát môn, bát thần theo 轉盤), Thái Ất (歲計 theo 太乙金鏡式經), Thất Chính Tứ Dư (vị trí 七政 羅 計 孛, 28 tú, 十二次; chưa có 紫氣 và lời luận). Nguồn và đối chiếu ở `data/PROVENANCE.md`; `scripts/tam_thuc_cli.py` |

```bash
echo '{"calendar_type":"solar","birth_time":"1990-05-15 14:30","gender":"nam","query_year":2026}' \
  | python skills/khk-tu-vi/scripts/tuvi_cli.py --input -
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider -q skills sources knowledge web
```

## Web và API nhúng

`web/`: máy chủ Python thuần (không cần cài thêm) gồm API JSON cho 8 môn, chọn ngày và lịch vạn niên dạng lịch tháng, web một trang và đoạn nhúng một dòng `<script>`. API chỉ gọi các CLI ở trên, kết quả trùng khớp CLI.

```bash
python web/server.py   # http://127.0.0.1:8787
```

Cấu hình, danh sách endpoint, cách nhúng và cách cho cả nhà dùng: `web/README.md`.

## Sổ nguồn cổ thư

`sources/works.yaml` liệt kê các bộ cổ thư KHK dựa vào, bản công khai đã kiểm và trạng thái; `sources/engine_index.json` chỉ ra file engine nào trích sách nào. Kiểm bằng `python sources/tools/check_sources.py` (thêm `--online` để hỏi lại Wikisource). Quy ước trích dẫn: `sources/README.md`.

`sources/doi_chieu.yaml` là bảng đối chiếu chéo: cùng một bảng tính, từng sách chép thế nào, bao nhiêu sách theo mỗi cách, KHK chọn cách nào và vì sao. Bản đọc được: `docs/DOI_CHIEU_SACH.md` (sinh bằng `python sources/tools/doi_chieu.py --write`; thêm `--online` để kiểm lại từng câu trích). Hiện có 19 điểm trên 27 bộ sách; sách nền đã đọc mà chưa dùng được cũng ghi ở đó kèm lý do.

## Thẻ tri thức cổ thư

`knowledge/cards.yaml`: 59 đoạn nguyên văn ngắn (Toàn Thư, Uyên Hải Tử Bình, Trích Thiên Tủy và bốn bộ Bát Tự khác) kèm bản dịch Việt chưa hiệu đính, tra bằng `python knowledge/tools/cards.py --key <sao hoặc thập thần>`. Xem `knowledge/README.md`.

## Văn khấn

`knowledge/van_khan/`: mỗi lễ một file (lúc cúng, sắm lễ, trình tự, bài khấn có chỗ trống), lấy lối miền Nam làm gốc, ghi chỗ miền Bắc làm khác. `python knowledge/tools/van_khan.py --bai giao_thua` điền sẵn ngày âm, can chi và tên Hành khiển. Có 20 lễ: Tết và lễ trong năm (ông Táo, tất niên, giao thừa, mùng 1 Tết, hóa vàng, rằm Giêng, vía Thần Tài, Thanh minh, Đoan Ngọ, rằm tháng Bảy), giỗ và vòng đời (giỗ thường; 49 ngày, 100 ngày, giỗ đầu, giỗ hết; cải táng; lễ gia tiên ăn hỏi, cưới; cúng mụ đầy tháng, thôi nôi), mùng 1 và rằm, nhà đất (động thổ, nhập trạch, khai trương, tạ đất). Trên web, bài khấn tải được ra file .md hoặc in, lưu PDF; tên và nơi ở chỉ điền trên máy người dùng. Xem `knowledge/van_khan/README.md`.

## Phong thủy

`knowledge/phong_thuy/`: khung tra cứu 24 sơn (độ, quái, phương), Tam nguyên cửu vận và sao năm bay chín cung, đã đối chiếu kho sách ở bước P0. `python knowledge/tools/phong_thuy.py --huong 172` cho tọa hướng, `--nam 2026` cho vận và sao năm. Trang `#phong-thuy` có bốn phần: Tọa hướng (vòng la bàn), Vận năm, Theo tuổi (Bát Trạch), Thế đất (bảng kiểm theo Dương Trạch Thập Thư). API `POST /api/phong-thuy` (`web/phong_thuy_api.py`). Bước Thế đất có thêm bảng kiểm thế nước (Thủy Long Kinh, Quản Thị Địa Lý Chỉ Mông, Táng Kinh Dực) và tấm "Bồi bổ và giữ mạch theo sách" (`boi_mach.yaml`, chín sách): điều sách cho làm, giới hạn, điều làm đứt mạch, cách khơi nước; trấn yểm và khai mở long mạch ghi riêng là truyền thuyết, chưa có sách. Bước phi tinh Huyền Không (Thẩm Thị Huyền Không Học) có thành môn, chính thần và linh thần, Ngũ Hoàng và Thái Tuế của năm. Không chấm nhà, không chấm huyệt. Xem `knowledge/phong_thuy/README.md`.

Bảng kiểm chứng từng môn (đã kiểm, dị bản, lựa chọn của KHK): `docs/KIEM_CHUNG.md`.

## KB dự án và bộ skill cho Claude Code

`.claude/` chứa ba gói skill của bộ Q Kit (repo `mquan1192/ai-skills`, tên cũ ai-skills) bản 3.0.1, cài kiểu thư mục: `q-kb` (skill `kb-search`, `kb-update`, `kb-index`; engine ở `.qkb/engine/`, tìm toàn văn bằng SQLite FTS5), `q-write` (skill `writing-style-check`, `digest`, `write-translate`, `write-mail`, `write-glossary`, `write-report`, `write-present`; hook nhắc ở `.writing-style/engine/`) và `q-design` (skill `design-web`, `design-print`, `design-deck`, `design-diagram`, `design-chart`, `design-extract`). Các gói `q-core`, `q-review`, `q-code` và bốn gói tùy chọn chỉ có dạng plugin nên không nằm trong repo; cài trên máy bằng `/plugin install q-review@qkit` và tương tự. Gói quy trình `q-flow` không cài.

- `kb/khk/du-an/`: KB của toàn dự án. `INDEX.md`, `_sources.md`, `modules/*.md` sinh tự động từ repo; `notes.md` và `topics/*.md` viết tay.
- Mỗi PR có sửa skill, sổ nguồn, thẻ, văn khấn, phong thủy, web hoặc tài liệu: chạy `python sources/tools/kb_dong_bo.py --write` rồi commit `kb/`. Test `sources/tests/test_kb_dong_bo.py` (nằm trong bước 2 dưới đây) đỏ khi KB lệch với repo.
- Tra: `/kb-search <câu hỏi>` trong Claude Code, hoặc `python -E -s -B .qkb/engine/scripts/qkb.py search "<từ khóa>" --top 5`.
- Chỉ mục tìm kiếm (`.qkb/cache/`) là của từng máy, không commit; hook mở phiên tự cập nhật. Chỉ mục không đọc `artifact/`.
- Cấu hình gói KB: `kb.config.json` (chế độ solo, phạm vi `khk/du-an`). Hook của gói chạy qua `bash`; trên Windows cần Git Bash. Cách làm: `kb/khk/du-an/topics/cap-nhat-kb.md`.

Bản đang chạy, các đợt thay đổi gần đây, việc còn mở và cách đưa bản mới lên: `docs/TRANG_THAI.md`.

## Kiểm tra trước khi merge (thay cho CI)

GitHub Actions hiện không chạy được, nên trước khi merge **bất kỳ** PR nào phải chạy tay ở thư mục gốc repo (Python 3.10+, có `pytest` và `pyyaml`):

```bash
python migration_tools/verify_source.py                                   # 1. gói artifact/ còn nguyên checksum
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider -q skills sources knowledge web  # 2. test skill, sổ nguồn, thẻ tri thức, web/API
python migration_tools/verify_source.py                                   # 3. verify lại: test không được ghi gì vào artifact/
git status --short artifact                                               # 4. phải rỗng
```

Chỉ merge khi bước 1 và 3 in `"ok": true`, bước 2 pass hết, và bước 4 không in gì.

- **Luôn đặt `PYTHONDONTWRITEBYTECODE=1`.** Import engine mà không có biến này thì Python sẽ ghi đè các file `__pycache__/*.pyc` đã niêm phong, làm hỏng checksum. Nếu lỡ bị ghi đè, chạy `git checkout -- artifact` để khôi phục.
- **Không chạy `compileall` trên `artifact/`** trước khi verify, vì lệnh này tạo thêm file `.pyc` mới.
- Ghi kết quả 4 bước vào mô tả PR, gồm số test pass và `ok`.

Workflow `.github/workflows/verify-source.yml` vẫn giữ nguyên thứ tự 4 bước trên. Khi GitHub chạy lại được thì CI tự làm thay phần này.

## Giấy phép

Apache License 2.0 (`LICENSE`). Phông chữ, bộ skill và nguyên văn cổ thư giữ giấy phép gốc, xem `NOTICE`.
