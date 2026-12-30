# Phát hành và cài đặt `khk-web`

Chặng R5a của kế hoạch Rust (`KE_HOACH.md`, mục 6) dựng đường phát hành cho `khk-web` và lệnh `khk`, theo cách repo qdash đang làm. Bản phát hành chỉ do GitHub Actions build, ký và đẩy lên, từ một tag `vX.Y.Z` trên `main`; không ai build hay ký tay. Máy chủ cài bằng `release/install.sh`: kiểm chữ ký, đổi symlink, khởi động lại dịch vụ, lỗi thì tự quay về bản trước.

Tài liệu này chỉ ghi đường dẫn chung (`/opt/khk`, `/etc/khk`). Địa chỉ máy chủ, tên máy, mã truy cập và cấu hình proxy không ghi vào repo công khai này.

## 1. Một bản phát hành gồm gì

Workflow `.github/workflows/release.yml` tạo các tệp sau:

| Tệp | Nội dung |
|---|---|
| `khk-x86_64-linux.tar.gz` | Thư mục `khk-vX.Y.Z/`: `khk-web`, `khk` (tệp chạy tĩnh x86_64 musl), `LICENSE`, `NOTICE`, `licenses/` (giấy phép phông), `release/` (`install.sh`, `verify-release.sh`, `prune-releases.sh`, `khk-web.service`, `khk.env.example`) |
| `….tar.gz.sha256` | Mã SHA-256 cho `sha256sum -c` |
| `….tar.gz.minisig` | Chữ ký minisign; lời chú tin cậy `khk vX.Y.Z commit=<commit> file=khk-x86_64-linux.tar.gz sha256=<hex>` |
| `….tar.gz.sigstore.json` | Bằng chứng build của GitHub (attestation), không bắt buộc, có thể thiếu |
| `khk.json`, `khk.json.minisig` | Tệp kênh `stable` trỏ tới bản mới nhất, có chữ ký |

Trong bucket R2: bốn tệp đầu nằm ở `khk/vX.Y.Z/`, tệp kênh ở `channels/khk.json` (cùng cách đặt với `channels/qdash.json` của qdash). GitHub release của tag giữ đủ sáu tệp và không bị dọn.

`khk-web` chạy được khi không có thư mục repo: trang tĩnh `web/static` được nhúng vào tệp chạy lúc build (`rust/crates/khk-web/build.rs`); `web/giao-dien` cũng vậy. `KHK_STATIC_DIR` vẫn đè được khi sửa giao diện. `/api/health` báo `release` bằng nội dung `skills/khao-huyen-kinh/VERSION` lúc build.

## 2. Ba job của workflow

| Lần chạy | `build` | `dry-run` | `publish` |
|---|---|---|---|
| Đẩy tag `vX.Y.Z` lên `mquan1192/khao-huyen-kinh` | Có | Có | Có, trong Environment `release` |
| Pull request sửa `release/**`, workflow hoặc `build.rs` của `khk-web` | Có | Có | Không |
| Chạy tay (`workflow_dispatch`) | Có | Có | Không |

- `build` không có secret, token chỉ đọc. Với tag, job kiểm tag đúng dạng `vX.Y.Z`, bằng `v` + nội dung `VERSION`, và commit nằm trên `main`. Sau đó job chạy test, build `khk-web` và `khk` cho `x86_64-unknown-linux-musl`, kiểm tệp chạy không phụ thuộc thư viện động và không chứa đồng hồ thử, chạy thử `khk-web` khi đã cất `web/static` và `web/giao-dien` đi, chạy bộ mẫu kết quả (`doi_chieu_mau`) trên đích musl, rồi đóng gói hai lần để chứng minh gói tái lập được (cùng byte).
- `dry-run` chạy đúng các lệnh của `publish` với một khóa minisign tạo trong job và một thư mục trên runner thay cho bucket: không đẩy gì lên R2 hay GitHub. Job còn cài thử gói vừa build bằng `install.sh` vào thư mục tạm, chạy các test script dưới `dash` và `bash --posix`, và ShellCheck.
- `publish` theo thứ tự: đủ secret, đọc và kiểm tệp kênh hiện tại, ký rồi kiểm bằng khóa công khai đã commit (secret không khớp khóa này dừng ở đây, trước mọi lần đẩy), attestation, đẩy tệp phiên bản (ghi một lần, đọc lại so), GitHub release, đổi kênh, dọn bản cũ trong R2 (giữ 5 bản mới nhất, bản của kênh và bản trước nó; dừng nếu phải xóa quá 3 bản). Chạy lại một `publish` lỗi là an toàn: tệp đã có cùng byte thì qua, khác byte thì dừng.

Đồng hồ thử cho test (`KHK_DEBUG_CLOCK`, `KHK_TEST_NOW`, header `X-KHK-Test-Now`) chỉ có khi build với tính năng cargo `test-hooks`. Gói phát hành không có tính năng này; bước "No test hooks" dừng job nếu tệp chạy chứa các chuỗi trên. Bộ mẫu của web chạy trên một bản musl khác của cùng mã nguồn, build thêm `test-hooks`, và bản đó không được đóng gói.

## 3. Việc chủ dự án cần làm một lần

Chỉ ghi tên; giá trị không bao giờ vào repo hay log.

1. Environment `release` (Settings, Environments): chỉ cho tag `v*`; nên bật người duyệt là chủ dự án, khi đó mỗi bản phát hành chờ một lần duyệt trước khi ký.
2. Sáu secret trong Environment đó, cùng tên với qdash: `MINISIGN_SECRET_KEY` (cả tệp khóa bí mật, hai dòng), `MINISIGN_PASSWORD`, `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_BUCKET` (giá trị `qplat-releases`). Token R2 loại "Object Read & Write", giới hạn trong bucket phát hành.
3. Ruleset cho tag `v*`: hạn chế người tạo, không cho sửa, không cho xóa, để tag phát hành không bị dời.
4. Khóa minisign: `release/minisign.pub` hiện là khóa phát hành của qdash (key ID `74ED188D99090F5E`). Dùng chung khóa thì hai secret minisign lấy cùng giá trị với qdash. Muốn khóa riêng cho KHK: tạo bằng `minisign -G -E`, commit `release/minisign.pub` mới và đặt hai secret theo khóa đó. Lời chú tin cậy có tên dự án (`khk v…`, `khk channel=…`), nên chữ ký của bản qdash không qua được bước kiểm của KHK và ngược lại.
5. Quy tắc vòng đời R2 hủy lượt tải nhiều phần dở dang sau 1 ngày (nếu bucket chưa có, vì qdash cũng cần). Không thêm quy tắc xóa theo tuổi cho `khk/` hay `channels/`.

Khi chưa có mục 1 và 2, tag vẫn build và qua `dry-run`; `publish` dừng ngay bước đầu với lời báo "environment release has no …", trước khi đẩy bất cứ gì.

## 4. Cắt một bản phát hành

1. Trong một PR, đặt `skills/khao-huyen-kinh/VERSION` thành `X.Y.Z` (tag chỉ nhận ba số; bản Rust đầu tiên là `2.0.0`, trước đó là `1.0.0-candidate`). Merge vào `main` khi `rust.yml` và `release.yml` đạt.
2. Chủ dự án chốt phát hành thì nộp ngay hồ sơ cài vào repo `qhome-network`: `cho-deploy/khk-vX.Y.Z.md`, theo mẫu `_mau.md` ở đó. Không nộp yêu cầu chỉ gắn tag.
3. Phiên cài trên máy nhà (QHome-ALLinONE) làm một lượt theo hồ sơ: tạo tag ở đúng commit, chờ `release.yml` đạt, kiểm SHA-256 và minisign, rồi cài. Job `publish` chờ duyệt nếu Environment có người duyệt. Phiên làm việc trên repo này không tự gắn tag.
4. Có báo cáo cài: ghi một dòng vào `TRANG_THAI.md`, sửa số bản đang chạy ở đoạn đầu trang đó, sửa bảng Trạng thái của `README.md`.

Chủ dự án chốt quy trình này ngày 29/12/2026, áp dụng cho các bản sau `v2.6.0`. Trước đó tag và gói phải có rồi mới nộp hồ sơ.

Hồ sơ cài phải có:

| Phần | Nội dung |
|---|---|
| Commit | 12 ký tự đầu của commit trên `main`, kèm câu "tag chưa có, QHome-ALLinONE tạo ở đúng commit này" |
| Thay đổi | So với bản đang chạy |
| Các bước | Gắn tag, chờ `release.yml`, kiểm gói, cài bằng `install.sh` (§ 5) |
| Kiểm sau khi cài | Đánh số từ K1 |
| Quay lại bản cũ | Lệnh đổi `current` về bản đang chạy trước đó (§ 6) |

Bản có số thấp hơn bản kênh đang giữ (bản vá cho nhánh cũ) vẫn được đẩy lên `khk/vX.Y.Z/` nhưng không đổi kênh.

## 5. Cài trên máy chủ

Chuẩn bị một lần (với quyền root):

```sh
useradd --system --no-create-home --shell /usr/sbin/nologin khk
install -d -m 0750 -o root -g khk /etc/khk
install -m 0640 -o root -g khk release/khk.env.example /etc/khk/khk.env   # rồi sửa
install -m 0644 release/khk-web.service /etc/systemd/system/khk-web.service
systemctl daemon-reload && systemctl enable khk-web
```

Máy cần `sh`, GNU coreutils, `tar`, `sha256sum`, `curl`, `systemctl` và `minisign` 0.11 trở lên. Khóa công khai lấy một lần từ `release/minisign.pub` của repo và giữ trong cấu hình máy chủ; không lấy khóa từ bucket hay từ gói.

Mỗi lần cài một bản (`install.sh` lấy từ repo, hoặc từ `/opt/khk/current/release/` của bản đang chạy):

```sh
PUB='<dòng thứ hai của release/minisign.pub>'
sh install.sh --pubkey "$PUB" X.Y.Z <thư mục chứa gói | https://…/khk/vX.Y.Z/>
```

`install.sh` làm lần lượt:

1. Tải hoặc chép gói, tệp `.sha256` và `.minisig`.
2. Kiểm SHA-256, rồi chữ ký và lời chú tin cậy bằng `verify-release.sh` (đúng phiên bản, đúng tên tệp, đúng mã băm). Sai thì dừng, chưa giải nén gì.
3. Giải nén vào `/opt/khk/releases/vX.Y.Z`. Thư mục đã có thì chỉ dùng lại khi giống hệt gói.
4. Trỏ `/opt/khk/current` sang bản mới (đổi tên một lần, symlink tương đối), `systemctl restart khk-web`.
5. Chờ `GET http://127.0.0.1:8787/api/health` trả 200 với `"release": "X.Y.Z"`, tối đa 30 giây.
6. Đạt thì xóa bản cũ bằng `prune-releases.sh`: giữ bản đang chạy, 2 bản ngay dưới nó và mọi bản cao hơn nó.

Các tùy chọn `--root`, `--unit`, `--health`, `--wait`, `--keep-previous` đổi các giá trị mặc định trên (`install.sh --help`). Mã thoát: 0 đã cài, 1 lỗi (đã quay về bản trước nếu có), 2 sai cách gọi hoặc bị từ chối (ví dụ đang có một lượt cài khác).

Mẫu `khk-web.service` có các dòng hộp cát của systemd. Trong LXC không đặc quyền và không bật nesting, systemd có thể báo lỗi `226/NAMESPACE`; khi đó bỏ dần các dòng hộp cát trong mẫu rồi `systemctl daemon-reload`.

## 6. Quay về bản trước

Tự động: ở bước 5, nếu `systemctl restart` lỗi hoặc health không đạt, `install.sh` trỏ `current` về bản trước, khởi động lại dịch vụ, kiểm health một lần nữa rồi thoát 1. Thư mục bản lỗi được giữ lại để xem.

Bằng tay, khi bản mới chạy được nhưng có lỗi nghiệp vụ:

```sh
cd /opt/khk
ls releases/                                   # các bản còn giữ
ln -sfn releases/vA.B.C .current.new && mv -T -f .current.new current
systemctl restart khk-web
curl -fsS http://127.0.0.1:8787/api/health
```

Bản `vX.Y.Z` lỗi cao hơn bản đang chạy nên `prune-releases.sh` không xóa nó; xóa tay khi không cần xem nữa.

## 7. Trên LXC `web` (mystic.qhome.cloud)

KHK chạy ở gốc `/` của `https://mystic.qhome.cloud/` trên LXC `web` (từ 21/12/2026; tới 27/12/2026 ở tên `qmystic.qhome.cloud`, nay chuyển hướng sang tên mới), sau Caddy, theo hợp đồng `contracts/site.md` của repo qhome-network. Khai báo của trang nằm ở `sites/khk.yaml` trong repo đó. Phần này ghi cách `khk-web` đáp ứng từng điều của hợp đồng.

| Điều | Cách đáp ứng |
|---|---|
| Unit riêng, user riêng, `Restart=on-failure`, `WantedBy=multi-user.target` | `release/khk-web.service`, user hệ thống `khk` |
| Chỉ nghe `127.0.0.1:8090` | `KHK_HOST=127.0.0.1` (mặc định), `KHK_PORT=8090` trong `/etc/qhome/khk.env` |
| `MemoryMax`, `CPUWeight` | Drop-in `khk-web.service.d/qhome.conf` sinh từ `sites/khk.yaml` (`gen/systemd.md`); drop-in này cũng nạp `/etc/qhome/sites.env` và `/etc/qhome/khk.env` |
| `GET /healthz` trả 200 khi sẵn sàng | Có, thân `ok`; dữ liệu nạp xong trước khi mở cổng. Không tính vào giới hạn yêu cầu, không ghi log khi đạt |
| Gốc `/`, không tiền tố | Để trống `KHK_BASE_PATH`. Mọi liên kết, tài sản `/a/…`, biểu mẫu `/phan/…` dựng từ tiền tố này; có `QHOME_URL_KHK` (hoặc `KHK_SITE_URL`) và không đặt mã thì có `/robots.txt`, `/sitemap.xml` và bỏ `noindex` ở các trang (`docs/rust/GIAO_DIEN.md` § 3.4). Canonical: từ v2.0.1, trang HTML kèm header `Link: <…>; rel="canonical"` |
| `/opt/khk/releases/<tag>` + `current`, quay về một lệnh | `release/install.sh` (§ 5, § 6), gọi kèm `--health http://127.0.0.1:8090/api/health` |
| Chỉ ghi `/var/lib/khk`, log ra journald | `ProtectSystem=strict` và `StateDirectory=khk`; `khk-web` chỉ ghi vào đó khi bật đăng nhập, log ra stderr |
| Đọc địa chỉ trang khác từ `/etc/qhome/sites.env` | Chưa đặt `KHK_CORS_ORIGINS` thì lấy `QHOME_URL_DASHBOARD` làm nguồn CORS cho `/api/lich-ngay` và `/assets/*` |
| Header bảo mật do trang tự phát | CSP (có `frame-ancestors`), `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer` (bật đăng nhập thì là `same-origin`, xem `docs/rust/GIAO_DIEN.md` mục 23) |
| IP khách | `KHK_TRUST_PROXY=1`, `KHK_CLIENT_IP_HEADER=CF-Connecting-IP` (xem lưu ý dưới) |
| Dịch vụ AI | Không dùng (`ai: []`) |

Lưu ý về IP khách (suy luận, chưa kiểm trên máy thật): `khk-web` lấy phần tử cuối của `X-Forwarded-For`. Theo mã của Caddy, `reverse_proxy` nối địa chỉ của máy vừa gửi tới (cloudflared) vào cuối `X-Forwarded-For`, nên phần tử cuối có thể là địa chỉ cloudflared chứ không phải khách. Vì vậy mẫu cấu hình đọc `CF-Connecting-IP`, header Caddy chuyển nguyên từ cloudflared. Khi thử trong LAN, xem dòng `SECURITY … ip=` trong journald để biết IP ghi đúng chưa.

RAM đo trong container ngày 20/12/2026 (bản build release, glibc): 16 MB sau trang chủ, đỉnh 27 MB khi chạy 136 yêu cầu với 16 luồng cùng lúc (mọi trang và mọi môn). Đo lại ngày 22/12/2026 với `v2.1.0` (musl): 17 MB sau khi mở mọi trang ở ba ngôn ngữ, đỉnh 70 MB khi 32 người cùng mở Lịch cả năm và cả tháng bằng ba ngôn ngữ. Khai báo `ram_mb: 128` còn dư gần 2 lần.

Cài lần đầu trên LXC `web` (phiên QHome-ALLinONE làm, theo prompt deploy):

```sh
useradd --system --no-create-home --shell /usr/sbin/nologin khk
install -m 0644 release/khk-web.service /etc/systemd/system/khk-web.service
install -m 0640 -o root -g khk release/khk.env.example /etc/qhome/khk.env   # sửa theo khối "LXC web" ở đầu tệp
# chép drop-in qhome.conf của khk từ gen/systemd.md (qhome-network)
systemctl daemon-reload && systemctl enable khk-web
sh install.sh --pubkey "$PUB" --health http://127.0.0.1:8090/api/health X.Y.Z https://…/khk/vX.Y.Z/
curl -fsS http://127.0.0.1:8090/healthz
```

## 8. Kiểm thử đã chạy (19/12/2026)

Chạy trong container, toolchain 1.100.1, musl 1.2.4:

| Kiểm tra | Kết quả |
|---|---|
| `golden.py`, 16 môn của `rust.yml`, trên `khk` musl | Cùng số khớp và cùng khác biệt đã biết như bản glibc ở `TRANG_THAI.md`, 0 ca khác; ví dụ `am-lich` 94.607/94.607, `tam-thuc` 4.970/4.971 |
| `golden_web.py`, 7 hồ sơ, `khk-web` có `test-hooks` | 2.068 yêu cầu: 2.044 khớp, 24 khác biệt đã biết, 0 khác (bản glibc và bản musl) |
| Test script `release/tests/` | 109 ca mỗi shell, đạt dưới `dash` và `bash --posix` |
| Chạy thử chuỗi `dry-run` tại chỗ | Gói đóng hai lần cùng byte; ký, đẩy lên bucket giả, đổi kênh, dọn, cài thử đều đạt |

Nhận xét: musl libm không làm đổi chữ số nào trong kết quả của bộ ca mẫu hiện có.

Chưa kiểm: lần chạy thật trên GitHub Actions, bước `publish` với R2 thật, và mẫu systemd trên máy chủ thật.

## 9. Bản Python cất trên R2

Trước khi gỡ bản Python khỏi repo, cả repo ở commit cuối còn bản Python được đóng thành một gói và cất ở `qplat-releases/khk/luu-tru/` (workflow `luu-tru.yml` ở chính commit đó, script `release/archive-repo.sh`). Lịch sử git không bị viết lại, nên commit đó cũng vẫn lấy được từ git.

Đẩy gói lên: tạo tag `vX.Y.Z-python` trên commit đó của `main` rồi đẩy tag. Workflow `release.yml` bỏ qua các tag dạng này; kênh `channels/khk.json` và các bản `khk/vX.Y.Z/` không bị động tới.

| Tệp | Nội dung |
|---|---|
| `khk-python-<12 ký tự đầu của commit>.tar.gz` | Mọi tệp của commit, một thư mục gốc cùng tên |
| `….tar.gz.sha256` | Mã băm |
| `….tar.gz.minisig` | Chữ ký bằng khóa phát hành; lời chú tin cậy ghi commit, tên tệp và mã băm |

- Workflow giải nén lại gói vừa đóng và để git so từng tệp với commit, rồi mới ký và đẩy. Tệp đã có trên R2 không bao giờ bị ghi đè, và `prune-r2.sh` không dọn thư mục này.
- Kiểm gói sau khi tải ba tệp về một thư mục: `release/archive-repo.sh verify <tên không có .tar.gz> <thư mục> release/minisign.pub`.
- Chạy lại bản Python từ gói: giải nén, cài `pyyaml`, `python3 -B web/server.py`.
