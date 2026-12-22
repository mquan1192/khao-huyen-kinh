# Trạng thái KHK: bản Python ở qhome.cloud/khk/

Tệp này là nhật ký deploy của bản Python, chạy tới khi đường cũ chuyển hẳn sang bản Rust. Mã của bản đó không còn trên `main` từ 22/12/2026 (commit ghi ở `REMOTE_SOURCE_PROFILE.json`), nên các đường dẫn `web/*.py`, `web/static/*.js`, `knowledge/`, `sources/` dưới đây là của commit cũ. Bản Rust: [`rust/TRANG_THAI.md`](rust/TRANG_THAI.md).

Cập nhật 16/12/2026 (giờ Việt Nam). Trước khi làm việc trên máy chủ, kiểm lại bằng lệnh ở mục 5.

## Đợt 17/12/2026 20:26: `824e833` lên máy chủ (QMystic)

- Anh duyệt 17/12/2026 13:31 ("ok O1, merge, lên luôn") và duyệt đợt deploy chung QKit, QLaw, QMystic lúc tối ("Duyệt cả đợt"). Bản đưa lên là `main` @ `824e83391fd8c78e3e26296b8e110c8d7665afa6` (PR #154); giữa bản cũ và bản này còn #153, chỉ sửa `docs/TRANG_THAI.md`.
  - Tên hiển thị đổi thành QMystic, giữ Khảo Huyền Kinh làm phụ đề: tab "QMystic · Khảo Huyền Kinh", đầu trang "QMystic", mục "Về QMystic", thẻ "Hôm nay theo QMystic". Đường dẫn `/khk/`, API, biến `KHK_*` không đổi.
  - Logo mới bằng vàng bạc kim loại, vòng vàng lớn dáng chữ O hở hai chỗ quanh tám quẻ; favicon 16/32/48 và `apple-touch-icon` chụp lại. `yinyang.svg` mới để trống lõi; âm dương nằm riêng ở `am-duong.svg`.
- Kiểm ở máy nhà trên `824e833` (worktree riêng): `verify_source` ok trước và sau; pytest 1808 passed, 4 skipped; `artifact/` sạch; repo 6505 tệp.
- Lên máy chủ lúc 20:26:41: trước đó `/opt/khk/current` là `2a78e25`, `khk-web` active. Gói `git archive` sha256 `32feedeb…`, 6505 tệp, bằng `git ls-files`, đã `chmod -R go-w`. Mười hai tệp đổi ở `web/static` khớp mã băm với repo. Không đổi `web/server.py`, unit hay biến môi trường. Chỉ khởi động lại `khk-web`.
- Kiểm sau khi chuyển: `khk-web` active, journal chỉ có dòng khởi động; `/api/health` 200 với `auth_required: false`.
- Qua `https://qhome.cloud/khk/`, đường trong nhà và đường Cloudflare: `yinyang.svg`, `am-duong.svg`, `favicon-32.png` khớp repo (Cloudflare REVALIDATED). `index.html` khớp qua đường trong nhà; qua Cloudflare chỉ khác ở script phát hiện bot Cloudflare chèn trước `</body>`. Không xóa cache Cloudflare.
- Trình duyệt Chromium, sáng và tối, 1440 và 390: tab "QMystic · Khảo Huyền Kinh", đầu trang "QMystic", logo có vòng vàng quanh tám quẻ, âm dương vẫn xoay, trang chủ vẫn có 考 玄 經, "Về QMystic" có câu "QMystic là tên mới của Khảo Huyền Kinh". Console không lỗi.
- Trang nhà (`qhome-homepage` PR #99, #100, config `69cbb87`): ô "Tử Vi" thành "QMystic", chữ phụ "Khảo Huyền Kinh: lá số, chọn ngày", icon `yinyang.svg?v=qmystic`. Vì lõi `yinyang.svg` nay để trống, lớp `am-duong.svg` trên thẻ luôn hiện, chỉ xoay khi bật Hiệu ứng và rê chuột. Thẻ Lịch hiện "Hôm nay: mùng 9/11 · Hoàng đạo".
- Chưa thử trên điện thoại thật, Safari, Firefox.
- `/opt/khk/releases` có 4 bản (`88aa6dc`, `b8a0344`, `2a78e25`, `824e833`), không xóa bản nào. Bản quay về: `2a78e25`:

```bash
ln -sfn /opt/khk/releases/2a78e25ef27b881d37f82f76877f928a9bde2953 /opt/khk/current && systemctl restart khk-web
```

## Đợt 16/12/2026 18:06: `2a78e25` lên máy chủ (kính lỏng)

- Anh duyệt 16/12/2026 (chọn "Làm cả 3 chỗ" cho kính lỏng, "Merge, gộp deploy sau" cho PR #150; deploy gộp một lượt). Mã chạy là của PR #150 (`891338f`). Bản đưa lên là `main` @ `2a78e25ef27b881d37f82f76877f928a9bde2953`, gồm thêm #151 và #152, theo prompt duyệt lần hai. Hai PR này không đổi tệp máy chủ dùng: chỉ sửa tài liệu, ngày trong hai test, công cụ KB, thêm `LICENSE` và `NOTICE`. #147, #148 (tài liệu) và #149 (Q Kit 3.1.0) cũng không đổi mã chạy.
  - Kính lỏng cho ba lớp nổi. Đầu trang thành đảo nổi cách mép. Điện thoại (≤ 720px) có thanh đáy Trang chủ, Lá số, Chọn ngày, Lịch, Thêm thay hàng tab cuộn ngang; "Thêm" mở bảng các mục còn lại. Nút 典 thành nút tròn. Mép khúc xạ chỉ có trên Chrome, Edge, Android; Safari và Firefox thấy kính mờ.
  - Chân trang có biểu tượng GitHub nhỏ sau "Về KHK và nguồn", mở thẻ mới.
- Kiểm ở máy nhà trên `2a78e25` (worktree riêng): `verify_source` ok trước và sau; pytest 1807 passed, 4 skipped; `artifact/` sạch.
- Lên máy chủ lúc 18:06: trước đó `/opt/khk/current` là `b8a0344`, `khk-web` active. Gói `git archive` có 6503 tệp, bằng `git ls-files`, đã `chmod -R go-w`. Năm tệp đổi ở `web/static` (`index.html`, `kinh-long.css`, `kinh-long.js`, `liquid-glass.js`, `ve-khk.css`) và `web/server.py` khớp mã băm với repo. Chỉ khởi động lại `khk-web`; không đổi unit, không thêm biến môi trường.
- Kiểm sau khi chuyển: `khk-web` active, journal chỉ có dòng khởi động, không lỗi; `/api/health` 200 với `auth_required: false`.
- Qua `https://qhome.cloud/khk/`, đường trong nhà và đường Cloudflare: `/api/lich-ngay` 200. `kinh-long.css`, `kinh-long.js`, `liquid-glass.js` khớp repo ngay (Cloudflare REVALIDATED). `index.html` khớp qua đường trong nhà; qua Cloudflare chỉ khác ở đoạn script phát hiện bot Cloudflare chèn trước `</body>`, bỏ đoạn đó thì khớp.
- Trình duyệt Chromium, đường trong nhà, sáng và tối:
  - 390 cảm ứng: đầu trang là đảo nổi bo 24px, cách mép 8px, kính khúc xạ (`data-lg="refract"`). Thanh đáy 5 mục, mục đang mở sáng lên. "Thêm" mở bảng Văn khấn, Phong thủy, Từ điển, Công cụ khác, Về KHK; chọn Văn khấn thì bảng đóng, trang đổi, nút "Thêm" sáng. Nút 典 tròn 60px nằm bên phải thanh đáy, không chồng lên thanh (thử bằng cách chèn hai thuật ngữ vào trang Lịch, vì trang chưa lập lá số không hiện nút). Cuối trang: dòng "Về KHK và nguồn" và biểu tượng GitHub nằm trên thanh đáy, không bị che. Không tràn ngang.
  - Văn khấn, "Đọc khi khấn": màn đọc mở, thanh đáy ẩn.
  - 1440: đầu trang là đảo nổi bo 28px, không có thanh đáy, menu đủ 9 mục.
  - Console không lỗi. Thẻ Lịch trên trang nhà hiện "Hôm nay: mùng 8/11 · Hoàng đạo".
- Chưa thử trên điện thoại thật, Safari, Firefox.
- `/opt/khk/releases` có 17 bản, không xóa bản nào. Bản quay về: `b8a0344`:

```bash
ln -sfn /opt/khk/releases/b8a034450c77c7506a2a2dbb0df64b68485e35b3 /opt/khk/current && systemctl restart khk-web
```

## Đợt 15/12/2026 21:44: `b8a0344` lên máy chủ (audit Q Kit)

- Anh duyệt 15/12/2026 ("Sửa hết, cả P3 và tách module"; deploy gộp một lượt): đưa một lần PR #144, #145, #146; #143 (Q Kit 3.0.1) chỉ sửa `.claude/`, `kb/`, nằm sẵn trong bản này.
  - #144, bảo mật máy chủ: trần chung `KHK_COMPUTE_GLOBAL_PER_MIN` (mặc định 120 phép tính/phút cả máy, quá thì 503 `BUSY`), bộ đệm kết quả `KHK_RESULT_CACHE`, IPv6 gom theo /64, JSON gọn, lỗi 500 không lộ tên lớp lỗi, tệp tĩnh giữ trong RAM, trang tự xóa `?token=`.
  - #145, giao diện và câu chữ: đổi Sáng/Tối bằng một lần hòa màu, kính mờ có chọn lọc, hover chỉ trên máy có chuột, vùng chạm ≥ 24px, chừa chỗ cho nút 典, tiêu đề tab theo trang, thanh tiến trình Hôm nay chạy bằng transform.
  - #146, cấu trúc: `app.js` tách thành 6 tệp, dữ liệu Từ điển sang `glossary-data.js`, thêm kiểm trình duyệt tự động.
- Kiểm ở máy nhà trên `b8a0344` (worktree riêng): `verify_source` ok trước và sau; pytest 1800 passed, 4 skipped (prompt cho phép: máy không đủ điều kiện thì `test_browser_smoke` tự bỏ qua; bản kiểm trình duyệt chạy riêng ở dưới); `artifact/` sạch.
- Lên máy chủ lúc 21:44: trước đó `/opt/khk/current` là `88aa6dc`, `khk-web` active. Gói `git archive` sha256 `c3873731…`, 6463 tệp, khớp số tệp Git, không tệp nào cho nhóm hay người khác ghi. Prompt ghi 22 tệp máy chủ dùng có đổi, nhưng danh sách và `git diff` chỉ có 21 (`web/server.py` và 20 tệp `web/static`); cả 21 khớp mã băm với repo. Chỉ khởi động lại `khk-web`; năm dịch vụ khác giữ nguyên tiến trình. Không đổi unit, không thêm biến vào `/etc/khk/khk.env`.
- Kiểm API sau khi chuyển: `/api/health` 200, `auth_required: false`, thân JSON một dòng. `POST /api/bat-tu` (1990-05-15 14:30, nam, năm 2026) hai lần: cả hai 200, cùng nội dung, lần đầu 85 ms, lần hai 0,6 ms (từ bộ đệm). `thuoc_lo_ban` 28 tấc: `cung.vi` "Cát". Journal không có lỗi.
- Qua `https://qhome.cloud/khk/`, đường trong nhà và đường Cloudflare: `/api/lich-ngay` 200; `app-core.js`, `glossary-data.js`, `fx.css` khớp repo ngay (Cloudflare MISS hoặc EXPIRED). `index.html` khớp qua đường trong nhà; qua Cloudflare chỉ khác ở đoạn script phát hiện bot Cloudflare chèn trước `</body>`.
- Trình duyệt, 390 cảm ứng, sáng và tối, cả hai đường:
  - Đổi Sáng/Tối chạy một view transition, màu nền đổi thẳng sang màu đích, không qua màu thứ ba.
  - Tab ghi "Phong thủy · Khảo Huyền Kinh".
  - Chạm "Đọc khi khấn", đóng màn đọc: nút giữ đúng màu như nút bên cạnh chưa chạm.
  - Nút 典 ở Lịch và Phong thủy: cuộn tới cuối rồi nhích lên cho nút hiện lại, nút không che dòng chữ nào.
  - Từ điển: tìm "Thái Tuế" ra kết quả, 513 mục nạp từ `glossary-data.js`; chạm chữ gạch chấm ở Lịch ra tấm nghĩa.
  - Thẻ Hôm nay: chấm tròn và vạch vàng cùng ở 57,6%, đúng `aria-valuenow`. Thẻ Lịch trên trang nhà gọi `/khk/api/lich-ngay` 200, hiện "mùng 7/11 · Hắc đạo".
  - Console: không lỗi qua đường trong nhà; qua Cloudflare chỉ có hai lỗi CSP đã biết (script phát hiện bot, `cloudflareinsights`).
  - `web/tests/browser_smoke.cjs` chạy với `https://qhome.cloud/khk/` qua đường trong nhà: đạt.
- S-03 (IP thật sau proxy): đã kiểm cấu hình proxy trên máy chủ, giới hạn theo IP của `khk-web` lấy IP khách từ header Cloudflare (`KHK_CLIENT_IP_HEADER`). Chi tiết hạ tầng ghi ở repo riêng của qhome.
- Chưa thử trên điện thoại thật.
- `/opt/khk/releases` có 16 bản. Bản quay về: `88aa6dc`:

```bash
ln -sfn /opt/khk/releases/88aa6dcafe589f80a1de7c93bd033b62fc8f7f6c /opt/khk/current && systemctl restart khk-web
```

## Đợt 13/12/2026 23:28: mở công khai, không hỏi mật mã

- Anh yêu cầu "tử vi, không cần khóa mật khẩu nữa" và duyệt 13/12/2026. Chỉ đổi cấu hình dịch vụ, mã vẫn là `88aa6dc`.
- `khk-web.service` có thêm `UnsetEnvironment=KHK_TOKEN` và `KHK_ALLOW_NO_TOKEN=1` (PR #79 của repo `qhome-homepage`). Dòng `KHK_TOKEN` vẫn phải giữ trong `/etc/khk/khk.env`, vì dịch vụ Chứng khoán đọc nó để khóa trang của mình.
- Từ nay `/api/health` trả `auth_required: false` và mọi `/api/*` chạy không cần mã. Các phép kiểm "401 khi thiếu mã" ở những đợt trước không còn đúng trên máy chủ.
- Kiểm qua `https://qhome.cloud/khk/`, đường trong nhà và đường Cloudflare: trang vào thẳng, `POST /api/bat-trach` 200, không lỗi JS (Chromium hai đường, WebKit đường trong nhà). Giới hạn 30 lần tính/phút mỗi IP chạy đúng: 36 lần gọi dồn qua Cloudflare được 32 lần rồi 429. Chưa kiểm điện thoại thật.
- Còn mở: giới hạn tần suất ở Cloudflare cho `/khk/api/` (anh làm trên Cloudflare).
- Muốn khóa lại: trả unit cũ từ `/opt/homepage/backups/qhome-config/20261213-232759-apps-row/khk-web.service`, `systemctl daemon-reload`, khởi động lại `khk-web`.

## Đợt 12/12/2026 11:29: `88aa6dc` lên máy chủ (Thước Lỗ Ban, Huyền Không thủy pháp và sao tháng, hướng dẫn đọc Kỳ Môn)

- Anh duyệt 12/12/2026 ("Ok duyệt", "ok gộp luôn nha"): đưa một lần PR #134 đến #140 (#136, #137, #140 chỉ sửa tài liệu).
  - #134: hiệu đính thẻ cổ thư lượt ba, sửa câu dịch 三方殺拱少為奇 (trước dịch ngược nghĩa) và 3 câu Lời sách ở hướng dẫn đọc Tử Vi; bước Nhật chủ của Bát Tự có thêm câu sách.
  - #135: Huyền Không có nước và đất cao theo vận (dấu ≈ và ▲), hợp thập, tam ban, thất tinh đả kiếp, sao tháng với 13 nút "Cả năm", 1–12; Từ điển thêm 4 mục.
  - #138: thẻ "Đọc bàn Kỳ Môn theo thứ tự" và nút "Chỉ từng ô theo thứ tự".
  - #139: Thước Lỗ Ban có nguồn, API `phong-thuy` thêm action `thuoc_lo_ban`, Phong thủy bước 3 có nút "Thước cửa".
- Kiểm ở máy nhà trên `88aa6dc`: `verify_source` ok trước và sau; pytest 1788 passed, 3 skipped; `artifact/` sạch.
- Lên máy chủ lúc 11:29: trước đó `/opt/khk/current` là `79aad5a`, `khk-web` active; bản mới 6395 tệp, khớp số tệp Git, không tệp nào cho nhóm hay người khác ghi; cả 18 tệp máy chủ dùng có đổi đều khớp mã băm với repo; `verify_source` ok và nạp `server`, `phong_thuy_api` được; chỉ khởi động lại `khk-web`, journal không có lỗi.
- Kiểm API sau khi chuyển: `/api/health` 200, `/api/mon` không mã 401. `POST /api/phong-thuy`:
  - `phi_tinh` hướng 180, năm 2015, xem tháng 3 năm 2026: tiết Thanh Minh, sao Lục Bạch, thủy pháp vận 9, đả kiếp loại `that`.
  - `thuoc_lo_ban` 28 tấc: cung Cát, mặt sau Tể Tướng, áp bạch Bát Bạch. 87 cm với thước thợ 28,5: cung Tài, mặt sau Quý Nhân, áp bạch Nhất Bạch.
  - `thuoc_lo_ban` 87 cm thiếu `thuoc_tho_cm`: 422 `TLB_THUOC_THO`. Prompt deploy ghi phải là 400, nhưng 422 mới đúng quy ước ở `web/README.md` (thiếu dữ kiện là 422, 400 là JSON sai), nên giữ bản mới, không quay về.
- Qua `https://qhome.cloud/khk/`, cả đường trong nhà lẫn đường Cloudflare: `/api/lich-ngay` 200 không cần mã, `/assets/brand/qn-home.svg` 200, 7 tệp `web/static` khớp repo.
- Trình duyệt (giao diện thật ở `https://qhome.cloud/khk/`, 390 cảm ứng, sáng và tối, cả hai đường; lệnh API do bản `88aa6dc` ở máy nhà trả lời, không dùng mật mã): Thước cửa, nút tháng, dấu ≈ ▲, hợp thập, tam ban, đả kiếp, hướng dẫn đọc Kỳ Môn, Tử Vi, Bát Tự đều đúng; không tràn ngang; console chỉ có hai lỗi CSP đã biết. Câu dịch mới "ba phương ít sao dữ chầu về mới là đẹp" nằm ở thẻ "Dễ hiểu lầm", mục "Chỉ đọc ô Mệnh". Thẻ Hôm nay và thẻ Lịch trên qhome vẫn đúng. Chưa thử: giao diện sau mật mã nối thẳng API thật, điện thoại thật.
- `/opt/khk/releases` có 15 bản. Bản quay về: `79aad5a`.

## Đợt 11/12/2026 16:05: `79aad5a` lên máy chủ (Kỳ Môn siêu thần tiếp khí, hướng dẫn đọc theo thứ tự)

- Anh duyệt 11/12/2026 15:25 ("ok luôn deploy 1 lượt"): đưa một lần cả PR #131 và #132 (PR #130 chỉ sửa tài liệu).
  - #131: Kỳ Môn định cục theo siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) thay sách bổ (拆補); sách bổ còn là dị bản ở "Ghi chú nguồn"; hai phép khác cục ở 31,5% số ngày. Ô cung in tên cách bằng chữ; Từ điển thêm 5 mục. Bộ skill repo lên ai-skills 2.3.1 (máy chủ không phát).
  - #132: nút "Đọc theo thứ tự sách dặn" (Tử Vi), "Chỉ từng cột theo thứ tự" (Bát Tự), "Chỉ từng bước trên quẻ" (Mai Hoa).
- Kiểm ở máy nhà trên `79aad5a`: `verify_source` ok trước và sau; pytest 1725 passed, 3 skipped; `artifact/` sạch.
- Lên máy chủ lúc 16:05: trước đó `/opt/khk/current` là `8ccfe93`, `khk-web` active; bản mới 6389 tệp, khớp số tệp Git, không tệp nào cho nhóm hay người khác ghi; 6 tệp khớp mã băm với repo (`web/static/app.js`, `glossary.js`, `huong-dan.js`, `style.css`; `skills/khk-tam-thuc/scripts/khk_qimen_ju.py`, `tam_thuc_cli.py`); `verify_source` và nạp `server` bằng `khk-web` được; chỉ khởi động lại `khk-web`, journal không có lỗi.
- Kiểm sau khi chuyển: `/api/health` 200, `/api/mon` không mã 401; `POST /api/tam-thuc` `{"system":"qimen","time":"2026-11-22 09:30"}` ra "Âm độn 8 cục, Trung nguyên (tiết Tiểu Tuyết, siêu thần)", `other_arrangement.ju` 9; với `"profile":"CHAIBU"` ra cục 9. Qua `https://qhome.cloud/khk/`: `/api/lich-ngay` 200 không cần mã, `/assets/brand/qn-home.svg` 200, 4 tệp `web/static` khớp repo.
- Trình duyệt (bản `79aad5a` chạy trên máy nhà với mã thử, 390 cảm ứng, sáng và tối): Tam Thức Kỳ Môn 9 ô cung không còn chuỗi JSON, có "Ghi chú nguồn"; lá số có "Đọc theo thứ tự sách dặn" và "Chỉ từng cột theo thứ tự" (trong thẻ hướng dẫn gập); Mai Hoa có "Chỉ từng bước trên quẻ"; không tràn ngang, console không lỗi. Thẻ Lịch trên qhome.cloud vẫn đúng (Playwright live 1440 và 390). Chưa thử: giao diện sau mật mã trên trang thật, điện thoại thật.
- `/opt/khk/releases` có 14 bản. Bản quay về: `8ccfe93`.

## Đợt 11/12/2026 13:55: `8ccfe93` lên máy chủ (KHK làm thay `almanac-widget`)

- Anh duyệt phương án A ngày 11/12/2026: dịch vụ `almanac-widget` của dashboard chuyển hết vào KHK. Nhánh này thêm `GET /api/lich-ngay` (công khai) cho thẻ Lịch và tệp dùng chung ở `/khk/assets/` (font Inter, logo QN, icon thẻ). Chi tiết: `web/README.md` mục "Thẻ Lịch của dashboard"; so với almanac 730 ngày: `docs/KIEM_CHUNG.md` mục Trạch Nhật.
- Anh duyệt "ok deploy cả hai" (11/12): thông tin chỉ lấy từ KHK, không lấy nguồn cũ; hint trên dashboard ghi "Thông tin tổng hợp từ KHK.".
- `main` @ `8ccfe93` (PR #129) lên máy chủ lúc 13:55 ngày 11/12/2026: 6360 tệp, khớp số tệp Git; `verify_source` ok, nạp `server` và `lich_ngay` bằng `khk-web`; chỉ khởi động lại `khk-web`; `/api/health` ok; qua `https://qhome.cloud/khk/`: `/api/lich-ngay` 200 không cần mã, `/api/mon` 401, `/assets/brand/qn-home.svg` và `/assets/fonts/inter-core.woff2` 200. Dashboard (PR #71 của `qhome-homepage`) lên ngay sau đó, 13:55. `/opt/khk/releases` có 13 bản.
- Thứ tự đã làm: (1) KHK: bản mới vào `/opt/khk/releases/<sha>`, chuyển `/opt/khk/current`, chỉ khởi động lại `khk-web`, kiểm `https://qhome.cloud/khk/api/lich-ngay` và một tệp `/khk/assets/…`; (2) sau đó mới cập nhật cấu hình dashboard (PR `feat/almanac-into-khk` của repo `qhome-homepage`).
- `almanac-widget` vẫn chạy để URL cũ còn dùng được; tắt dịch vụ và xóa thư mục là bước sau, cần anh duyệt riêng.
- Quay về: trỏ `/opt/khk/current` về bản đang chạy trước đó rồi khởi động lại `khk-web`. Nếu dashboard đã dùng URL mới thì phải quay dashboard về trước.

## Đợt 11/12/2026 01:02: `9a23d04` lên máy chủ (sửa lỗi audit 10/12)

- Audit 10/12 bằng bộ plugin ai-skills 2.3.1: 0 lỗi nặng, 2 trung bình, 5 nhẹ, 2 gợi ý. Anh duyệt "ok sửa theo đề xuất" (KA-02 cách A) rồi "Deploy luôn nếu test ok". PR #127:
  - KA-01: Tử Vi trả 422 khi ngày dương không có thật (30/02) hoặc múi giờ ngoài −12…+14; ô "Múi giờ" có min/max;
  - KA-02: dòng Can chi ghi "(theo tiết khí)", thêm dòng giải thích khi tên năm âm lịch khác năm can chi; đầu trang ghi tên năm âm lịch;
  - KA-03: múi giờ 0 giữ nguyên; KA-04: số điểm Chọn ngày đủ tương phản; KA-05: bản in A4 cho lá số và Lịch; KA-06: đầu trang 320px; KA-07: trang Hôm nay không còn chữ dưới 12px; KA-08: tệp tĩnh có ETag, trả 304; KA-09: chú thích.
  - Nút "i": KHK không có nút này nên không đổi.
- Kiểm: 4 bước README (1668 passed, 3 skipped, `verify_source` ok, `artifact/` sạch); Playwright 78 tổ hợp với server trên máy; bản in A4.
- `main` @ `9a23d04` lên máy chủ lúc 01:02 ngày 11/12/2026: 6343 tệp, khớp số tệp Git; `verify_source` ok, nạp `server` bằng `khk-web`; chỉ khởi động lại `khk-web`; `/api/health` ok; `app.js`, `style.css` qua `https://qhome.cloud/khk/` khớp repo; ETag trả 304 qua proxy. `/opt/khk/releases` có 12 bản.
- Bản quay về: `9c054e7`.

## Đợt 09/12/2026 23:04: `9c054e7` lên máy chủ (R2 câu chữ)

- Anh duyệt "Deploy #65 and #125". PR #125:
  - K-06: "Năm xem" chỉ nhận 1900–2100, trên trang và trên máy chủ (422 `QUERY_YEAR_OUT_OF_RANGE`);
  - K-07: màn nhập mật mã không hiện chân trang;
  - K-08: hướng dẫn nói đúng ba nút chữ A ở góc trên (trước đây ghi nút "Aa");
  - K-09: nút trong Chọn ngày đổi thành "Tìm ngày hợp" (trước đây "Xem lịch");
  - K-10: trang Mai Hoa bỏ phần JSON kỹ thuật; thẻ lỗi ở mọi trang không in mã lỗi (mã vẫn có trong `title` và JSON);
  - K-17: không còn chữ "gạch chân" cần sửa.
- Kiểm: 4 bước README (1628 passed, 3 skipped, `verify_source` ok, `artifact/` sạch); Playwright 390 với server trên máy; sau deploy kiểm trang live: màn mật mã không có chân trang, hướng dẫn mới.
- `main` @ `9c054e7` lên máy chủ lúc 23:04 ngày 09/12/2026: 6342 tệp, `verify_source` ok, nạp `server` bằng `khk-web`; chỉ khởi động lại `khk-web`; `/api/health` ok; tệp tĩnh qua `https://qhome.cloud/khk/` khớp repo. `/opt/khk/releases` có 11 bản.
- Bản quay về: `bd0a728`.

## Đợt 09/12/2026 tối: `bd0a728` lên máy chủ (K-14: nút 典 lui khi cuộn)

- Anh chọn "Ẩn khi cuộn xuống", rồi duyệt "Deploy #62 and #123". PR #123: màn ≤720px, cuộn xuống quá 80px thì nút 典 trượt khỏi màn hình, cuộn lên là hiện lại; đang được focus bằng bàn phím thì vẫn hiện.
- Kiểm: 4 bước README sau khi gộp `main` vào nhánh (1610 passed, 3 skipped, `verify_source` ok, `artifact/` sạch); Playwright 390 cảm ứng với server trên máy, trang kết quả lá số. Chưa kiểm trên trang live (trang kết quả cần PIN).
- `main` @ `bd0a728` lên máy chủ lúc 21:10 ngày 09/12/2026: 6342 tệp, `verify_source` ok, nạp `server` bằng `khk-web`; chỉ khởi động lại `khk-web`; `/api/health` ok; tệp tĩnh qua `https://qhome.cloud/khk/` khớp repo.
- Lúc 21:08 em lỡ tải bản `cf5777b` (main trước khi gộp #123, code giống `5d65d66`). Bản này chưa từng được bật. `/opt/khk/releases` nay có 10 bản, không xóa bản nào.
- Bản quay về: `5d65d66`.

## Đợt 09/12/2026: `5d65d66` lên máy chủ (R3: phím mũi tên, link bỏ qua, màu son)

- Anh duyệt "Deploy #60 and #121". PR #121:
  - K-11: thẻ lá số và Văn khấn chuyển bằng mũi tên, Home/End, chỉ thẻ đang chọn nhận Tab;
  - K-12: h1 ẩn "Khảo Huyền Kinh" ở trang chủ;
  - K-13: link "Bỏ qua tới nội dung" (chuyển tiêu điểm, không đổi hash);
  - K-15: `--son` nền tối `#dc6b5f` (Tuần/Triệt 5,24:1 trên thẻ, trước 4,30:1).
- Kiểm: 4 bước README trên nhánh (1610 passed, 3 skipped, `verify_source` ok, `artifact/` sạch); Playwright với server trên máy; sau deploy kiểm trang live (h1, `--son`, không lỗi JS).
- `main` @ `5d65d66` lên máy chủ lúc 17:53 ngày 09/12/2026: `git archive` (sha256 `da3cdd46…`), 6342 tệp, `verify_source` ok, nạp `server` bằng `khk-web`; chỉ khởi động lại `khk-web`; `/api/health` ok; tệp tĩnh qua `https://qhome.cloud/khk/` khớp repo.
- Bản quay về: `372ed6b`. `/opt/khk/releases` nay có 8 bản, không xóa bản nào.
- Chưa làm, chờ anh chọn: K-14 (nút 典 che chữ khi đọc trên điện thoại).

## Đợt 08/12/2026: `372ed6b` lên máy chủ (sửa lỗi sau review)

- Review 08/12 bằng ai-skills 2.2.0 (báo cáo và kế hoạch ở repo qhome-homepage: `docs/audits/2026-12-08-review-homepage-khk-chung-khoan.md`, `docs/plans/2026-12-08-sua-sau-review.md`). Anh duyệt "Deploy all 7 PRs".
- PR #118 (R1-KHK):
  - giờ và năm mặc định lấy lúc mở form;
  - mất mạng thì báo lỗi `NETWORK`, không quay mãi;
  - màn mật mã tách lỗi mạng, máy chủ lỗi và sai mã;
  - Văn khấn bỏ mã nguồn có chữ số ở mọi chỗ; món "Mâm cỗ…" của mùng 1 Tết hiện thành chữ (trước là "[object Object]", làm hỏng .md và bản in);
  - CLI lỗi chỉ trả câu cố định, traceback vào log.
- PR #119 (R4-DOC): README đủ 6 biến cấu hình, menu 9 mục; thống nhất cách gọi "gạch chấm". `kb/` sinh lại sau khi gộp hai PR.
- Kiểm: 4 bước README trên `main` sau khi gộp (1610 passed, 3 skipped, `verify_source` ok trước và sau, `artifact/` sạch). Playwright với server trên máy (giờ +3 giờ 10 phút đúng, chặn mạng có câu báo, Văn khấn không còn mã nguồn, tải .md mùng 1 Tết được). Sau deploy: màn mật mã live, chặn mạng ngay trong trình duyệt nên không có lần nhập sai nào tới máy chủ; báo đúng hai loại lỗi và giữ số đã gõ.
- `main` @ `372ed6b` lên máy chủ lúc 23:25:52 ngày 08/12/2026:
  - `git archive` (sha256 `6395a56b…`), 6342 tệp, `verify_source` ok, nạp `server` bằng `khk-web`;
  - chuyển `/opt/khk/current`, chỉ khởi động lại `khk-web`;
  - `/api/health` ok; `app.js`, `van-khan.js`, `index.html` qua `https://qhome.cloud/khk/` khớp repo.
- Bản quay về: `44a4959`. `/opt/khk/releases` nay có 7 bản, không xóa bản nào. Đĩa máy chủ: `rw`, dùng 17%.

## Đợt 03/12/2026: `44a4959` lên máy chủ (mở kho tàng, chuyển trang êm)

- Yêu cầu của anh Quân: sau mật mã có hiệu ứng mở kho tàng; đổi trang, đổi thẻ mượt hơn. Anh cho đưa lên khi qua hết kiểm tra.
- PR #116 (`chuyen-canh.css/js`, sửa `index.html`, `app.js`, `van-khan.js`, `phong-thuy.js`): 4 bước kiểm qua (pytest 1607 passed, 3 skipped), `browser_layout.cjs` qua 4 phần.
- `main` @ `44a4959` lên máy chủ lúc 00:36 ngày 03/12/2026, chỉ khởi động lại `khk-web`. Mã băm `chuyen-canh.js`, `chuyen-canh.css`, `app.js`, `index.html`, `server.py` khớp repo; `/api/health` ok; tệp tĩnh qua `https://qhome.cloud/khk/` khớp repo; trang mật mã ở 390px và 1440px không lỗi console. Màn mở kho với mật mã thật chưa thử trên máy chủ (đã thử với mật mã tạm ở máy nhà).
- Bản quay về: `c6ea1ff`. `/opt/khk/releases` nay có 6 bản, không xóa bản nào.

## Đợt 02/12/2026: `c6ea1ff` lên máy chủ

- Ngày 30/11, hai bản từ nhánh chưa nhập `main` đã được đưa lên: `327cdb8` (`feat/desktop-wide-layout`) lúc 13:24:53, rồi `d2cfc88` (`fix/desktop-layout-and-page-motion`) lúc 22:20:43. Ghi chép của lượt 22:20 nằm trên nhánh `docs/2026-11-30-khk-layout-motion-live`, chưa vào `main`.
- PR #113 gộp `d2cfc88` với `main` (đã có PR #112: 100dvh, thẻ nổi chỉ trên máy có chuột, câu báo xuất md), để bản đưa lên không làm mất bố cục màn rộng. PR #114 sửa lỗi máy chủ: POST bị từ chối trước khi đọc thân (401, 404, 413, 415, 429) để thân lại trên kết nối keep-alive, làm yêu cầu kế tiếp hỏng (400 hoặc 501); nay máy chủ đóng kết nối trong trường hợp đó.
- `main` @ `c6ea1ff` (#112 + #113 + #114) lên máy chủ lúc 23:22:09 ngày 02/12/2026. Bản quay về: `d2cfc88`.
- Trước lượt này `/opt/khk/releases` chỉ còn 4 bản: `d2cfc88`, `327cdb8`, `9baebdb`, `7615a7e`. Các bản cũ hơn ghi ở bảng dưới không còn trên máy chủ. Nay thêm `c6ea1ff`, không xóa bản nào.

## 1. Bản đang chạy

| Mục | Giá trị |
|---|---|
| Địa chỉ | `https://qhome.cloud/khk/` (qua Cloudflare và Nginx Proxy Manager) |
| Máy chủ | Máy chủ nhà, dịch vụ `khk-web.service` |
| Bản | `main` @ `2a78e25ef27b881d37f82f76877f928a9bde2953` (kính lỏng PR #150, cùng #147 đến #152; trên nền `b8a0344`) |
| Thư mục | `/opt/khk/current` → `/opt/khk/releases/2a78e25ef27b881d37f82f76877f928a9bde2953` |
| Đưa lên lúc | 16/12/2026, 18:06. Chỉ khởi động lại `khk-web`. |
| Bản quay lui trực tiếp | `b8a034450c77c7506a2a2dbb0df64b68485e35b3` (chạy từ 15/12 21:44 tới 16/12 18:06), rồi `88aa6dcafe589f80a1de7c93bd033b62fc8f7f6c` (chạy từ 12/12 11:29 tới 15/12 21:44), rồi `79aad5ac4c02eace2f227ed54977107fd1fc1e4c` (PR #131 + #132, chạy từ 11/12 16:05 tới 12/12 11:29), rồi `8ccfe93dc16006407f843dcfaa3fbf44c8361540` (PR #129, chạy từ 11/12 13:55 tới 16:05), rồi `9a23d04ea6e25ce1c80005d8125cee8e62569c63` (PR #127, chạy từ 11/12 01:02 tới 13:55; trước khi quay về bản này phải quay dashboard về `b886d32`), rồi `9c054e7010f547a915e557e38704abca3603ce70` (PR #125, chạy từ 09/12 23:04 tới 11/12 01:02), rồi `bd0a728bbc7d3442c85e27ebaa37e5ad46c8af06` (PR #123, chạy từ 09/12 21:10 tới 23:04), rồi `5d65d66d9a6f6299abcb91220444d75f2b7cc183` (PR #121, chạy từ 09/12 17:53 tới 21:10), rồi `372ed6b25cd3e29e6519f9268feaa3bc0e73cdad` (PR #118 + #119, chạy từ 08/12 23:25 tới 09/12 17:53), rồi `44a4959d6f8ea2cbc6b2c61b4cac4f1ab898ed2e` (PR #116, chạy từ 03/12 00:36 tới 08/12 23:25), rồi `c6ea1ffb55ab2b54c027b8bcbfc2bee7a29ceded` (PR #112–#114, chạy từ 02/12 23:22 tới 03/12 00:36), rồi `d2cfc882590c7970e8095a4cf94745a7c354b5fa` (`fix/desktop-layout-and-page-motion`, chạy từ 30/11 22:20 tới 02/12 23:22), rồi `327cdb817f16d4d484ef756263c8a07bb4a81364` (`feat/desktop-wide-layout`, chạy từ 30/11 13:24 tới 22:20), rồi `9baebdb5f02282e7ac2a556d7374b2f57db7abc9` (PR #110) |
| Bản từng chạy (ngày 02/12 trên máy chủ chỉ còn `d2cfc88`, `327cdb8`, `9baebdb`, `7615a7e` và `c6ea1ff`) | `7615a7eec4d7…` (PR #108, chạy từ 29/11 11:47 tới 12:55, gián đoạn vì cúp điện từ 11:59 tới 12:04), `7f4206e7d2c8…` (PR #106, chạy từ 29/11 10:25 tới 11:47), `ec3858ac072d…` (PR #104, chạy từ 29/11 09:25 tới 10:25), `6a241f35d3f5…` (PR #102, chạy từ 28/11 19:04 tới 29/11 09:25), `9d9491d0ef3d…` (PR #100, chạy từ 28/11 18:27 tới 19:04), `cb140175230b…` (PR #98, chạy từ 28/11 16:32 tới 18:27), `aa66d891fef9…` (PR #95, chạy từ 28/11 16:13 tới 16:32), `7a4c31874cbb…` (PR #84, chạy từ 28/11 11:07 tới 16:13), `8d17bbbc8a44…` (PR #82, chạy từ 28/11 10:34 tới 11:07), `db4057885f02…` (PR #79, chạy từ 28/11 08:53 tới 10:34), `931809967ac3…` (PR #73), `84a79065ceb7…` (PR #70), `4476364a20bc…` (PR #66), `65bd082eb8cd…` (PR #60), `2287b4215e3a…` (PR #50), `11e8e196e530…` (PR #48), `cacde389133e…` (PR #46) và `9f8663b37a2c…` |

Bản `88aa6dc` là `79aad5a` cộng PR #134 đến #140. Quay về bản trước, sau khi được duyệt (dashboard không cần đổi):

```bash
ln -sfn /opt/khk/releases/79aad5ac4c02eace2f227ed54977107fd1fc1e4c /opt/khk/current && systemctl restart khk-web
```

Bản `79aad5a` là `8ccfe93` cộng PR #131 và #132. Quay về `8ccfe93` (dashboard không cần đổi):

```bash
ln -sfn /opt/khk/releases/8ccfe93dc16006407f843dcfaa3fbf44c8361540 /opt/khk/current && systemctl restart khk-web
```

Bản `8ccfe93` là `9a23d04` cộng PR #129. Quay về `9a23d04`, sau khi được duyệt và sau khi đã quay dashboard về `b886d32` (dashboard mới lấy font, logo, icon từ `/khk/assets/`):

```bash
ln -sfn /opt/khk/releases/9a23d04ea6e25ce1c80005d8125cee8e62569c63 /opt/khk/current && systemctl restart khk-web
```

Bản `9a23d04` là `9c054e7` cộng PR #127 (sửa lỗi audit 10/12). Quay về `9c054e7`:

```bash
ln -sfn /opt/khk/releases/9c054e7010f547a915e557e38704abca3603ce70 /opt/khk/current && systemctl restart khk-web
```

Bản `9c054e7` là `bd0a728` cộng PR #125 (R2); quay về `bd0a728` thì thay SHA trong lệnh trên.

Bản `bd0a728` là `5d65d66` cộng PR #123 (K-14); quay về `5d65d66` thì thay SHA trong lệnh trên.

Bản `5d65d66` là `372ed6b` cộng PR #121 (R3); quay về `372ed6b` thì thay SHA trong lệnh trên.

Bản `372ed6b` là `44a4959` cộng PR #118 và #119 (sửa lỗi sau review); quay về `44a4959` thì thay SHA trong lệnh trên.

Bản `44a4959` là `c6ea1ff` cộng PR #116 (mở kho tàng, chuyển trang êm); quay về `c6ea1ff` thì thay SHA trong lệnh trên.

`d2cfc88` sửa biểu mẫu lệch trái, cụm ngày chồng lên ô hoặc nút bên cạnh, và hiệu ứng chuyển trang; phản hồi đến muộn sau khi rời trang không thay nội dung trang mới. Lệnh kiểm lại nằm trong [Bố cục desktop](../web/README.md#bố-cục-desktop-từ-1500-css-px).

Bản `327cdb8` mở rộng bố cục desktop từ 1.500 CSS px. Trang chủ xếp ba cột, lịch đặt chi tiết ngày bên cạnh và lá số chừa chỗ cho ngăn giải nghĩa. Bố cục nhúng giữ khung gọn.

- Lượt buổi sáng dừng trước khi ghi vì ext4 của máy chủ có `emergency_ro` và lỗi I/O. Lượt sau xác nhận mount `rw`, hết cờ `emergency_ro`, ổ đĩa còn khoảng 5,28 GiB sau triển khai. Giữ các release trước.
- Bốn bước kiểm README đạt trên đúng SHA với Python 3.12, 1.596 bài đạt và 6 bài bỏ qua. Bản thử đã kiểm desktop thật, các cỡ desktop 1.536, 1.920 và 2.560 CSS px, điện thoại mô phỏng 390 px và chế độ nhúng.
- SHA-256 gói `git archive` là `c7041523035027e2d74fdd6b5a14efc8eea9d7ed7930a4f011cfae2b2f62027e`. Máy chủ khớp checksum, đủ 6.246 tệp, qua kiểm niêm phong và nạp `server` bằng tài khoản `khk-web`.
- Sau khi chuyển symlink và khởi động lại riêng `khk-web`, API xác thực lấy được danh sách môn, lịch tháng mẫu đủ 30 ngày và lá số mẫu đủ 12 cung. Trang chủ, bản nhúng và health trả `200` qua LAN/WAN. `wide.css` và `app.js` khớp byte với Git ở cả hai đường.

Quay về bản trước của lượt `327cdb8`, sau khi được duyệt:

```bash
ln -s /opt/khk/releases/9baebdb5f02282e7ac2a556d7374b2f57db7abc9 /opt/khk/current.rollback
mv -T /opt/khk/current.rollback /opt/khk/current
systemctl restart khk-web
```

Bản `9baebdb` là `7615a7e` cộng PR #110: hình âm dương ở trang chủ quay liền mạch, hết giật 180° mỗi 40 giây. Vòng quay chậm dùng keyframe riêng `em-core-turn` từ 540° tới 900°. File đổi: `web/static/home-fx.css`, `web/tests/test_home_fx.py`. Không đổi gì khác.

Mốc quay lui trước đó của `9baebdb` (bản `7615a7e` còn lỗi âm dương giật):

```bash
ln -sfn /opt/khk/releases/7615a7eec4d7855ce4da5f32f3ff03f6786e6421 /opt/khk/current && systemctl restart khk-web
```

Bản `7615a7e` (chạy từ 29/11 11:47 tới 12:55, gián đoạn vì cúp điện từ 11:59 tới 12:04) gồm 2 PR sau `7f4206e` (PR #105 chỉ sửa tài liệu). Không phép tính nào đổi:

- #107: trang Về KHK ghi số sách theo thực tế. Thư tịch 133 bộ (trước là 127); đã đọc 98 bộ (80 đọc hết, 18 một phần), chưa đọc 35 bộ. Sách đọc tay mang nhãn viền đứt "Đọc phần dùng tới". Bỏ nhóm riêng "Phong thủy Huyền Không".
- #108: huy hiệu bát quái thay ô triện chữ 考 ở đầu trang và `hom-nay.html`; có favicon. Trang chủ có tên 考玄經 kèm nghĩa từng chữ, màn mở huy hiệu 1,6 giây và hình riêng cho sáu thẻ (`home-fx.css`, `home-fx.js`).

File máy chủ phát đổi so với `7f4206e`, đều trong `web/static`: sửa `nguon.json`, `ve-khk.js`, `ve-khk.css`, `index.html`, `hom-nay.html`, `fx.css`, `style.css`, `han.js`; thêm `home-fx.css`, `home-fx.js`, `favicon-16.png`, `favicon-32.png`, `favicon-48.png`, `apple-touch-icon.png`. Không đổi `web/server.py`, API, unit systemd, biến môi trường; không cài thêm gói.

Bản `7f4206e` (chạy từ 29/11 10:25 tới 11:47) là `ec3858a` cộng PR #106, sửa bốn lỗi ở trang Phong thủy (ba lỗi tìm thấy khi kiểm `ec3858a`, một lỗi cùng nguyên nhân tìm thấy khi sửa):

- Chạm một dòng ở thẻ Kết luận: trang cuộn tới đầu dòng, không canh giữa nữa.
- Nút "Tiếp: …" và "Xem đủ kết quả": tên bước không còn bị đầu trang che. Chỗ cuộn tới chừa chiều cao thật của đầu trang (`--head-h`, cập nhật khi đầu trang đổi chiều cao).
- Từ 960px, thẻ Kết luận dính dưới đầu trang; thẻ cao hơn màn hình thì cuộn trong thẻ.
- "Thêm căn": căn mới có `xay: ""`, không còn gọi `phi_tinh` thiếu năm.

File đổi so với `ec3858a`: `web/static/phong-thuy.js`, `phong-thuy.css`, `web/tests/test_phong_thuy_web.py`. Không đổi API, máy chủ, dữ liệu, unit systemd, biến môi trường; không cài thêm gói.

Bản `ec3858a` (chạy từ 29/11 09:25 tới 10:25) gồm 2 PR sau `6a241f3` (PR #101 chỉ sửa tài liệu):

- #103, đợt "Gọn giao diện":
  - Trang Phong thủy có thẻ Kết luận trên cùng, năm bước gập có dòng tóm tắt, cụm nút cho phần đọc thêm ở bước 3, 4, 5; điều kỵ đi liền cách sửa. API `xem_nha` trả thêm `khop` trong từng mục `cai_tao`, các trường cũ giữ nguyên.
  - Mọi chỗ nhập ngày dùng chung một ô Ngày / Tháng / Năm (`dateBox` ở `web/static/app.js`): Xem lá số, form các môn, Chọn ngày, Văn khấn.
  - Sửa bóng thừa sau nút Dương lịch / Âm lịch, Nam / Nữ ở trang Xem lá số. Thẻ hướng dẫn chỉ mở sẵn lần đầu vào trang.
- #104: ô ngày cúng ở Văn khấn chỉ soạn lại bài khi gõ xong ngày (rời cụm ô, bấm Enter hoặc chọn trên lịch).

File mã đổi so với `6a241f3`: `knowledge/tools/phong_thuy.py`; trong `web/static`: `app.js`, `chon-ngay.js`, `van-khan.js`, `huong-dan.js`, `phong-thuy.js`, `phong-thuy.css`, `style.css`. Không đổi `web/server.py`, `web/khk_api.py`, `web/phong_thuy_api.py`, unit systemd, biến môi trường; không cài thêm gói.

Bản `6a241f3` (chạy từ 28/11 19:04 tới 29/11 09:25) là `9d9491d` cộng PR #102: chữ "long mạch" ở nhóm truyền thuyết của tấm "Bồi bổ và giữ mạch" chạm được (`web/static/phong-thuy.js`: mục gập "Trấn yểm, khai mở long mạch" thêm `data-gloss-scan`, quét chú giải riêng; `web/tests/test_phong_thuy_web.py` kiểm thuộc tính này). Không đổi gì khác.

Bản `9d9491d` (chạy từ 28/11 18:27 tới 19:04) gồm 2 PR sau `cb14017` (PR #97 chỉ sửa tài liệu), đều ở trang Phong thủy:

- #99: phi tinh Huyền Không theo *Thẩm Thị Huyền Không Học*, ở bước 4. API `POST /api/phong-thuy` thêm `action: phi_tinh` (trường `huong`, `nam` hoặc `van`, `the`). Từ điển thêm 9 mục; trang Về KHK tách nhóm "Phong thủy Huyền Không".
- #100: bước 3 thêm bảng kiểm "Sông, rạch, kênh quanh nhà" (22 câu) và tấm "Bồi bổ và giữ mạch" (30 mục, chín sách; trấn yểm và khai mở long mạch ghi riêng là truyền thuyết, chưa có sách). Bước 4 thêm thành môn, chính thần và linh thần, Ngũ Hoàng và Thái Tuế của năm. API thêm `action: boi_mach`, `the_nuoc`; `phi_tinh` nhận thêm `nam_xem`; `xem_nha` nhận thêm `the_nuoc`. Từ điển thêm 11 mục.

File mã đổi so với `cb14017`: `knowledge/tools/phong_thuy.py`, `web/phong_thuy_api.py`, `web/nguon_khac.yaml`; `knowledge/phong_thuy/huyen_khong.yaml`, `boi_mach.yaml`, `the_nuoc.yaml` (ba tệp mới), `nguon.yaml`; trong `web/static`: `glossary.js`, `nguon.json`, `phong-thuy.css`, `phong-thuy.js`. Không đổi `web/server.py`, `web/khk_api.py`, unit systemd, biến môi trường; không cài thêm gói (PyYAML 6.0.2 có sẵn).

Bản `cb14017` (chạy từ 28/11 16:32 tới 18:27) là `aa66d89` cộng PR #98: bản in Phong thủy đen hết, kể cả ô tiêu đề bảng so các căn (`web/static/phong-thuy.css` thêm `body.pt-printing .pt-print * { color: #000; }` trong `@media print`; `web/tests/test_phong_thuy_web.py` kiểm dòng này). Không đổi gì khác.

Bản `aa66d89` (chạy từ 28/11 16:13 tới 16:32) gồm 9 PR sau `7a4c318` (PR #85, #94 chỉ sửa tài liệu). Đây là cả đợt "Thiết kế lại Phong thủy và lời giải dễ hiểu"; chủ nhà dặn làm xong hết mới đưa lên một lần:

- #86: `knowledge/phong_thuy/bo_tri.yaml` (bố trí nhà theo tám cung, thiên 論福元第二), API thêm `action: bo_tri`.
- #87: `ngu_hanh.yaml` (bài 五行生剋訣, 25 cặp), `noi_hinh.yaml` (19 câu thiên 8), `cai_tao.yaml` (12 cách sửa có sách); API thêm `ngu_hanh`, `noi_hinh`, `xem_nha` (gộp các bước cho một căn, không cộng điểm).
- #88: tra nghĩa mới: chữ gạch chấm chạm được, bỏ nút ⓘ rời; nút 典 nổi mở danh sách "Từ trên trang này", hai nút Gọn và Kèm nghĩa (khóa localStorage `khk.gloss`); điện thoại mở tấm trượt từ dưới lên. Từ điển thêm 34 mục Phong thủy.
- #89: trang Phong thủy thành luồng năm bước, hai lối vào (Đang chọn nhà, so tối đa 3 căn; Nhà đang ở). Khóa localStorage mới `khk.pt.flow`. Trang dùng lại kết quả đã tính vì máy chủ giới hạn 30 phép tính mỗi phút.
- #90: tờ tổng hợp tải file .md và In hoặc lưu PDF, soạn trên trình duyệt.
- #91: tấm "Giải thích vận"; sao năm tách riêng. Chú giải chọn nghĩa theo nhóm của trang (`data-gloss-group`).
- #92: ví dụ cho mười thập thần; thẻ Cách dùng cho Lục Hào, Trạch Nhật, Tam Thức, Lịch tiết khí.
- #93: Từ điển thêm Thước Lỗ Ban đủ hai mặt và Môn Quang; chưa làm phép đo cửa vì sách không cho độ dài ngày nay.
- #95: đá trấn theo thiên 10 論符鎮 (quyển 678) vào cách sửa có sách; `tuc_le.yaml` (mới) gồm 6 mục nhãn "Tục lệ, chưa có sách"; chế độ Chung cư với hai nút Theo cửa căn hộ / Theo ban công (API `xem_nha` thêm `ban_cong`, `lay`, trả `doi_chieu`, `tuc_le`). Từ điển thêm Vật trấn, Thạch Cảm Đương.

File mã đổi so với `7a4c318`: `knowledge/tools/phong_thuy.py`, `knowledge/phong_thuy/bo_tri.yaml`, `cai_tao.yaml`, `ngu_hanh.yaml`, `noi_hinh.yaml`, `tuc_le.yaml` (năm tệp mới), `nguon.yaml`, `web/phong_thuy_api.py`; trong `web/static`: `app.js`, `fx.css`, `glossary.js`, `han.js`, `huong-dan.js`, `phong-thuy.css`, `phong-thuy.js`, `style.css`. Không đổi `web/server.py`, `web/khk_api.py`, unit systemd, biến môi trường; không cài thêm gói (PyYAML 6.0.2 có sẵn trên máy chủ).

Bản `7a4c318` (chạy từ 28/11 11:07 tới 16:13) thêm 2 PR sau `8d17bbb`: trang Về KHK có thêm nhóm và sách mới, trang Phong thủy có thêm phần Thế đất. Phép tính của các môn cũ không đổi:

- #83: trang Về KHK thêm nhóm Văn khấn, nhóm "Phong thủy, sách đang tìm bản", 2 sách Huyền Không; thư tịch 127 bộ (`web/static/nguon.json` sinh lại, `web/nguon_khac.yaml`, `knowledge/phong_thuy/nguon.yaml`).
- #84: trang Phong thủy thêm phần Thế đất: bảng kiểm 37 câu của *Dương Trạch Thập Thư* (`knowledge/phong_thuy/the_dat.yaml`), API thêm `action: the_dat`. Lựa chọn chỉ lưu trong localStorage (khóa `khk.pt.*`), không gửi lên máy chủ.

So với `db40578`, file mã đổi gồm: `web/server.py`, `web/phong_thuy_api.py` (mới), `knowledge/tools/phong_thuy.py`, `knowledge/phong_thuy/nguon.yaml`, `son24.yaml`, `the_dat.yaml` (mới); trong `web/static`: `app.js`, `han.js`, `huong-dan.js`, `index.html`, `nguon.json`, `phong-thuy.js` (mới), `phong-thuy.css` (mới). `knowledge/tools/phong_thuy.py` cần PyYAML; trên máy chủ đã có sẵn (6.0.2), không cài thêm. Không đổi unit systemd, không đổi biến môi trường, `web/khk_api.py` không đổi.

Bản `8d17bbb` (chạy từ 28/11 10:34 tới 11:07) gồm 2 PR sau `db40578` (PR #80 chỉ sửa tài liệu). Có mục mới Phong thủy:

- #81: thêm `.claude/` (bộ skill KB 2.0.5, gói văn phong 1.2.0) và `kb/`. Chỉ dùng cho Claude Code; web không đọc, không đổi gì khi chạy.
- #82: API `POST /api/phong-thuy` (`web/phong_thuy_api.py`, đăng ký trong `web/server.py`), trang `#phong-thuy` (Tọa hướng có vòng la bàn, Vận năm có chín cung sao năm, Theo tuổi), ô thứ 6 ở trang chủ, mục Phong thủy trên menu. `knowledge/tools/phong_thuy.py` thêm sao năm.

Bản `db40578` (chạy từ 28/11 08:53 tới 10:34) gồm 5 PR sau `9318099` (PR #74 chỉ sửa tài liệu). Có mục mới Văn khấn; phép tính của các môn cũ không đổi:

- #75: dữ liệu `knowledge/van_khan/` (`nguon.yaml`, `hanh_khien.yaml`, `bai/*.yaml`) và công cụ `knowledge/tools/van_khan.py`.
- #76: API `POST /api/van-khan` (`web/van_khan_api.py`, đăng ký trong `web/server.py`), trang `#van-khan` (`web/static/van-khan.js`, `van-khan.css`), ô thứ 5 ở trang chủ, chế độ Đọc khi khấn.
- #77: thêm 10 lễ, Thanh minh theo tiết khí; Chọn ngày có nút mở bài khấn; nút tải file .md và nút In hoặc lưu PDF (làm trên trình duyệt).
- #78: thêm 5 lễ giỗ và vòng đời, Đoan Ngọ; ô Tên bé. Tổng 20 lễ.
- #79: Phong thủy P1, chỉ thêm `knowledge/phong_thuy/` và `knowledge/tools/phong_thuy.py`; web chưa dùng.

Tên người khấn, nơi ở, tên bé chỉ lưu trong localStorage của máy người dùng (khóa `khk.vk.*`), không gửi lên máy chủ. File mã đổi: `web/server.py`, `web/van_khan_api.py` (mới), `knowledge/tools/van_khan.py` (mới); trong `web/static`: `app.js`, `chon-ngay.js`, `han.js`, `huong-dan.js`, `index.html`, `style.css`, `van-khan.js` (mới), `van-khan.css` (mới). `knowledge/tools/van_khan.py` cần PyYAML; trên máy chủ đã có sẵn (6.0.2, `/usr/bin/python3` 3.13.5), không cài thêm. Không đổi unit systemd, không đổi biến môi trường, `web/khk_api.py` không đổi.

Các commit trên `main` chỉ sửa tài liệu (như file này) thì không cần đưa lên.

Bản `9318099` (chạy từ 27/11 16:11 tới 28/11 08:53) gồm 2 PR sau `84a7906` (PR #71 chỉ sửa tài liệu). Không PR nào đổi phép tính:

- #72: chặn trình duyệt tự ép nền tối. Thẻ meta `color-scheme` đổi theo giao diện đang hiện (`only light` hoặc `only dark`), thêm thẻ meta `darkreader-lock`, CSS `color-scheme: only light / only dark`.
- #73: mỗi lựa chọn một nút riêng. Cụm ba nút Sáng, Tối, Tự động (`#theme-seg`) và cụm ba nút cỡ chữ Vừa, To, Rất to (`#text-seg`) thay hai nút bấm xoay vòng cũ. Màn hẹp dưới 720px, đầu trang chỉ giữ con dấu. Khóa localStorage không đổi (`khk.theme`, `khk.text`).

File sửa trong `web/static`: `theme-boot.js`, `app.js`, `hom-nay.js`, `index.html`, `hom-nay.html`, `style.css`, `fx.css`, `hom-nay.css`; thêm `web/tests/test_theme.py`. Không thêm thư viện ngoài, không đổi unit systemd, không đổi biến môi trường; `web/server.py`, `web/khk_api.py`, `skills/` không đổi.

Bản `84a7906` (chạy từ 27/11 06:44 tới 16:11) gồm 3 PR sau `4476364` (PR #67 chỉ sửa tài liệu). Không PR nào đổi phép tính:

- #68: câu chữ trên web: Từ điển, bảng chữ Hán, câu ngày giao tiết ở Lịch, thông báo mật mã, nút xuất file.
- #69: lời ở mục "Ghi chú nguồn" của Tam Thức, Tử Vi, Lục Hào, Bát Tự; câu nhắc đầu Sổ vận mệnh.
- #70: font dễ đọc cho người lớn tuổi: chữ thường Lexend, tiêu đề Noto Serif (thay Be Vietnam Pro và Cormorant); cỡ gốc 17px, giãn dòng 1.7, chữ phụ đậm hơn. 9 file font cũ trong `web/static/fonts/` thay bằng 6 file mới (`lexend-*`, `notoserif-*`).

Không thêm thư viện ngoài, không đổi unit systemd, không đổi biến môi trường, không đổi `web/khk_api.py`.

Bản `4476364` (chạy từ 27/11 00:00 tới 06:44) gồm 5 PR sau `65bd082` (PR #61 chỉ sửa tài liệu):

- #62: đối chiếu sách đợt 3. Bảng đối chiếu từ 19 lên 28 điểm; nhãn nguồn bát thần Kỳ Môn; ghi chú Tam Nương, Kim Lâu, Hoang Ốc, Tam Tai là tục lệ.
- #63: Kỳ Môn gọi tên Lục nghi kích hình; Bát Tự thêm Nguyệt Đức Hợp vào thần sát; dòng tham khảo Nhận can âm (không tính điểm); ghi chú nguồn nạp giáp Lục Hào.
- #64: lá số Bát Tự và file md hiện nhóm "Tham khảo: Nhận can âm"; thêm chú giải.
- #65: đối chiếu sách đợt 4. Sổ đối chiếu 42 điểm, sổ sách đã đọc `sources/doc_sach_tong_hop.json`.
- #66: trang Về KHK hiện số sách đã đọc (91/125 bộ, 6,2 triệu chữ, 62.381 câu trích, 42 điểm đối chiếu) và nhãn "Đã đọc" ở từng sách.

Không thêm thư viện ngoài, không đổi unit systemd, không đổi biến môi trường, không đổi `web/server.py`, `web/khk_api.py` hay `artifact/`.

Bản `65bd082` (chạy từ 26/11 12:44 tới 27/11 00:00) gồm 9 PR sau `2287b42`:

- #52: ô "Việc khác…" ở Chọn ngày gọn theo nhóm; "Ghi chú nguồn" không in mã máy.
- #53: trang Về KHK, giới thiệu và toàn bộ nguồn chia nhóm.
- #54: xuất file Markdown cho lá số và quẻ Mai Hoa (API mới `POST /api/xuat-md`).
- #55: ghi chú nguồn và lời giải viết bằng lời thường (có sửa các CLI trong `skills/`).
- #56: màn mở đầu của logo, bố cục 2 cột ở màn rộng, Từ điển gấp nhóm.
- #57: Bát Tự đối chiếu chéo 11 bộ sách, thêm Thiên Đức, 14 thẻ lời sách mới; Sổ vận mệnh thêm bài Trích Thiên Tủy.
- #58: Lục Hào in quái thân; Lục Hào và Thất Chính đối chiếu thêm 3 sách.
- #59: trang Về KHK hiện thư tịch 125 bộ trong một danh sách liền.
- #60: Sổ vận mệnh thêm 106 thẻ Cùng Thông Bảo Giám; Thất Chính in cung theo độ 28 tú; lời quái thân Lục Hào; đối chiếu thêm 12 sách nền.

Bản đó không thêm thư viện ngoài, không đổi unit systemd hay biến môi trường; `web/server.py` chỉ thêm `import xuat_md` và đường `xuat-md`.

Nhật ký vận hành của máy chủ (dịch vụ, cấu hình, việc bảo mật còn mở) nằm ở repo `qhome-homepage`: `docs/CURRENT_STATE.md` và `docs/CHANGELOG.md`.

## 2. Đợt 25–26/11/2026: dễ hiểu cho người mới

Yêu cầu của chủ nhà: người chưa biết gì về thuật số, nhất là người lớn tuổi xem trên điện thoại, vẫn xem và hiểu được; câu chữ ngắn, dễ hiểu.

| PR | Nội dung | Sửa ở đâu |
|---|---|---|
| #47 (`8cc3d5e`) | Hướng dẫn cho người mới: menu 6 mục và trang Công cụ khác; nút cỡ chữ Aa (3 mức); thẻ Cách dùng / Cách đọc ở mỗi trang; chỉ từng bước trên lá số (8 bước); chạm một ô để đọc giải thích; chế độ Đọc từng ô; lời thường cho 251 thuật ngữ và 22 sao phụ mới | `web/static/huong-dan.js` (mới), `glossary.js`, `app.js`, `index.html`, `style.css`, `theme-boot.js`, `fx.js`, `fx.css` |
| #47, lượt soát toàn trang | Thẻ hướng dẫn đổi theo bước đang làm; bấm lại mục menu thì về màn nhập; Chọn ngày mở lịch tháng trên điện thoại, nhãn lời thường; Bát Tự đọc can chi tiếng Việt; Hỏi một việc (Mai Hoa) thành bảng từng dòng; Sổ vận mệnh gấp theo mục; ô nhập 16px, nút "i" dễ chạm; sửa tràn và đè chữ ở cỡ chữ to; sửa 13 câu chú giải | `web/static/app.js`, `chon-ngay.js`, `huong-dan.js`, `glossary.js`, `style.css` |
| #50 (`2287b42`) | Bảng giải thích ô không che lá số: màn rộng (từ 1180px) bảng đứng ở cạnh phải, màn hẹp có thanh Thu gọn; thẻ chú giải nổi trên bảng; Escape đóng thẻ chú giải trước rồi mới đóng bảng | `web/static/style.css`, `huong-dan.js`, `glossary.js`, `han.js` |
| #48 (`11e8e19`) | Sổ vận mệnh viết bằng lời thường: không in mã máy, can chi đọc tiếng Việt kèm chữ Hán, ngày dd/mm/yyyy. JSON giữ nguyên mọi mã | `skills/khk-van-menh/scripts/so_van_menh.py` (hàm `render_md`), `SKILL.md` |

Chi tiết từng thay đổi của web: `web/README.md`, mục "Hướng dẫn cho người mới".

Ranh giới không đổi: không phán, không đoán; không ghép lời sách thành lời phán cho lá số; lớp sao theo sách Việt chỉ ghi vị trí. Bảng giải thích từng ô của lá số không trích lời sách cổ của từng sao; lời sách chỉ nằm ở mục Lời sách của Sổ vận mệnh, kèm câu "không phải lời đoán cho lá số này".

## 3. Kiểm tra đã chạy

GitHub Actions không khởi động (tài khoản lỗi thanh toán), nên mọi bước chạy tại máy, theo mục "Kiểm tra trước khi merge" của `README.md`.

### Bản `c6ea1ff` (02/12/2026)

- Trước khi gộp, trên máy nhà: 4 bước kiểm README đạt cho bản gộp #113 (1599 passed, 3 skipped) và cho #114 sau khi dựng lại trên `main` mới (1603 passed, 3 skipped; verify_source ok trước và sau; `artifact/` không đổi). Test mới `test_rejected_post_body_does_not_poison_keep_alive` (401, 429, 404, 415) trượt cả 4 trên mã cũ. Cây tệp của `c6ea1ff` trùng bản đã kiểm.
- Trình duyệt trên máy nhà, mã `c6ea1ff`: 390, 1440, 1600 px, sáng và tối; trang chủ, Phong thủy (mở la bàn, 172° ra "Tọa Nhâm hướng Bính"), Văn khấn, Xem lá số, Lịch, Từ điển, Chọn ngày. Không cuộn ngang, không lỗi console; `wide.css` chỉ bật ở 1600.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `d2cfc88`, `khk-web` active. Đủ 6.339 tệp như Git, không tệp nào cho nhóm hay người khác ghi. Mã băm khớp Git: `fx.css`, `phong-thuy.css`, `style.css`, `van-khan.css`, `xuat-md.js`, `wide.css`, `index.html`, `app.js`, `server.py`. Nạp thử `server` bằng tài khoản `khk-web`: được.
- Sau khi đưa lên (23:22:09): `khk-web` active, NRestarts 0, journal không có lỗi hay cảnh báo. `api/health` 200; không mã thì `api/mon`, `api/phong-thuy` trả 401. Có mã (không in ra): `toa_huong` 172 ra "Tọa Nhâm hướng Bính", `api/van-khan` list ra 20 lễ. Gửi liền POST sai mã và `GET /api/health` trên một kết nối: chỉ một câu 401 kèm `Connection: close`, không còn 400/501.
- Qua `https://qhome.cloud/khk/`: `fx.css`, `phong-thuy.css`, `style.css`, `van-khan.css`, `xuat-md.js`, `wide.css` khớp Git. Trình duyệt 390 và 1600 px, sáng và tối: trang chủ hiện màn nhập mã, không cuộn ngang, không lỗi console; `wide.css` bật ở 1600. Thẻ Hôm nay (`hom-nay.html`) 200, hiện ngày và tứ trụ.
- Chưa kiểm: điện thoại thật, Safari; các trang sau màn nhập mã qua Cloudflare (đã kiểm trên máy nhà với cùng mã).

### Bản `9baebdb` (29/11/2026)

- Sau khi kiểm `7615a7e`, chủ nhà duyệt sửa lỗi âm dương, merge và đưa lên. Mã của `9baebdb` giống hệt nhánh đã kiểm trong PR #110.
- Chạy lại ở máy nhà trên `9baebdb`: `verify_source.py` ok; `pytest skills sources knowledge web` 1599 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng. Test mới `test_am_duong_quay_lien_mach` báo lỗi với CSS cũ, khi bỏ góc đầu của vòng quay, và khi chỉ đổi góc cuối của màn mở.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `7615a7e`, `khk-web` active. Chép xong thì chạy `sync` (nhà vừa cúp điện). Cả 6.245 tệp khớp mã băm với Git; không tệp nào cho nhóm hay người khác ghi. Nạp thử `server` (`python3 -B`, tài khoản `khk-web`): được, không sinh tệp mới.
- Sau khi đưa lên (12:55:46): `khk-web` active, không lỗi hay cảnh báo, NRestarts 0. `api/health` 200; không có mã thì `api/mon`, `api/phong-thuy` trả 401. Có mã (không in ra): `toa_huong`, `xem_nha`, `phi_tinh` và `api/van-khan` list trả đúng như trước. Tới 13:04 không có lần nhập sai mã, không có yêu cầu bị trả 429.
- Tệp công khai, so 5 tệp (`home-fx.css`, `home-fx.js`, `style.css`, `favicon-32.png`, `index.html`): trong mạng nội bộ khớp cả 5. Qua Cloudflare khớp 4, `home-fx.css` đã là bản mới; `index.html` chỉ khác đoạn script Cloudflare chèn.
- Trình duyệt (Chromium không giao diện qua Playwright; lệnh API trả lời từ máy nhà, không dùng mật mã):
  - Hình âm dương, theo dõi từng khung hình trong 90 giây, qua hai lần vòng quay lặp lại. Trước khi merge, mã chạy ở máy nhà: 5/5. Trên giao diện thật trong mạng nội bộ: 5/5 (1440px và 390px, nền sáng và tối, và chế độ giảm chuyển động). Qua Cloudflare: 2/2 (1440px nền sáng, 390px nền tối). Trừ chế độ giảm chuyển động (hình đứng yên), hình quay 9° mỗi giây, lệch tối đa 0,14° trong một khung hình, không quay ngược. Cùng phép đo trên `7615a7e` bắt được bước nhảy 179,9°.
  - Bộ 15 mục của `7615a7e`, chạy lại trong mạng nội bộ ở 1440px nền sáng và 390px nền tối: 13/15 mỗi tổ hợp. Hai mục chưa đạt đều do kịch bản. Một mục tìm tên vòng quay cũ (`spin`), còn số đo của mục này đạt. Mục kia là "diễn lại một lượt", kịch bản có cuộn trang giữa các thẻ (xem phần `7615a7e`); phần hình trên thẻ không đổi.
  - Ô "Huyền Kinh" trên qhome.cloud trả HTTP 200.
- Chưa kiểm: điện thoại thật, Safari. Lỗi CSP qua Cloudflare: chủ nhà chọn để nguyên (29/11/2026).

### Bản `7615a7e` (29/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1598 passed, 3 skipped; `artifact/` sạch.
- Lúc đưa lên, `origin/main` đúng bằng `7615a7e`. Chạy lại ở máy nhà trên `7615a7e`: `verify_source.py` ok; `pytest skills sources knowledge web` 1598 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `7f4206e`, `khk-web` active. Số tệp bằng số tệp trong Git (6.245); không tệp nào cho nhóm hay người khác ghi. 14 tệp `web/static` ở mục 1 khớp mã băm với repo. Nạp thử `server` (`python3 -B`, tài khoản `khk-web`): được, không sinh tệp mới.
- Sau khi đưa lên (11:47:00): `khk-web` active, không lỗi lúc khởi động, NRestarts 0. `api/health` 200; không có mã thì `api/mon` trả 401. Có mã (không in ra): `toa_huong` 172 ra "Tọa Nhâm hướng Bính"; `api/van-khan` list 20 lễ. Gọi lại sau sự cố bên dưới, kết quả như cũ.
- **Cúp điện lúc 11:59** (chủ nhà cho biết; nhật ký phù hợp): nhật ký của container dừng giữa chừng lúc 11:59:00, không có trình tự tắt máy; `last` ghi `crash`. Nhân hệ thống khởi động lúc 12:00:21. Đây là máy chủ khởi động lại. Container lên lúc 12:04:48. Trong lúc đó, máy nhà không phân giải được `qhome.cloud`, rồi nhận 502.
  - Trong container không có dấu hiệu KHK gây ra: không có lỗi hết bộ nhớ, dòng cuối của nhật ký là các yêu cầu tệp tĩnh của lần kiểm. Mức bộ nhớ của `7615a7e` trước sự cố không được ghi lại.
  - Sau sự cố: `khk-web`, `homepage`, `almanac-widget`, `homepage-ics` tự chạy lại, không unit nào lỗi. Cả 6.245 tệp của `7615a7e` khớp mã băm với Git; bản `7f4206e` đủ 6.237 tệp (chỉ đếm số tệp). Từ 11:47 tới 12:10 không có lần nhập sai mã, không có yêu cầu bị trả 429. Kiểm lại lúc 12:28: chưa khởi động lại lần nào từ 12:04, không unit nào lỗi, nhật ký trong container không có lỗi đọc ghi, ghi đĩa được; `qhome.cloud` và `/khk/` trả 200 trên cả hai đường.
- Tệp công khai, kiểm theo hai đường:
  - Từ máy nhà, `qhome.cloud` trỏ thẳng vào proxy trong nhà, không qua Cloudflare: 14 tệp khớp từng byte; `favicon-32.png` 200, `image/png`.
  - Qua Cloudflare (ép địa chỉ công khai, có `cf-ray`): 12 tệp khớp; `index.html` và `hom-nay.html` chỉ khác đoạn script Cloudflare chèn.
  - Mục "Qua `https://qhome.cloud/khk/`" của các bản trước không ghi đường đi. Hai lần có xem tiêu đề (`aa66d89`, `9d9491d`) đều không thấy `cf-cache-status`, nên các lần đó chưa chứng minh được tệp đã khớp qua Cloudflare.
- Trình duyệt (Chromium không giao diện qua Playwright), trên giao diện thật trong mạng nội bộ. Lệnh API được chặn trong trình duyệt và trả lời bằng `7615a7e` chạy ở máy nhà, không dùng mật mã. Phông chữ Hán mượn tạm từ Windows để đo chỗ đè chữ.
  - 1440px và 390px, nền sáng và tối, mỗi tổ hợp 15 mục: 56/60 đạt ở lượt đầy đủ. 4 mục chưa đạt là mục "diễn lại một lượt", mỗi tổ hợp một mục. Cả 24 lần rê chuột hoặc chạm đều làm hình diễn lại, nhưng có 5 lần hình vẫn còn diễn khi đã hết lượt. Kịch bản có cuộn trang giữa các thẻ, mà thẻ hiện lại trên màn hình thì cũng diễn một lượt. Kiểm lại không cuộn trang: chạm ở 390px, cả 6 thẻ diễn đúng một lượt ở nền sáng và tối; rê chuột ở 1440px nền sáng, thẻ Hỏi một việc diễn đúng một lượt (6,5 giây). Không kiểm lại riêng các thẻ khác ở 1440px.
  - Về KHK: "98/133", "80 đọc hết · 18 một phần · 35 chưa đọc", 6,2 triệu, 62.381, 42; "Đọc bản gốc"; "133 bộ". Lọc "Phong thủy" ra 25 sách, sáu sách mới ở cuối, nhãn "Đọc phần dùng tới" viền đứt. Liên kết Thẩm Thị Huyền Không Học tới `shicihui.com` trả 200. Lọc "Đã đọc" ra 98. Cuối trang ghi "Sổ đọc sách tính đến ngày 28/11/2026".
  - Trang chủ: huy hiệu bát quái ở đầu trang, không còn ô chữ 考; bốn tệp favicon đúng kích thước. Vòng ngoài của huy hiệu giữa trang xoay rồi dừng sau 1,6 giây, không có tia. Tên 考 玄 經 và dòng nghĩa đúng; chạm 玄 thì dòng đổi đúng, không có thẻ nào che.
  - Hình trên sáu thẻ không đè hay cắt chữ, cả lúc đứng yên lẫn lúc diễn. Thêm 9/9 trường hợp: 360px, 768px, 1024px, và cỡ chữ To, Rất to ở một số bề ngang.
  - Phong thủy, Xem lá số, Lịch, Từ điển mở được. `hom-nay.html` có huy hiệu, hiện ngày 29/11/2026. Không lỗi JS, không lỗi CSP trên đường nội bộ, không cuộn ngang. Ô "Huyền Kinh" trên qhome.cloud trả HTTP 200.
- Chưa đạt hoặc khác với prompt (các chức năng vẫn dùng được, nên không quay về bản cũ; việc 1 đã sửa ở PR #110, lên trong bản `9baebdb` lúc 12:55; việc 2 chủ nhà chọn để nguyên):
  1. Hình âm dương ở giữa huy hiệu trang chủ giật 180° mỗi 40 giây. Màn mở dừng ở 540°, còn `spin` chỉ ghi điểm cuối 360°, nên mỗi lượt chỉ quay nửa vòng rồi nhảy về điểm đầu. Đo theo từng khung hình: bước lớn nhất 179,7° ở 40,07 giây, tốc độ 4,5° mỗi giây. Ở `7f4206e` (màn mở dừng ở 1080°) bước lớn nhất là 2,1°, tốc độ 18° mỗi giây.
  2. "Console không có lỗi CSP" chưa đạt trên đường Cloudflare. Trang chủ và `hom-nay.html` mỗi trang có hai lỗi: CSP `script-src 'self'` chặn đoạn script Cloudflare chèn và `beacon.min.js` của `static.cloudflareinsights.com`. Không lỗi nào do mã KHK. `web/server.py` không đổi so với `7f4206e`; chưa đo `7f4206e` qua Cloudflare.
  3. Trang qhome.cloud không nhúng `hom-nay.html` (đã liệt kê mọi khung nhúng), chỉ có ô "Huyền Kinh". Vì vậy chỉ kiểm được `hom-nay.html` mở trực tiếp, không kiểm được "thẻ Hôm nay trên qhome".
- Chưa kiểm: điện thoại thật, Safari, biểu tượng trên tab của trình duyệt thật. Trên đường Cloudflare chỉ mở trang chủ, Về KHK và `hom-nay.html`, ở 1440px nền sáng và 390px nền tối.

### Bản `7f4206e` (29/11/2026)

- Sau khi kiểm `ec3858a`, chủ nhà chọn sửa lỗi trước, rồi duyệt merge PR #106 và đưa lên. Mã của `7f4206e` giống hệt nhánh đã kiểm trong PR.
- Chạy lại ở máy nhà trên `7f4206e`: `verify_source.py` ok; `pytest skills sources knowledge web` 1594 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng. Test mới `test_cuon_the_ket_luan_va_them_can` báo lỗi khi gỡ từng phần sửa (5 trường hợp) và khi đặt khối sticky trước quy tắc chung.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `ec3858a`, `khk-web` active. Số tệp bằng số tệp trong Git (6.237); không tệp nào cho nhóm hay người khác ghi. 5 tệp khớp mã băm với repo (`web/static/phong-thuy.js`, `phong-thuy.css`, `web/tests/test_phong_thuy_web.py`, `web/phong_thuy_api.py`, `knowledge/tools/phong_thuy.py`). Nạp thử `phong_thuy_api` và `server` (`python3 -B`, tài khoản `khk-web`): được, không sinh tệp mới; `phong_thuy.py --check` ok.
- Sau khi đưa lên (10:25:06): `khk-web` active, không lỗi hay cảnh báo trong journal, NRestarts 0. `api/health` 200; không có mã thì `api/mon`, `api/phong-thuy` trả 401. Có mã (không in ra): `toa_huong`, `xem_nha` (có `khop`), `phi_tinh` và `api/van-khan` list trả kết quả như ở bản `ec3858a`.
- Qua `https://qhome.cloud/khk/`: `phong-thuy.js`, `phong-thuy.css`, `app.js`, `style.css` khớp repo ngay.
- Trình duyệt (Chromium không giao diện qua Playwright):
  - Trước khi merge, chạy ở máy nhà: bộ kiểm riêng cho các lỗi trên đạt 4/52 trên mã cũ và 52/52 trên mã đã sửa; các trường hợp khó đạt 13/13; bộ 80 mục của `ec3858a` đạt 80/80. Bộ 80 mục lần này phải thấy tên dòng dưới đầu trang và không bỏ qua lỗi 422.
  - Sau khi đưa lên, trên giao diện thật ở `https://qhome.cloud/khk/`: 52/52 và 13/13. Lệnh API được chặn trong trình duyệt và trả lời bằng `7f4206e` chạy ở máy nhà; câu trả lời `api/health` đổi thành không cần mật mã. Trình duyệt không giữ mã nào, máy chủ không ghi lần nhập sai nào. Cách này kiểm tệp giao diện thật; API thật được kiểm riêng ở trên.
  - Hai bộ này gồm 1440px và 390px ở nền sáng và tối, cỡ chữ Rất to, chế độ Kèm nghĩa, màn 1280×620 và 1280×480. Tên dòng cách đầu trang 12–19px; dòng ở gần cuối trang thì nằm thấp hơn nhưng vẫn hiện đủ.
  - Trang thật không mã và ô trên qhome.cloud: 5/5 (như ở bản `ec3858a`).
- Chưa kiểm: điện thoại thật sau khi nhập mật mã gia đình; Safari; nút lịch (`showPicker`); hộp thoại in thật của trình duyệt.

### Bản `ec3858a` (29/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1593 passed, 3 skipped; `artifact/` sạch.
- Lúc đưa lên, `origin/main` đúng bằng `ec3858a`. Chạy lại ở máy nhà trên `ec3858a`: `verify_source.py` ok; `pytest skills sources knowledge web` 1593 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `6a241f3`, `khk-web` active. Số tệp bằng số tệp trong Git (6.237); không tệp nào cho nhóm hay người khác ghi. 8 tệp khớp mã băm với repo (`knowledge/tools/phong_thuy.py`; `web/static/app.js`, `chon-ngay.js`, `van-khan.js`, `huong-dan.js`, `phong-thuy.js`, `phong-thuy.css`, `style.css`). Nạp thử `phong_thuy_api` và `server` (`python3 -B`, tài khoản `khk-web`): được, không sinh tệp mới. `phong_thuy.py --check`: `{"ok": true, "errors": []}`.
- Sau khi đưa lên (09:25:43): `khk-web` active, không lỗi hay cảnh báo trong journal, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` và `api/phong-thuy` trả 401.
- Có mã (đọc trong `/etc/khk/khk.env` trên máy chủ, không in ra), gọi thẳng `http://127.0.0.1:8090`, cách nhau 3 giây:
  - `toa_huong` 172: "Tọa Nhâm hướng Bính".
  - `xem_nha` 坎/45/bếp 離: "Tọa Khôn hướng Cấn", `dem` hợp 0, kỵ 2, ghi 1. Cả 5 mục `cai_tao` có `khop`; `doi_cua` là `{"sao_xau": ["cua"]}`.
  - `phi_tinh` 180/2015/2026: "Tọa Tý hướng Ngọ", vận 8.
  - `POST api/van-khan` `{"action":"list"}`: 20 lễ.
- Qua `https://qhome.cloud/khk/`: `app.js`, `phong-thuy.js`, `phong-thuy.css`, `style.css`, `chon-ngay.js`, `van-khan.js`, `huong-dan.js` khớp repo ngay.
- Trình duyệt (Chromium không giao diện qua Playwright): 1440px và 390px, mỗi bề ngang cả nền sáng và nền tối. Các bước cần mật mã chạy trên chính mã `ec3858a` ở máy nhà (cổng 8095, mã thử riêng, nới giới hạn phép tính và số yêu cầu cho lần chạy thử). Mỗi tổ hợp 20 mục: 76/80 đạt. 4 mục chưa đạt là cùng một mục ở cả bốn tổ hợp (lỗi 1 bên dưới).
  - Phong thủy: thẻ Kết luận nằm trên các bước ở 390px, nằm ở cột phải ngang bước 1 ở 1440px. Năm bước gập mở được. Năm sinh 1992 (Nam): thẻ hiện "Tọa Tý hướng Ngọ", 1 điều kỵ, 4 cách sửa, 0 điều hợp.
  - Bước 3 có bốn nút (Quanh nhà; Trong nhà; Sông, rạch; Bồi bổ, giữ mạch); bấm một điều thì hiện câu chữ Hán và lời dịch. Bước 4 có ba nút; "Năm xây xong" 2015 ra bàn chín ô. Bước 5 có Cần sửa, Hợp, Ghi lại, Tục lệ; chạm một dòng ở Cần sửa thì hiện lời sách và khối "Cách sửa trong sách".
  - Tải file .md được; bản in chỉ có tờ tổng hợp, chữ đen. Thêm căn 2: bước 5 có bảng so hai căn. Chữ "long mạch" ở nhóm truyền thuyết vẫn được gạch chấm.
  - Xem lá số: hai cụm nút không còn bóng thừa, cụm nút đầu trang vẫn có thanh trượt. Gõ 1551990 ra 15 / 5 / 1990, ngày gửi đi là `1990-05-15 14:30`, lá số hiện ra. Âm lịch nhận ngày 30 tháng 2.
  - Chọn ngày: ô ngày sinh của từng người là ba ô; Xem lịch ra lịch. Văn khấn: gõ 1 / 1 / 2027, ba ô giữ nguyên và bài chưa soạn lại; bấm Enter thì ra "24 tháng Mười một, năm Bính Ngọ". Bát Tự (mở từ Công cụ khác): "Điền ví dụ" ra 15 / 5 / 1990 và 14:30, bấm Tính ra kết quả.
  - Thẻ "Cách dùng" mở sẵn lần đầu, lần sau gập, chạm thì mở. Lịch, Từ điển, Về KHK mở được. Không cuộn ngang, không lỗi JS; riêng lỗi 422 ghi ở lỗi 3 bên dưới.
  - Trang thật (không mã), 1440px nền sáng và 390px nền tối, cùng ô trên qhome.cloud: 5/5 đạt. Trang nạp mã mới, hiện ô nhập mật mã, không lỗi JS, không cuộn ngang; `hom-nay.html` hiện ngày 29/11/2026; ô "Huyền Kinh" trên qhome.cloud hiện biểu tượng, trạng thái HTTP 200.
- Lỗi tìm thấy (các chức năng vẫn dùng được, nên không quay về bản cũ; cả ba đã sửa ở PR #106, lên trong bản `7f4206e` lúc 10:25):
  1. Chạm một dòng trong thẻ Kết luận: bước 5 mở đúng dòng, nhưng tên dòng nằm ngoài màn hình. `ptGoto` cuộn với `block: "center"`, còn dòng đã mở cao hơn màn hình. Đo với năm sinh 1992: dòng cao 1.042px ở 1440px và 1.495px ở 390px; tên dòng cách mép trên màn hình 65px và 320px về phía trên. Yêu cầu "cuộn tới đúng dòng" chưa đạt. Phép kiểm đầu chỉ xét dòng có nằm một phần trong màn hình nên báo đạt; đo lại vị trí tên dòng mới thấy lỗi.
  2. Từ 960px trở lên, thẻ Kết luận không dính khi cuộn và thấp hơn bước 1 16px. Trong `phong-thuy.css`, `.pt-kl { position: relative }` viết sau nên thắng `position: sticky; top: 16px` trong `@media`.
  3. Lỗi có từ trước, `6a241f3` cũng bị (đã chạy cùng thao tác để so): bấm "Thêm căn" thì căn mới không có trường `xay`, trang gọi `phi_tinh` không kèm năm và nhận 422 `VAN_INVALID`. Khung Huyền Không của căn đó hiện "Chưa tính được" tới khi gõ năm xây hoặc tải lại trang. Bảng so hai căn không bị ảnh hưởng.
- Chưa kiểm: điện thoại thật sau khi nhập mật mã gia đình; nút lịch (`showPicker`) trên mọi trình duyệt, kể cả Safari iOS; hộp thoại in thật của trình duyệt.

### Bản `6a241f3` (28/11/2026)

- Lúc kiểm `9d9491d` thấy trang Phong thủy không có chữ "Long mạch" nào chạm được (xem phần `9d9491d` bên dưới). Nguyên nhân: chú giải chỉ gạch chấm lần đầu mỗi mục trong một vùng `data-gloss-scan`; trong tấm "Bồi bổ và giữ mạch", "đứt mạch" ở dòng giới thiệu là tên khác của Long mạch nên được gạch trước, các chữ "long mạch" sau đó bị bỏ qua. "Khai mở long mạch" là tên khác của mục Trấn yểm. Chủ nhà chọn sửa trước; PR #102 sửa, chủ nhà duyệt merge và đưa lên.
- Chạy lại ở máy nhà trên `6a241f3`: `verify_source.py` ok; `pytest skills sources knowledge web` 1591 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng. Test mới báo lỗi trên mã cũ. Cây mã của `6a241f3` giống hệt nhánh đã kiểm trong PR.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `9d9491d`, `khk-web` active. Số tệp bằng số tệp trong Git (6.237); không tệp nào cho nhóm hay người khác ghi. 5 tệp khớp mã băm với repo (`web/static/phong-thuy.js`, `glossary.js`, `web/tests/test_phong_thuy_web.py`, `web/phong_thuy_api.py`, `knowledge/tools/phong_thuy.py`). Nạp thử `phong_thuy_api` và `server` (`python3 -B`, tài khoản `khk-web`): được; `phong_thuy.py --check` ok.
- Sau khi đưa lên (19:04:02): `khk-web` active, không lỗi hay cảnh báo trong journal, NRestarts 0. `api/health` 200; không có mã thì `api/mon`, `api/phong-thuy` trả 401. Có mã: chạy lại mọi phép gọi của bản `9d9491d` (`toa_huong`, `phi_tinh` ba lần, `van`, `boi_mach`, `the_nuoc` hai lần, `xem_nha` hai lần, `api/van-khan` list), kết quả giống hệt.
- Qua `https://qhome.cloud/khk/`: `phong-thuy.js`, `glossary.js`, `phong-thuy.css` khớp repo ngay; `phong-thuy.js` có dòng mới.
- Trình duyệt:
  - Mã `6a241f3` chạy ở máy nhà (mã thử riêng), 1440px nền sáng và 390px nền tối. Chữ "long mạch" trong "Trấn yểm long mạch" được gạch chấm và mở mục Long mạch (điện thoại: tấm trượt sát đáy màn hình), vẫn chạm được sau khi tấm vẽ lại; 8/8 đạt. Cả luồng Phong thủy của lần kiểm `9d9491d` chạy lại 11/11 đạt ở mỗi bề ngang (Phi tinh, Thành môn, Long mạch đều mở đúng mục), không lỗi JS, không cuộn ngang.
  - Trang thật (không mã): dựng tấm bằng chính hàm `ptBoiMach` đang chạy với dữ liệu thử nhỏ; chữ "long mạch" ở nhóm truyền thuyết được gạch chấm, mở mục Long mạch, ở cả hai bề ngang. Trang nạp mã mới, không lỗi JS; `hom-nay.html` hiện ngày 28/11/2026; ô "Huyền Kinh" trên qhome.cloud trả HTTP 200.
- Ảnh hưởng nhỏ: trong nhóm truyền thuyết, vài từ đã gạch chấm ở phần trên (thế đất, cửa nước, Dương Trạch) cũng gạch chấm lại, vì nhóm này quét riêng.
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã gia đình.

### Bản `9d9491d` (28/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1591 passed, 3 skipped; `artifact/` sạch.
- Lúc đưa lên, `origin/main` đúng bằng `9d9491d`.
- Chạy lại ở máy nhà trên `9d9491d` ngay trước khi đưa lên: `verify_source.py` ok; `pytest skills sources knowledge web` 1591 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `cb14017`, `khk-web` active. Số tệp bằng số tệp trong Git (6.237); không tệp nào cho nhóm hay người khác ghi. 10 tệp khớp mã băm với repo (`knowledge/tools/phong_thuy.py`, `web/phong_thuy_api.py`; `knowledge/phong_thuy/huyen_khong.yaml`, `boi_mach.yaml`, `the_nuoc.yaml`, `nguon.yaml`; `web/static/phong-thuy.js`, `phong-thuy.css`, `glossary.js`, `nguon.json`). Nạp thử `phong_thuy_api` và `server` (`python3 -B`, tài khoản `khk-web`): được, không sinh tệp mới. `python3 -B knowledge/tools/phong_thuy.py --check`: `{"ok": true, "errors": []}`.
- Sau khi đưa lên (18:27:24): `khk-web` active, không lỗi hay cảnh báo trong journal, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` và `api/phong-thuy` trả 401.
- Có mã (đọc trong `/etc/khk/khk.env` trên máy chủ, không in ra), gọi thẳng `http://127.0.0.1:8090`, cách nhau 3 giây:
  - `toa_huong` 172: "Tọa Nhâm hướng Bính".
  - `{"action":"phi_tinh","huong":180,"nam":2015,"nam_xem":2026}`: `ok: true`, "Tọa Tý hướng Ngọ", vận 8; ô giữa vận 8, sơn 4, hướng 3; `pham` "ha_thuy"; `nhap_tu` vận 3, năm 2084. `thanh_mon` 2 mục: 巽 (sao vận 7, dùng được, chính) và 坤 (sao vận 5, không dùng được). `luu_nien.so` 1, Ngũ Hoàng ở 離 (`toi_huong` true), Thái Tuế 午. `dem` tốt 0, kỵ 1, ghi 5.
  - `{"action":"phi_tinh","huong":176,"nam":2015}`: `kiem.loai` "sai_am_duong", `dung_the` true; ô giữa sơn 6, hướng 2; `nhap_tu` năm 2064.
  - `{"action":"phi_tinh","huong":180,"van":10}`: HTTP 422, `ok: false`, mã `VAN_INVALID`.
  - `{"action":"van","nam":2026}`: `linh_chinh` vận 9, chính thần 離 (Nam), linh thần 坎 (Bắc).
  - `boi_mach`: `ok: true`, 5 nhóm, 30 mục, có khối `truyen_thuyet`.
  - `the_nuoc`: `ok: true`, 4 nhóm, 22 mục; chọn `nam_xau` thì `dem` cát 0, hung 1, ghi 0.
  - `xem_nha` 坎/45/bếp 離: "Tọa Khôn hướng Cấn", hợp 0, kỵ 2, ghi 1. Thêm `the_nuoc: ["nam_xau"]`: hợp 0, kỵ 3, ghi 1; `boi_mach` có `khoi_nuoc`.
  - `POST api/van-khan` `{"action":"list"}`: 20 lễ.
- Qua `https://qhome.cloud/khk/`: `phong-thuy.js`, `phong-thuy.css`, `glossary.js`, `nguon.json` khớp repo ngay.
- Trình duyệt (Chromium headless shell qua Playwright, 1440px nền sáng và điện thoại 390px nền tối). Các bước cần mật mã chạy trên chính mã `9d9491d` ở máy nhà (cổng 8095, mã thử riêng, nới giới hạn phép tính cho lần chạy thử):
  - Bước 2 gõ 180, bước 3 có ba bảng kiểm: Quanh nhà, "Sông, rạch, kênh quanh nhà", Trong nhà. Tấm "Bồi bổ và giữ mạch" mở được, 5 nhóm, 30 mục; cuối tấm có mục gập "Trấn yểm, khai mở long mạch" nhãn "Truyền thuyết, chưa có sách" (sau đó chỉ còn phần "Ghi chú và chỗ còn suy luận").
  - Bước 4: khối "Phương hợp nước, phương hợp đất cao", vận 9, Chính thần ở Nam, Linh thần ở Bắc. "Năm xây xong" gõ 2015: "Tọa Tý hướng Ngọ · xây năm 2015, vận 8 (2004–2023)", bàn chín ô có "Trước mặt" và "Sau lưng"; dưới bàn có các mục Nhập tù, "Thành môn dùng được hay không", "Phương Thái Tuế của năm", mỗi mục có câu Hán kèm "(Thẩm Thị Huyền Không Học, quyển …)".
  - Đổi bước 2 thành 184: dòng đầu thành "… · lệch 4° về Quý (kiêm được) · dùng sao thế".
  - Bước 3 bấm "Thác đổ, nước đọng không nguồn, ghềnh cạn nhiều đá, nước réo ồn" (`nam_xau`): bước 5 có mục "Bồi bổ thế đất theo sách" (Đắp núi không ứng, khơi nước mới ứng).
  - Chạm "Phi tinh" và "Thành môn": mở đúng mục (màn rộng thẻ nổi, điện thoại tấm trượt sát đáy).
  - Về KHK có nhóm "Phong thủy Huyền Không" với Thẩm Thị Huyền Không Học. Xem lá số, Lịch, Chọn ngày, Văn khấn, Từ điển mở được. Không cuộn ngang, không lỗi JS.
  - Trang thật `https://qhome.cloud/khk/` (không mã): nạp mã mới (`ptPhiTinh`, `ptBoiMach`, `ptLinhChinh`; chú giải có Thành môn, Long mạch, Phi tinh), hiện ô nhập mật mã, không lỗi JS, không cuộn ngang, ở cả hai bề ngang. `hom-nay.html` hiện ngày 28/11/2026. Ô "Huyền Kinh" trên qhome.cloud trả HTTP 200.
- Lỗi nhỏ tìm thấy: trên trang Phong thủy không có chữ "Long mạch" nào chạm được, dù Từ điển có mục này. Trong tấm "Bồi bổ và giữ mạch", tiêu đề "Trấn yểm long mạch" chỉ gạch chấm "Trấn yểm"; "Khai mở long mạch" (cũng có mục riêng) không gạch chấm. Không ảnh hưởng phép tính, nên không quay về. Đã sửa ở PR #102, lên trong bản `6a241f3` (19:04).
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã gia đình; hộp thoại in thật của trình duyệt.

### Bản `cb14017` (28/11/2026)

- Lúc kiểm `aa66d89` thấy ô tiêu đề bảng so các căn in ra xám (xem phần `aa66d89` bên dưới). Chủ nhà chọn sửa trước; PR #98 sửa, chủ nhà duyệt merge và đưa lên.
- Chạy lại ở máy nhà trên `cb14017`: `verify_source.py` ok; `pytest skills sources knowledge web` 1132 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng. Test mới báo lỗi trên mã cũ (chưa có dòng CSS). Cây mã của `cb14017` giống hệt nhánh đã kiểm trong PR.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `aa66d89`, `khk-web` active. Số tệp bằng số tệp trong Git (6.231); không tệp nào cho nhóm hay người khác ghi. 5 tệp khớp mã băm với repo (`web/static/phong-thuy.css`, `phong-thuy.js`, `web/tests/test_phong_thuy_web.py`, `web/phong_thuy_api.py`, `web/server.py`). Nạp thử `phong_thuy_api` và `server` (`python3 -B`, tài khoản `khk-web`): được; `phong_thuy.py --check` ok.
- Sau khi đưa lên (16:32:35): `khk-web` active, không lỗi hay cảnh báo trong journal, NRestarts 0. `api/health` 200; không có mã thì `api/mon`, `api/phong-thuy` trả 401. Có mã: chạy lại cả 6 phép gọi Phong thủy và `api/van-khan` list như ở bản `aa66d89`, kết quả giống hệt.
- Qua `https://qhome.cloud/khk/`: `phong-thuy.css`, `phong-thuy.js`, `app.js`, `style.css` khớp repo ngay; `phong-thuy.css` có dòng mới.
- Trình duyệt:
  - Mã `cb14017` chạy ở máy nhà (mã thử riêng): 12/12 đạt. Thử ở 1440px và 390px, nền sáng và nền tối, in một căn và in hai căn: mọi chữ trong tờ in là `rgb(0, 0, 0)`, nền trắng, chỉ còn tờ in, không lỗi JS.
  - Trang thật (không mã), gắn một tờ in thử có bảng rồi giả lập in: mọi chữ đen ở cả nền sáng và nền tối.
  - Trang thật nạp mã mới, không lỗi JS, không cuộn ngang ở 1440px và 390px.
  - Ô "Huyền Kinh" trên qhome.cloud trả HTTP 200.
- Chưa kiểm: hộp thoại in thật của trình duyệt; điện thoại thật sau khi nhập mật mã gia đình.

### Bản `aa66d89` (28/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1132 passed, 3 skipped; `artifact/` sạch.
- Lúc đưa lên, `origin/main` là `87cff8b` (PR #96); commit này chỉ sửa `docs/` và `kb/`, nên vẫn đưa `aa66d89` lên.
- Chạy lại ở máy nhà trên `aa66d89` ngay trước khi đưa lên: `verify_source.py` ok; `pytest skills sources knowledge web` 1132 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `7a4c318`, `khk-web` active. 16 tệp khớp mã băm với repo (`knowledge/tools/phong_thuy.py`, `web/phong_thuy_api.py`; `knowledge/phong_thuy/bo_tri.yaml`, `cai_tao.yaml`, `ngu_hanh.yaml`, `noi_hinh.yaml`, `tuc_le.yaml`, `nguon.yaml`; `web/static/phong-thuy.js`, `phong-thuy.css`, `glossary.js`, `huong-dan.js`, `app.js`, `style.css`, `fx.css`, `han.js`). Số tệp bằng số tệp trong Git (6.231); thư mục 755, không tệp nào cho nhóm hay người khác ghi. Nạp thử `phong_thuy_api` trong thư mục bản mới (`python3 -B`, tài khoản `khk-web`): được. `python3 -B knowledge/tools/phong_thuy.py --check`: `{"ok": true, "errors": []}`.
- Sau khi đưa lên (16:13:18): `khk-web` active, không lỗi hay cảnh báo trong journal, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` và `api/phong-thuy` trả 401.
- Có mã (đọc trong `/etc/khk/khk.env` trên máy chủ, không in ra), gọi thẳng `http://127.0.0.1:8090`, cách nhau 3 giây:
  - `{"action":"toa_huong","huong":172}`: "Tọa Nhâm hướng Bính".
  - `{"action":"bo_tri","cung":"兌"}`: `ok: true`, vi "Đoài", 9 mục.
  - `{"action":"ngu_hanh","cung":"離"}`: vi "Ly", 8 phương.
  - `{"action":"noi_hinh","chon":["xuyen_tam"]}`: 19 mục, `dem` hung 1.
  - `{"action":"xem_nha","nguoi":["坎"],"huong":45,"bep":"離"}`: "Tọa Khôn hướng Cấn"; `dem` hợp 0, kỵ 2, ghi 1; `cai_tao` gồm `doi_cua`, `ngan_rieng`, `bep_phuong_xau`, `cao_thap`, `sua_dung_ngay`; không có trường điểm (dò cả cây JSON, không có khóa chứa `diem`, `score`, `point`); `tuc_le.nhan` "Tục lệ, chưa có sách", 6 mục; `lay` "cua", `doi_chieu` null.
  - `{"action":"xem_nha","nguoi":["坎"],"huong":45,"ban_cong":225,"lay":"ban_cong","the_dat":["duong_dam"]}`: "Tọa Cấn hướng Khôn"; `cai_tao` có `da_thach_cam_duong`; `doi_chieu` "Tọa Khôn hướng Cấn", sao Ngũ Quỷ; `tuc_le` mục đầu là `guong_bat_quai`.
  - `POST api/van-khan` `{"action":"list"}`: 20 lễ.
- Qua `https://qhome.cloud/khk/`: `phong-thuy.js`, `phong-thuy.css`, `glossary.js`, `huong-dan.js`, `app.js`, `style.css`, `fx.css`, `han.js` khớp repo ngay.
- Trình duyệt (Chromium headless shell qua Playwright, 1440px nền sáng và điện thoại 390px nền tối). Các bước cần mật mã chạy trên chính mã `aa66d89` ở máy nhà (`web/server.py`, cổng 8095, mã thử riêng, nới giới hạn phép tính cho lần chạy thử), vì em không nhập mật mã gia đình vào trình duyệt. 47 mục: 45 đạt (2 mục chạm nghĩa ở điện thoại đạt khi đo lại), 2 mục In hoặc lưu PDF (1440px và 390px) vướng cùng một lỗi màu chữ, ghi ở mục 4:
  - Có hai nút Đang chọn nhà và Nhà đang ở; năm bước đánh số 1–5 nối bằng đường dọc.
  - Bước 1, 1990 Nam: Cung Khảm, Đông tứ mệnh, lưới tám phương, phần "Ngũ hành của tám phương" 8 dòng.
  - Bước 2, 45: "Tọa Khôn hướng Cấn", mặt nhà nhãn Ngũ Quỷ; vòng 24 sơn có 12 sơn tô xanh, 12 sơn tô đỏ.
  - Bước 3, Bếp ở Nam (Ly): bước 5 hiện 2 điều sách nói kỵ và 5 cách sửa có sách.
  - Đang chọn nhà, Thêm căn, 180 ở căn 2: bước 5 có bảng so Căn 1 (Tọa Khôn hướng Cấn) và Căn 2 (Tọa Tý hướng Ngọ).
  - Bước 4: tấm "Giải thích vận" ghi "Năm 2026 nằm trong vận 9, kéo dài từ 2024 đến 2043"; phần "Sao năm 2026: Nhất Bạch vào giữa" tách riêng, lưới 9 ô.
  - Tải file .md: tải được `khk-phong-thuy-2026-11-28.md`, có "So các căn" và "Thời vận". In hoặc lưu PDF: gọi hộp thoại in; khi in chỉ còn tờ tổng hợp trên nền trắng; in xong tờ in được gỡ.
  - Chung cư, Theo ban công: hiện ô "Độ la bàn của hướng ban công" (225) và ô "Hướng cửa căn hộ (để đối chiếu)" (45); bước 5 có khối "Nếu lấy cửa căn hộ làm hướng" (Tọa Khôn hướng Cấn, Ngũ Quỷ). Bước 3 bấm "Nhiều đường đâm thẳng vào cửa": cách sửa có thẻ "Vật trấn" (Đặt đá Thạch Cảm Đương nơi đường đâm vào nhà); cuối bước 5 có mục gập "Tục lệ dân gian" nhãn "Tục lệ, chưa có sách", 6 mục.
  - Chạm Sinh Khí: màn rộng mở thẻ nổi, điện thoại mở tấm trượt sát đáy màn hình. Chạm "Thượng nguyên" ở trang Phong thủy ra mục Tam nguyên. Nút 典 ở góc phải dưới (cách mép 18px) mở "Từ trên trang này" với hai nút Gọn, Kèm nghĩa (21 từ). Lần đo đầu ở điện thoại lệch 40px vì đo lúc tấm còn đang trượt lên (hiệu ứng `gl-up` bắt đầu từ `translateY(40px)`); đo lại sau 0,8 giây thì đạt.
  - Xem lá số, Lịch, Chọn ngày, Văn khấn, Từ điển mở được. Không cuộn ngang, không lỗi JS ở cả hai bề ngang.
  - Trang thật `https://qhome.cloud/khk/` (không mã): nạp được mã mới (`showPhongThuy`, `ptTucLe`, `glossFab`, `phong-thuy.css`), có ô Phong thủy, hiện ô nhập mật mã, không lỗi JS, không cuộn ngang, ở cả hai bề ngang.
  - Ô "Huyền Kinh" trên qhome.cloud hiện biểu tượng, trạng thái HTTP 200.
- Lỗi tìm thấy: khi in bảng so các căn (từ 2 căn trở lên), ô tiêu đề hàng và cột (`th`) không đen. Quy tắc chung `th { color: var(--muted) }` trong `style.css` thắng quy tắc in của `.pt-print`. Nền sáng ra #4b453b (xám đậm); nền tối ra #c4beb0 (xám nhạt trên giấy trắng, khó đọc). Phần còn lại của tờ in đen; in một căn (không có bảng) thì đen hết. Không quay về bản cũ vì chức năng vẫn chạy và bản cũ không có tờ in này. Đã sửa ở PR #98, lên trong bản `cb14017` (16:32).
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã gia đình; hộp thoại in thật của trình duyệt; la bàn điện thoại (nút chỉ hiện trên máy có cảm biến).

### Bản `7a4c318` (28/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1112 passed, 3 skipped; `artifact/` sạch.
- Chạy lại ở máy nhà trên `7a4c318` ngay trước khi đưa lên: `verify_source.py` ok; `pytest skills sources knowledge web` 1112 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Prompt đưa lên ghi bản cũ là `db40578`, nhưng máy chủ đã chạy `8d17bbb` từ 10:34. Em dừng và báo; chủ nhà duyệt lại: đưa lên với bản cũ là `8d17bbb`.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `8d17bbb`, `khk-web` active. 11 tệp khớp mã băm với repo (`web/server.py`, `web/phong_thuy_api.py`, `knowledge/tools/phong_thuy.py`, `knowledge/phong_thuy/nguon.yaml`, `the_dat.yaml`; `web/static/phong-thuy.js`, `phong-thuy.css`, `app.js`, `han.js`, `index.html`, `nguon.json`). Số tệp bằng số tệp trong Git (6.226); không tệp nào cho nhóm hay người khác ghi. Nạp thử `phong_thuy_api` và `server` (`python3 -B`, tài khoản `khk-web`): được, không sinh tệp mới.
- Sau khi đưa lên (11:07:00): `khk-web` active, không lỗi hay cảnh báo lúc khởi động và sau các bước kiểm, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` và `api/phong-thuy` trả 401.
- Có mã (đọc trong `/etc/khk/khk.env` trên máy chủ, không in ra), gọi thẳng `http://127.0.0.1:8090`:
  - `POST api/phong-thuy` `toa_huong` 172: "Tọa Nhâm hướng Bính"; `van` 2026: vận 9, sao năm Nhất Bạch; `son`: 24 sơn.
  - `POST api/phong-thuy` `{"action":"the_dat","chon":["thanh_long","truoc_cao"]}`: 37 mục, `dem` cát 1, hung 1.
  - `POST api/van-khan` `{"action":"list"}`: 20 lễ.
- Trang chủ có `href="#phong-thuy"`; `src="phong-thuy.js"` đứng trước `src="app.js"`.
- Qua `https://qhome.cloud/khk/`: `phong-thuy.js`, `phong-thuy.css`, `app.js`, `han.js`, `index.html` và `nguon.json` khớp repo ngay.
- Trình duyệt (Chromium headless shell 1248 qua Playwright 1.63, bề ngang 1440px và điện thoại 390px), 49/49 mục đạt, trên chính mã `7a4c318` chạy ở máy nhà (cổng 8095, mã thử riêng):
  - Tọa hướng, Vận năm, Theo tuổi: như bản `8d17bbb` (172 ra "Tọa Nhâm hướng Bính"; 2026 Nhất Bạch ở giữa, Ngũ Hoàng ở Nam; 1992 Nam ra Cung Cấn).
  - Thế đất: 37 mục; bấm 4 mục "Bốn phía của nhà" thì hiện câu sách (謂之青龍 … 謂之元武), khung đếm ghi "4 câu sách nói tốt" và "Đủ bốn phía: sách gọi là đất quý nhất"; khung đếm `position: sticky`, nằm sát đáy màn hình (cách 12px) khi cuộn.
  - Về KHK: có nhóm Văn khấn và nhóm "Phong thủy, sách đang tìm bản"; Thư tịch 127 bộ.
  - Văn khấn và Chọn ngày mở được; không cuộn ngang; không lỗi console. Thẻ Hôm nay qua `https://qhome.cloud/khk/hom-nay.html`: HTTP 200, đúng ngày 28/11/2026.

### Bản `8d17bbb` (28/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1110 passed, 3 skipped; `artifact/` sạch.
- Chạy lại ở máy nhà trên `8d17bbb` ngay trước khi đưa lên (Python 3.12.3, pytest 9.2.0, PyYAML 6.0.4 trong venv tạm): `verify_source.py` ok; `pytest skills sources knowledge web` 1110 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: `/opt/khk/current` là `db40578`, `khk-web` active. 9 tệp khớp mã băm với repo (`web/server.py`, `web/phong_thuy_api.py`, `knowledge/tools/phong_thuy.py`, `knowledge/phong_thuy/nguon.yaml`; `web/static/phong-thuy.js`, `phong-thuy.css`, `app.js`, `han.js`, `index.html`). Số tệp bằng số tệp trong Git (6.225); không tệp nào cho nhóm hay người khác ghi. Nạp thử `phong_thuy_api` và `server` trong thư mục bản mới (`python3 -B`, tài khoản `khk-web`, PyYAML 6.0.2): được, không sinh tệp mới.
- Sau khi đưa lên (10:34:12): `khk-web` active, không lỗi hay cảnh báo lúc khởi động và sau các bước kiểm, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` và `api/phong-thuy` trả 401.
- Có mã (đọc trong `/etc/khk/khk.env` trên máy chủ, không in ra), gọi thẳng `http://127.0.0.1:8090`:
  - `POST api/phong-thuy` `{"action":"toa_huong","huong":172}`: `ok: true`, `goi` là "Tọa Nhâm hướng Bính".
  - `POST api/phong-thuy` `{"action":"van","nam":2026}`: Hạ nguyên 1984–2043, vận 9 (2024–2043), sao năm Nhất Bạch.
  - `POST api/phong-thuy` `{"action":"son"}`: 24 sơn.
  - `POST api/van-khan` `{"action":"list"}`: `ok: true`, 20 lễ trong 4 nhóm.
- Trang chủ có `href="#phong-thuy"`; `src="phong-thuy.js"` đứng trước `src="app.js"`.
- Qua `https://qhome.cloud/khk/`: `phong-thuy.js`, `phong-thuy.css`, `app.js`, `han.js` và `index.html` khớp repo ngay.
- Trình duyệt (Chromium headless shell 1248 qua Playwright 1.63, bề ngang 1440px và điện thoại 390px), 25/25 mục đạt:
  - Các bước cần mật mã chạy trên chính mã `8d17bbb` ở máy nhà (`web/server.py`, cổng 8095, mã thử riêng), vì em không nhập mật mã gia đình vào trình duyệt.
  - Tọa hướng: gõ 172, kim xoay (`--rot: 172deg`), vòng hiện chữ Hán 24 sơn, kết quả "Tọa Nhâm hướng Bính".
  - Vận năm: 2026 ra vận 9; lưới 9 cung có Nhất Bạch ở giữa, Ngũ Hoàng ở Nam (Ly).
  - Theo tuổi: 1992, Nam, ra lưới Bát Trạch, ô giữa "Cung Cấn · Tây tứ mệnh".
  - Văn khấn và Chọn ngày mở được; không cuộn ngang; không lỗi console.
  - Thẻ Hôm nay qua `https://qhome.cloud/khk/hom-nay.html`: HTTP 200, hiện ngày 28/11/2026 và tứ trụ.

### Bản `db40578` (28/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1089 passed, 3 skipped; `artifact/` sạch.
- Chạy lại ở máy nhà trên `db40578` ngay trước khi đưa lên: `verify_source.py` ok; `pytest skills sources knowledge web` 1089 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: `import yaml` chạy được bằng `/usr/bin/python3` của unit, dưới tài khoản `khk-web` (PyYAML 6.0.2). 9 tệp khớp mã băm với repo (`web/server.py`, `web/van_khan_api.py`, `knowledge/tools/van_khan.py`, `knowledge/van_khan/nguon.yaml`; `web/static/van-khan.js`, `van-khan.css`, `app.js`, `chon-ngay.js`, `index.html`). Số tệp bằng số tệp trong Git (6.074); không tệp nào cho nhóm hay người khác ghi. Nạp thử `van_khan_api` và `server` trong thư mục bản mới (`python3 -B`, tài khoản `khk-web`): được.
- Sau khi đưa lên (08:53:07): `khk-web` active, không lỗi hay cảnh báo lúc khởi động, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` và `api/van-khan` trả 401.
- Có mã (đọc trong `/etc/khk/khk.env` trên máy chủ, không in ra), gọi thẳng `http://127.0.0.1:8090`:
  - `POST api/van-khan` `{"action":"list"}`: `ok: true`, 20 lễ trong 4 nhóm (Tết, vòng đời, thường kỳ, nhà đất).
  - `POST api/van-khan` `{"bai":"giao_thua","ngay":"2027-02-05"}`: `ok: true`, bài có "Tần Vương", còn nguyên chỗ trống `{tin_chu}`.
- Trang chủ có `href="#van-khan"`, có `van-khan.css`; `src="van-khan.js"` đứng trước `src="app.js"`.
- Qua `https://qhome.cloud/khk/`: `van-khan.js`, `van-khan.css`, `app.js`, `chon-ngay.js`, `style.css` và `index.html` khớp repo ngay.
- Trình duyệt (Chromium không giao diện, bề ngang 1440px và điện thoại 390px), 31/31 mục đạt:
  - Các bước cần mật mã chạy trên chính mã `db40578` ở máy nhà (`web/server.py`, cổng 8095, mã thử riêng), vì em không nhập mật mã gia đình vào trình duyệt.
  - Văn khấn: chọn Nhà đất rồi Nhập trạch, gõ tên người khấn, tên hiện trong bài khấn; tên chỉ nằm ở `localStorage` (`khk.vk.tin_chu`).
  - "Tải file .md" tải được `van-khan-nhap_trach-<ngày>.md`, có tiêu đề, tên người khấn, mục Sắm lễ.
  - "In hoặc lưu PDF" gọi hộp thoại in; khi in chỉ còn bài khấn, chữ đen trên nền trắng; in xong tờ in được gỡ.
  - "Đọc khi khấn" phủ cả màn hình, chữ 28px ở màn rộng, 24px ở điện thoại (chữ thường 17px); Esc đóng lại.
  - Chọn ngày: chọn Động thổ, mở một ngày, có nút "Bài khấn động thổ"; bấm vào mở bài Động thổ làm nhà đúng ngày đó.
  - Không tràn ngang, không lỗi JS.
  - Trang thật `https://qhome.cloud/khk/` (không mã): nạp được `van-khan.js`, `van-khan.css`, có ô Văn khấn, hiện ô nhập mật mã, không lỗi JS, ở cả hai bề ngang.
  - Ô "Huyền Kinh" trên qhome.cloud hiện biểu tượng, trạng thái HTTP 200.
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã gia đình; hộp thoại in thật của trình duyệt (trình duyệt không giao diện không mở hộp thoại, em kiểm lệnh gọi và bản in giả lập).

### Bản `9318099` (27/11/2026)

- Trước khi merge (máy cloud, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1039 passed, 3 skipped; `artifact/` sạch.
- Chạy lại ở máy nhà trên `9318099` ngay trước khi đưa lên: `verify_source.py` ok; `pytest skills sources knowledge web` 1039 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: 10 tệp khớp mã băm với repo (`web/server.py`; `web/static/theme-boot.js`, `app.js`, `hom-nay.js`, `index.html`, `hom-nay.html`, `style.css`, `fx.css`, `hom-nay.css`; `web/tests/test_theme.py`). Số tệp bằng số tệp trong Git (6.040); không tệp nào cho nhóm hay người khác ghi.
- Sau khi đưa lên (16:11:26): `khk-web` active, không lỗi hay cảnh báo lúc khởi động, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` trả 401, `POST api/xuat-md` trả 401. `/` và `/hom-nay.html` có `<meta name="color-scheme" content="light dark">` và `<meta name="darkreader-lock">`; `/theme-boot.js` có `function set(mode)`; trang chủ có `id="theme-seg"` và `id="text-seg"`.
- Qua `https://qhome.cloud/khk/`: `theme-boot.js`, `app.js`, `hom-nay.js`, `style.css`, `fx.css`, `hom-nay.css` khớp repo ngay; `index.html`, `hom-nay.html` cũng khớp từng byte (lần này Cloudflare không chèn script).
- Trình duyệt (Chromium không giao diện, trên trang thật, bề ngang 1440px và điện thoại 390px):
  - Bấm Sáng, Tối, Tự động: giao diện, nút đang chọn, thẻ meta `only <giao diện>` và `color-scheme` đều đổi đúng; tải lại vẫn giữ. Tự động ra sáng (16:15–16:25, trước khi mặt trời lặn).
  - Bấm Vừa, To, Rất to: chữ 17px, 19,55px, 22,1px; tải lại vẫn giữ.
  - `hom-nay.html` theo giao diện đã lưu, nút của trang này cũng đổi được.
  - 390px: đầu trang ẩn tên, chỉ còn con dấu; hai cụm nút vừa màn; không tràn ngang ở cả ba cỡ chữ. Không lỗi JS.
  - Ô "Huyền Kinh" trên qhome.cloud hiện biểu tượng, trạng thái HTTP 200.
  - Lần chạy đầu ở 390px tải lại trang nhanh hơn giới hạn của chính `khk-web` (`KHK_RATE_PER_MIN` 240 yêu cầu mỗi IP mỗi phút, mọi đường dẫn) nên bị 429; chạy lại, cách 8 giây mỗi lần tải, đạt hết. Người dùng thường không chạm mức này.
  - Chữ 考 trên con dấu hiện ô vuông chỉ ở máy nhà, vì máy này không có font chữ Hán.
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật (và sau khi nhập mật mã); chế độ tự tối của Samsung Internet, Chrome Android trên máy thật.

### Bản `84a7906` (27/11/2026)

- Trước khi merge (máy cloud, từng PR #68–#70, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1037 passed, 3 skipped; `artifact/` sạch.
- Chạy lại ở máy nhà trên `84a7906` ngay trước khi đưa lên: `verify_source.py` ok; `pytest skills sources knowledge web` 1037 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: 17 tệp khớp mã băm với repo (`web/server.py`; `web/static/app.js`, `style.css`, `fonts.css`, `hom-nay.css`, `fonts/lexend-vietnamese.woff2`, `fonts/notoserif-vietnamese.woff2`, `glossary.js`, `han.js`, `lich.js`, `huong-dan.js`, `xuat-md.js`; năm CLI `tam_thuc_cli.py`, `tuvi_cli.py`, `luc_hao_cli.py`, `bat_tu_cli.py`, `so_van_menh.py`). Số tệp bằng số tệp trong Git (6.039); không tệp nào cho nhóm hay người khác ghi. `web/static/fonts/` chỉ còn 6 file `lexend-*`, `notoserif-*` và 2 file giấy phép OFL; không còn `cormorant-*`, `bevietnam-*`.
- Sau khi đưa lên (06:44:25): `khk-web` active, không lỗi hay cảnh báo lúc khởi động, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` trả 401, `POST api/xuat-md` trả 401. `/fonts/lexend-vietnamese.woff2` và `/fonts/notoserif-vietnamese.woff2` trả 200, `font/woff2`.
- Qua `https://qhome.cloud/khk/`: `style.css`, `fonts.css`, `app.js`, `glossary.js`, `han.js`, `lich.js`, `huong-dan.js`, `xuat-md.js` khớp repo ngay (Cloudflare không giữ tệp cũ lần này).
- Chạy thử trên máy chủ, gọi thẳng `khk_api.run_mon` (không qua HTTP, không dùng mật mã, `python3 -B`; không sinh tệp mới, số tệp vẫn 6.039), tất cả `ok`:
  - Tử Vi và Bát Tự 22/01/1990 10:00 nam.
  - Kỳ Môn giờ 27/11/2026 06:30; Thất Chính cùng giờ.
  - Thái Ất năm 2026: `warnings` có "Thái Ất Thống Tông Bảo Giám", không còn chữ 如.
  - Lục Hào một quẻ (hào 7 8 9 7 6 8).
  - Sổ vận mệnh (dữ liệu mẫu của API): câu nhắc đầu sổ bắt đầu bằng "Sổ này ghép các quy tắc truyền thống".
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã; trình duyệt không giao diện chưa chạy ở máy nhà để xem font mới.

### Bản `4476364` (27/11/2026)

- Trước khi merge (máy cloud, từng PR #62–#66, 4 bước của `README.md`): `verify_source.py` ok trước và sau; pytest 1037 passed, 3 skipped ở PR #66; `artifact/` sạch.
- Chạy lại ở máy nhà trên `4476364` ngay trước khi đưa lên: `verify_source.py` ok; `pytest skills sources knowledge web` 1037 passed, 3 skipped; `verify_source.py` lại ok; `git status --short artifact` rỗng.
- Trên máy chủ, trước khi chuyển: 8 tệp khớp mã băm với repo (`web/xuat_md.py`, `web/xem_ngay.py`, `web/static/app.js`, `ve-khk.js`, `nguon.json`, `skills/khk-bat-tu/scripts/bo_sung.py`, `skills/khk-tam-thuc/scripts/khk_qimen.py`, `skills/khk-luc-hao/scripts/luc_hao_cli.py`). Số tệp bằng số tệp trong Git (6.042); thư mục 755, tệp 644.
- Sau khi đưa lên: `khk-web` active, không lỗi lúc khởi động, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` trả 401, `POST api/xuat-md` trả 401.
- Tệp tĩnh `app.js`, `glossary.js`, `style.css`, `ve-khk.js`, `ve-khk.css`, `nguon.json` khớp repo, cả trên máy chủ lẫn qua `https://qhome.cloud/khk/`.
- Chạy thử trên máy chủ, gọi thẳng `khk_api.run_mon` và `xuat_md.build` (không qua HTTP, không dùng mật mã, `python3 -B`; số tệp vẫn 6.042), tất cả `ok`:
  - Bát Tự 22/01/1990 10:00 nam: có `than_sat_tham_khao` và có Nguyệt Đức Hợp.
  - Kỳ Môn giờ 27/11/2026 00:30 (giờ này không có Lục nghi kích hình nên không in dòng đó), Lục Hào một quẻ, Sổ vận mệnh JSON và Markdown.
  - Xuất Markdown lá số 22/01/1990 10:00: có mục "Tham khảo: Nhận can âm".
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã; trình duyệt không giao diện chưa chạy cho bản này ở máy nhà.

### Bản `65bd082` (26/11/2026)

- Trước khi merge (máy cloud): `verify_source.py` ok trước và sau; `pytest skills sources knowledge web`: 1020 passed, 3 skipped; `artifact/` sạch.
- Chạy lại ở máy nhà ngay trước khi đưa lên: `verify_source.py` ok; pytest 1020 passed, 3 skipped.
- Trên máy chủ, trước khi chuyển: 8 tệp khớp mã băm với repo (`web/server.py`, `web/xuat_md.py`, `web/static/app.js`, `index.html`, `nguon.json`, `skills/khk-tu-vi/scripts/tuvi_cli.py`, `skills/khk-bat-tu/scripts/bo_sung.py`, `knowledge/cards.yaml`). Số tệp bằng số tệp trong Git (6.041); thư mục 755, tệp 644.
- Sau khi đưa lên: `khk-web` active, không lỗi lúc khởi động, NRestarts 0. `api/health` 200. Không có mã thì `api/mon` trả 401, `POST api/xuat-md` trả 401.
- Tệp tĩnh `app.js`, `chon-ngay.js`, `ve-khk.js`, `xuat-md.js`, `nguon.json`, `index.html` khớp repo, cả trên máy chủ lẫn qua `https://qhome.cloud/khk/`.
- Chạy thử trên máy chủ, gọi thẳng `khk_api.run_mon` và `xuat_md.build` (không qua HTTP, không dùng mật mã; có `python3 -B` nên không sinh bytecode, số tệp vẫn 6.041): Tử Vi, Bát Tự, Thất Chính (`qizheng`), Kỳ Môn, Lục Hào, Sổ vận mệnh JSON và Markdown (6 mục, có thẻ Cùng Thông Bảo Giám), xuất Markdown lá số và quẻ Mai Hoa. Tất cả `ok`.
- Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã; trình duyệt không giao diện chưa chạy lại cho bản này ở máy nhà.

### Bản `2287b42` (26/11/2026)

- `pytest skills sources knowledge web`: 993 passed, 3 skipped.
- `migration_tools/verify_source.py`: ok.
- Trình duyệt (Chromium không giao diện; 390 px, 1440 px, chữ to, chữ rất to, nền sáng và tối): 33 mục bấm thử của web và 9 mục của Sổ vận mệnh đều đạt; không lỗi JS, không tràn ngang. Riêng bảng giải thích ô (PR #50) thử ở 8 cấu hình: 390, 1024, 1180, 1440, 1920 px, chữ rất to ở 390 và 1440 px, nền tối.
- Sau khi đưa lên: `khk-web` active, `api/health` 200, `api/mon` không mã trả 401; sáu tệp tĩnh chính khớp repo trên máy chủ và qua Cloudflare. Ở bản `11e8e19` đã chạy thử phần sinh Sổ vận mệnh trên máy chủ, ra đúng bản lời thường.

Chưa kiểm: bấm thử bằng tay trên điện thoại thật sau khi nhập mật mã (em không dùng mật mã gia đình).

## 4. Việc còn mở

| Việc | Ghi chú |
|---|---|
| Hạ tầng | Vài việc ở máy chủ, proxy và Cloudflare, chủ nhà làm; ghi ở repo riêng của qhome |
| GitHub Actions | Không chạy vì lỗi thanh toán; đang thay bằng kiểm tra tại máy |
| Nhánh tài liệu | `docs/2026-11-30-khk-layout-motion-live` (ghi chép lượt `d2cfc88` ngày 30/11) chưa vào `main`; phần chính đã chép vào tệp này |


Lỗi đã biết, không cần sửa (chủ nhà chọn để nguyên ngày 29/11/2026): khi mở trang chủ hoặc `hom-nay.html` qua Cloudflare, console của mỗi trang có hai lỗi CSP, do CSP chặn đoạn script Cloudflare chèn và `beacon.min.js`. Lỗi CSP khác hai lỗi này thì vẫn phải xem.

PR #134–#140 đã lên trong bản `88aa6dc` (12/12/2026, 11:29). PR #112–#114 đã lên trong bản `c6ea1ff` (02/12/2026, 23:22), cùng bố cục desktop của `d2cfc88` (đã chạy từ 30/11/2026, 22:20). PR #110 đã lên trong bản `9baebdb` (29/11/2026, 12:55); PR #107–#108 đã lên trong bản `7615a7e` (29/11/2026, 11:47); PR #106 đã lên trong bản `7f4206e` (29/11/2026, 10:25); PR #103–#104 đã lên trong bản `ec3858a` (29/11/2026, 09:25); PR #102 đã lên trong bản `6a241f3` (28/11/2026, 19:04); PR #99–#100 đã lên trong bản `9d9491d` (28/11/2026, 18:27); PR #98 đã lên trong bản `cb14017` (28/11/2026, 16:32); các PR #86–#95 đã lên trong bản `aa66d89` (28/11/2026, 16:13); các PR #83–#84 đã lên trong bản `7a4c318` (28/11/2026, 11:07); các PR #81–#82 trong bản `8d17bbb` (28/11/2026, 10:34; #81 chỉ có `.claude/` và `kb/`, web không đọc); các PR #75–#79 đã lên trong bản `db40578` (28/11/2026, 08:53; Phong thủy P1 ở #79 mới có dữ liệu và công cụ, web chưa dùng); các PR #72–#73 đã lên trong bản `9318099` (27/11/2026, 16:11); các PR #68–#70 đã lên trong bản `84a7906` (27/11/2026, 06:44); các PR #62–#66 đã lên trong bản `4476364` (27/11/2026, 00:00). Hai thay đổi dưới đây đã lên từ bản `65bd082` (26/11/2026, 12:44):

- Ô "Việc khác…" ở Chọn ngày hiện 23 việc đời thường xếp 6 nhóm; mục cuối "Xem đủ 93 việc theo sách…" mở danh sách đầy đủ kèm chữ Hán (`web/static/chon-ngay.js`, `CN_COMMON`). API không đổi.
- Phần gấp "Ghi chú nguồn" chỉ in câu giải thích; mã máy nằm ở `title` của dòng và trong JSON (`web/static/app.js`, `warnText`).

## 5. Cách đưa một bản mới lên

Cần chủ nhà duyệt trước khi merge và trước khi đưa lên.

1. Chạy đủ kiểm tra ở mục 3, merge PR vào `main`.
2. Trên máy có repo: `git archive <sha> | ssh <máy chủ> "mkdir /opt/khk/releases/<sha> && tar -x -C /opt/khk/releases/<sha>"`, rồi `chmod -R go-w` thư mục đó.
3. So mã băm vài tệp với repo.
4. `ln -sfn /opt/khk/releases/<sha> /opt/khk/current && systemctl restart khk-web`.
5. Kiểm: `systemctl is-active khk-web`, `curl http://127.0.0.1:8090/api/health`, rồi so tệp tĩnh qua `https://qhome.cloud/khk/`.
6. Giữ bản trước để quay lại; không xóa bản cũ khi chưa được duyệt.
7. Ghi lại ở file này và ở `qhome-homepage/docs/CHANGELOG.md`, `CURRENT_STATE.md`.

Không động tới: `homepage`, `almanac-widget`, `homepage-ics`, Cloudflare, crontab, tường lửa, NPM. Mật mã gia đình chỉ nằm trong `/etc/khk/khk.env`, không in ra, không ghi vào Git. Cloudflare có thể cho trình duyệt giữ tệp cũ tới 30 phút.
