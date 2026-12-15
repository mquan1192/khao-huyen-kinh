# KHK web + API nhúng

Một máy chủ Python thuần (thư viện chuẩn, Python 3.10+, không cần `pip install`) gồm:

- **API JSON** bọc đúng các CLI đã có trong `skills/` (Tử Vi, Bát Tự, Lịch, Lục Hào, Mai Hoa, Trạch Nhật, Tam Thức, Sổ vận mệnh). API không tính lại gì: mỗi yêu cầu chạy CLI của môn đó trong một tiến trình con, kết quả trùng khớp với chạy CLI trực tiếp (có test).
- **Web một trang** (`web/static/`), không thư viện ngoài, có lá số Tử Vi 12 cung, bảng tứ trụ và đại vận, bàn Kỳ Môn 9 cung, bảng chọn ngày, Sổ vận mệnh dạng đọc được.
- **Nhúng** vào trang khác bằng một dòng `<script>` (iframe tự co giãn chiều cao).

## Chạy trên máy

```bash
python web/server.py            # mở http://127.0.0.1:8787
```

Mặc định chỉ nghe ở `127.0.0.1` (chỉ máy này). Máy chủ không ghi đĩa và không log ngày sinh, câu hỏi hay nhật ký (kết quả tính chỉ nằm trong bộ đệm RAM tối đa 10 phút, xem `KHK_RESULT_CACHE`); log chỉ có phương thức, đường dẫn, mã trạng thái và thời gian.

## Cấu hình (biến môi trường)

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `KHK_HOST` | `127.0.0.1` | Địa chỉ lắng nghe. Đặt `0.0.0.0` để máy khác trong mạng truy cập. |
| `KHK_PORT` | `8787` | Cổng. |
| `KHK_TOKEN` | (trống) | Mã truy cập. Khi đặt, mọi `/api/*` trừ `/api/health` cần `Authorization: Bearer <mã>` hoặc `?token=<mã>`. Web sẽ hỏi mã một lần và nhớ trong trình duyệt. |
| `KHK_ALLOW_NO_TOKEN` | (trống) | Máy chủ **từ chối khởi động** nếu `KHK_HOST` mở ra mạng mà chưa có `KHK_TOKEN`. Đặt `1` chỉ khi phía trước đã có lớp bảo vệ khác (Tailscale, Cloudflare Access…). |
| `KHK_CORS_ORIGINS` | (trống) | Origin được phép gọi API trực tiếp từ JavaScript trang khác, phân tách dấu phẩy. |
| `KHK_FRAME_ANCESTORS` | `'self'` | Trang nào được nhúng web bằng iframe, vd `https://nha.vn https://*.nha.vn`. |
| `KHK_MAX_CONCURRENCY` | `4` | Số phép tính chạy cùng lúc. |
| `KHK_TIMEOUT_S` | `30` | Giới hạn thời gian mỗi phép tính. |
| `KHK_BASE_PATH` | (trống) | Chạy sau reverse proxy dưới đường dẫn con, vd `/khk`. Proxy cắt hay giữ tiền tố đều được; `/khk` tự chuyển về `/khk/`. |
| `KHK_AUTH_MAX_FAILS` | `5` | Số lần nhập sai mã trong một cửa sổ trước khi IP đó bị khóa. |
| `KHK_AUTH_LOCK_S` | `900` | Thời gian khóa (giây), cũng là độ dài cửa sổ đếm. Trong lúc khóa, mã đúng cũng bị từ chối (`429`). |
| `KHK_AUTH_GLOBAL_MAX_FAILS` | `30` | Tổng số lần sai mã của mọi IP cộng lại trong một cửa sổ trước khi khóa chung. Khi khóa chung, chỉ IP đã từng nhập đúng mới vào được. |
| `KHK_TRUST_PROXY` | (trống) | Đặt `1` khi chạy sau reverse proxy của mình (NPM…), để khóa theo IP thật trong `X-Forwarded-For`. Không bật khi không có proxy, vì header này giả được. |
| `KHK_CLIENT_IP_HEADER` | (trống) | Header chứa IP thật do proxy đặt (ví dụ `CF-Connecting-IP` khi qua Cloudflare). Cần `KHK_TRUST_PROXY=1`. |
| `KHK_RATE_PER_MIN` | `240` | Số yêu cầu tối đa mỗi IP mỗi phút (mọi đường dẫn). |
| `KHK_COMPUTE_PER_MIN` | `30` | Số phép tính (`POST /api/*`) tối đa mỗi IP mỗi phút. IPv6 đếm theo dải /64. |
| `KHK_COMPUTE_GLOBAL_PER_MIN` | `120` | Số phép tính tối đa mỗi phút của cả máy (mọi IP cộng lại); quá thì trả `503 BUSY`. Chặn kiểu dội từ nhiều IP khi trang mở công khai. |
| `KHK_RESULT_CACHE` | `256` | Số kết quả giữ trong bộ đệm RAM (không ghi đĩa); yêu cầu lặp lại trả ngay, không tính lại, không tốn suất. `0` = tắt. Sổ vận mệnh và xuất `.md` không đi qua bộ đệm. |
| `KHK_RESULT_CACHE_S` | `600` | Thời gian giữ mỗi kết quả trong bộ đệm (giây). |
| `KHK_MAX_CONNECTIONS` | `64` | Số kết nối mở cùng lúc tối đa; quá thì đóng ngay kết nối mới. |
| `KHK_IO_TIMEOUT_S` | `15` | Thời gian chờ đọc/ghi socket (giây), chống giữ kết nối kiểu slowloris. |
| `KHK_HOM_NAY_FILE` | (trống) | File JSON tính sẵn cho thẻ "Hôm nay" (xem dưới). Đúng canh giờ thì đọc file, sai hoặc hỏng thì tự tính. |

## API

| Phương thức | Đường dẫn | Mô tả |
|---|---|---|
| GET | `/api/health` | Trạng thái, phiên bản, có cần mã hay không. |
| GET | `/api/mon` | Danh sách môn, mô tả, ví dụ đầu vào. |
| POST | `/api/<môn>` | Thân là JSON đầu vào của CLI môn đó (xem `SKILL.md` từng skill). |
| POST | `/api/<môn>?format=text` | Bản văn bản dựng sẵn (Lục Hào, Mai Hoa, Trạch Nhật). |
| POST | `/api/van-menh?format=md` | Sổ vận mệnh dạng Markdown. |
| GET | `/api/trach-nhat/actions` | 93 việc của Trạch Nhật (Hán → Việt). |
| POST | `/api/xem-ngay` | Chọn ngày dạng lịch: `{action, start_date, end_date, people:[{role, name, birth_date}], site?}` (tối đa 400 ngày, 6 người). Trả mọi ngày kèm điểm 0–10, mức, thần sát nghi/kỵ (âm Hán Việt), giờ, giờ hoàng đạo, xung hợp tuổi theo vai, và lớp tục lệ Việt tách riêng. |
| GET | `/api/xem-ngay/roles` | Bảng vai người theo từng việc (`roles`, `default`, `max_people`) để dựng form. |
| POST | `/api/lich-thang` | Lịch vạn niên một tháng: `{year, month}` (1901–2100). Mỗi ngày có âm lịch, can chi ngày/tháng/năm, nạp âm, tiết khí, trực, thần hoàng đạo hay hắc đạo của ngày, tuổi xung, ngày kỵ dân gian, thần sát trong ngày; kèm bảng giờ hoàng đạo theo chi ngày. Không có dữ liệu cá nhân, không chọn ngày cho việc nào. |
| POST | `/api/bat-trach` | Bát Trạch: `{year, gender, year_ganzhi_lichun?}` (năm sinh âm lịch 1864–2100). Trả cung mệnh (phúc nguyên), Đông tứ hay Tây tứ mệnh, sao du niên của tám phương theo 陽宅十書. Không chấm nhà. |
| POST | `/api/xuat-md` | Xuất Markdown: `{kind: "la-so" \| "mai-hoa", input: {…}, mermaid?: true}`; `input` giống dữ liệu gửi cho môn tương ứng. Trả `{filename, text}`. Không tính lại gì, máy chủ không lưu. |
| GET | `/api/hom-nay` | Thiên tượng canh giờ hiện tại: tứ trụ (năm đổi ở Lập Xuân), ngày âm lịch kèm tên năm âm lịch (`lunar`, năm đổi ở Tết), tiết khí, Kỳ Môn, quẻ Mai Hoa theo giờ. **Công khai, không cần mã** (không chứa dữ liệu riêng). |
| GET | `/api/lich-ngay` | Lịch của hôm nay (giờ Việt Nam) cho thẻ Lịch của dashboard: âm lịch, can chi, nạp âm, trực, thần hoàng đạo hay hắc đạo, việc nên làm và kiêng, hướng Hỷ thần, Tài thần, Phúc thần, ngày mai hoàng đạo hay hắc đạo. **Công khai, không cần mã.** `Cache-Control: public` tối đa 5 phút (không quá nửa đêm), có `ETag`. Xem mục "Thẻ Lịch của dashboard". |

Môn: `tu-vi`, `bat-tu`, `lich`, `luc-hao`, `mai-hoa`, `trach-nhat`, `tam-thuc`, `van-menh`.

Tệp tĩnh (trang, JS, CSS, font) trả `Cache-Control: no-cache` kèm `ETag` theo mã băm nội dung; trình duyệt hỏi lại bằng `If-None-Match` thì nhận `304` không kèm thân. Riêng `static/assets/` (tệp dùng chung với dashboard) trả `Cache-Control: public, max-age=31536000, immutable` và `Access-Control-Allow-Origin: *`.

Mã trạng thái: `200` tính xong; `422` thiếu hoặc mâu thuẫn dữ kiện, thân trả `error` và `ask_user` (câu cần hỏi lại người dùng, giữ nguyên từ CLI, ví dụ sinh 23 giờ phải chọn tính sang ngày sau hay giữ ngày cũ); `400` JSON sai; `401` thiếu mã; `404` không có môn; `413` quá 64 KB; `415` sai Content-Type; `503` bận; `504` quá thời gian.

```bash
curl -s http://127.0.0.1:8787/api/tu-vi -H 'Content-Type: application/json' \
  -d '{"calendar_type":"solar","birth_time":"1990-05-15 14:30","gender":"nam","query_year":2026}'
```

## Nhúng vào trang khác

```html
<script src="https://<máy-chủ-KHK>/embed.js" data-mon="tu-vi" async></script>
```

- `data-mon`: môn mở sẵn (`tu-vi`, `bat-tu`, …). Bỏ trống thì mở môn đầu.
- `data-height`: chiều cao ban đầu; sau đó iframe tự co giãn theo nội dung.
- Máy chủ KHK phải cho phép trang đó: `KHK_FRAME_ANCESTORS="https://trang-nha.vn"`.
- Có thể nhúng thẳng iframe: `<iframe src="https://<máy-chủ-KHK>/?embed=1&mon=bat-tu">`.
- Nếu đặt `KHK_TOKEN`, có thể thêm `data-token`, nhưng mã sẽ nằm trong mã nguồn trang nhúng. Với trang công khai, nên để người xem tự nhập mã (web hỏi một lần) hoặc đặt máy chủ sau lớp đăng nhập như Cloudflare Access.

## Chọn ngày dạng lịch

Trang "Chọn ngày": chọn việc (cưới gả, dạm hỏi, động thổ, chuyển nhà…, hoặc "Việc khác…": 23 việc đời thường theo nhóm, mục cuối mở đủ 93 việc của sách), nhập ngày sinh theo vai (tối đa 6 người), xem cả năm trên lịch; chạm vào ngày để xem lý do.

**Vai người theo việc** (`ROLES` trong `xem_ngay.py`, bản `KHK_WEB_ROLES_V1`):

| Việc | Vai chính (tính vào điểm) | Vai thêm (chỉ báo xung) | Tục lệ Việt xét cho |
|---|---|---|---|
| Cưới gả, dạm hỏi | Cô dâu, chú rể | Bố mẹ hai bên, người thân | Kim Lâu: cô dâu. Tam Tai: cô dâu, chú rể. Tháng đại lợi (chỉ cưới): cô dâu |
| Động thổ, sửa nhà | Chủ nhà; người mượn tuổi | Vợ hoặc chồng, người thân | Kim Lâu, Hoang Ốc, Tam Tai: chủ nhà, người mượn tuổi |
| Chuyển nhà | Chủ nhà | Vợ hoặc chồng, người ở cùng | Tam Tai: chủ nhà |
| Khai trương | Chủ cửa hàng | Người góp vốn, người thân | Tam Tai: chủ |
| An táng | Người mất, chủ tang | Con cháu | không xét |
| Việc khác | Người làm việc | Người đi cùng | không xét |

- Vai chính: ngày xung tuổi họ thì xuống mức Tránh, ngày hợp tuổi họ thì được cộng mức. Vai phụ: chỉ hiện ở mục "Nên tránh mặt", không đổi điểm.
- Có người mượn tuổi thì họ là người chính; chủ nhà khi đó chỉ còn báo xung tuổi.
- Không gửi `role` (cách gọi cũ) thì mọi người là người chính và xét mọi tục của việc, như trước.
- Người sinh trước 1968: năm âm lịch lấy theo lịch tính ở UTC+8 (`VN_AMLICH_UTC8_1900_1967_V1`, lịch in ở Việt Nam thời đó), có cảnh báo `LUNAR_PRE1968_UTC8`. Đã thử 20 ngày Tết 1900–1967, chưa đối chiếu từng ngày với lịch in.
- **Giờ hoàng đạo**: 12 thần an theo chi ngày (Thanh Long khởi ở Thân với ngày Tý, Ngọ; Tuất với Sửu, Mùi; Tý với Dần, Thân; Dần với Mão, Dậu; Thìn với Thìn, Tuất; Ngọ với Tỵ, Hợi). Thứ tự khớp 47/48 ô đã kiểm của bảng 六十日時辰定局 (Hiệp Kỷ quyển 32); ô còn lại (ngày 庚申 giờ 未) bản chép thiếu chữ 玉堂. Giờ hoàng đạo mà phá hoặc hình với ngày được gạch đi; giờ vừa hoàng đạo vừa hợp ngày được đánh dấu ✦. Chỉ để tham khảo, không đổi điểm.
- **Ngày kỵ dân gian**: Tam Nương (âm lịch 3, 7, 13, 18, 22, 27), Nguyệt Kỵ (5, 14, 23) hiện bằng chấm đỏ nhỏ trên lịch và trong ô chi tiết; không đổi điểm. Sát Chủ, Thọ Tử, Dương Công Kỵ không đưa vào vì mỗi nguồn một bảng.

- **Điểm 0–10** chỉ là cách hiện các mức engine Trạch Nhật đã quyết: Rất hợp 9–10 (đạt lọc chặt và tuổi được ngày trợ), Hợp 7–8 (đạt lọc chặt), Khá 5–6 (chỉ có nghi khớp), Cân nhắc 3–4 (vừa nghi vừa kỵ, hoặc không có gì), Tránh 0–2 (ngày kỵ hoặc xung tuổi). Công thức ở `web/xem_ngay.py` (`SCALE`, `score`). Không phải xác suất.
- **Tục lệ Việt** (Kim Lâu, Hoang Ốc, Tam Tai) không có trong Hiệp Kỷ Biện Phương Thư: tính theo tuổi mụ và năm âm lịch, hiện riêng, không cộng vào điểm. Kim Lâu: tuổi mụ chia 9 dư 1, 3, 6, 8. Hoang Ốc: 10 tuổi ở cung 1 … 60 tuổi ở cung 6, đếm tiếp hàng đơn vị; phạm cung 3, 5, 6. Tam Tai theo nhóm tam hợp của chi năm sinh. Các cách tính này có dị bản giữa các nguồn dân gian. Tám tuổi dân gian cho là không kỵ Kim Lâu (Tân Sửu, Tân Mùi, Kỷ Sửu, Kỷ Mùi, Canh Dần, Nhâm Dần, Canh Thân, Nhâm Thân) được ghi chú bên cạnh, không tự bỏ cảnh báo.
- **Tháng đại lợi cưới** (`thang_cuoi`, chỉ việc cưới, theo tuổi cô dâu): Hiệp Kỷ quyển 36 「男女合婚大利月」 chép phép này rồi bác là 「惑世誣民之尤甚者」, nên chỉ báo như tục lệ, không tính điểm, không tô ngày. Phép: tuổi dương (Tý, Dần, Thìn…) đếm thuận từ tháng sau chi tuổi, tuổi âm đếm nghịch từ tháng trước chi tuổi; sáu nhãn đại lợi, kỵ người mai mối và con đầu, kỵ cha mẹ chồng, kỵ cha mẹ cô dâu, kỵ chồng, kỵ cô dâu, rồi lặp lại. Tháng tính theo tháng âm lịch (tháng Giêng là Dần). Sách ghi thêm: tháng kỵ người nào mà không có người đó thì không kỵ.
- Việc nhà (động thổ, sửa nhà, chuyển nhà) nên khai tọa nhà (ô "Lưng nhà quay về hướng nào"); chưa khai thì ngày tối đa ở mức xem lại (Khá), không lên mức Hợp.

## Hướng nhà (Bát Trạch)

Tab "Hướng nhà" trong kết quả Xem lá số: cung mệnh (phúc nguyên) theo năm sinh âm lịch và giới tính, Đông tứ hay Tây tứ mệnh, và sao của tám phương xếp theo Lạc thư (Nam ở trên). Theo 陽宅十書 (Cổ Kim Đồ Thư Tập Thành, quyển 675–676): tam nguyên và phép khởi cung nam nghịch nữ thuận, bài Đại Du Niên. Không chấm nhà, không tính hướng ngồi của nhà vì sách bảo nhà chỉ có tám phương. Chi tiết kiểm ở `docs/KIEM_CHUNG.md`.

## Xuất file Markdown (`xuat_md.py`, `static/xuat-md.js`)

Dưới kết quả Xem lá số và Hỏi một việc có thẻ "Lưu lại để đọc": Tải file .md, Chép nội dung, và ô chọn "Kèm hình vẽ Mermaid".

- File lá số gồm: bảng thông tin, lá số Tử Vi 4×4, tam phương tứ chính của cung Mệnh, Bát Tự bốn trụ, ngũ hành, hợp xung, thần sát, đại vận, hướng nhà 3×3, rồi nguyên các mục của Sổ vận mệnh (dòng thời gian, lời sách, ghi chú nguồn).
- File quẻ Mai Hoa gồm: quẻ chủ và quẻ biến vẽ bằng ký tự, bảng Thể và Dụng, ghi chú nguồn.
- Tương thích: hình chính là bảng Markdown thường, xuống dòng trong ô bằng `<br>`; quẻ nằm trong khối mã. Mermaid chỉ là phần thêm (sơ đồ tam phương, biểu đồ tròn ngũ hành, dòng đại vận), mỗi hình đều có bảng cùng nội dung ngay phía trên, nên trình đọc không vẽ được Mermaid cũng không mất thông tin. Không nhúng ảnh, không HTML ngoài `<br>`, không front matter.
- Đã dựng thử bằng marked 12 và Mermaid 10.9: 12 bảng, 3 hình đều vẽ được.
- Ranh giới giữ nguyên: file chỉ trình bày lại kết quả đã có, không thêm lời đoán.

## Lịch vạn niên

Trang "Lịch" (ô "Xem lịch" ở trang chủ): lịch tháng âm dương, đổi tháng bằng ‹ ›, chọn tháng, gõ năm (1901–2100). Mỗi ô có ngày dương, ngày âm (mùng 1 và rằm tô vàng), chấm vàng là ngày hoàng đạo, hình thoi xanh là ngày có tiết khí, vòng đỏ là Tam Nương hoặc Nguyệt Kỵ. Chạm một ngày để xem can chi, nạp âm, tiết khí, trực, giờ hoàng đạo, sao (nhị thập bát tú), tuổi xung đủ can chi, thần sát trong ngày.

`lich_thang.py` chỉ gom từ phần đã có, không đặt quy tắc mới:

- Âm lịch, can chi ngày, nguyệt kiến, trực, thần sát trong ngày: CLI Trạch Nhật. Engine cần một việc mới chạy, nhưng thần sát của ngày không đổi theo việc (có ca kiểm), nên mô-đun gọi với một việc bất kỳ rồi bỏ phần nghi, kỵ, xếp hạng.
- Can chi năm, tháng và 24 tiết khí: `khk-lich`, xét lúc 12:00 của ngày như engine.
- Nạp âm: `bo_sung.nap_am`.
- Thần hoàng đạo, hắc đạo của ngày: cùng 12 thần với giờ hoàng đạo, khởi theo nguyệt kiến. Nguyên văn (協紀辨方書 卷七 黄道黒道): 「其法則寅申青龍起子卯酉起寅辰戌起辰巳亥起午子午起申丑未起戌順行十二辰月起日則建寅之月子日為青龍丑日為明堂日起時則子日申時起青龍酉時為明堂」.
- **Ngày giao tiết**: nếu tiết rơi sau 12:00, engine còn tính ngày đó theo tháng cũ. Lịch in thông dụng tính cả ngày theo tháng mới (「每月交節則疊兩值日」, quyển 4). Trường `alt` ghi trực và thần ngày theo cách thứ hai; trang web hiện một dòng nhắc ở đúng những ngày này (khoảng 6 đến 8 ngày mỗi năm).
- Trước 1968 âm lịch tính ở UTC+8, có cảnh báo `LUNAR_PRE1968_UTC8`.
- Sao trực ngày (`tu`): 28 sao luân phiên mỗi ngày một sao, kèm thất chính. Hiệp Kỷ quyển 36 chép phép này từ Tây Vực và bảo 「並不可從」, nên chỉ ghi để đối chiếu lịch in, không chép nghi kỵ, không tính vào Chọn ngày.
- Tuổi xung (`xung.ages`): 5 năm can chi bị chi ngày xung, mỗi năm kèm loại `天剋地衝` (can ngày khắc can năm sinh), `天比地衝` (cùng can), `納音剋` (nạp âm ngày khắc nạp âm năm sinh, theo bảng 60 tuổi của quyển 33) và các năm sinh trong 0–99 tuổi. `xung.branch`, `xung.vi` giữ như cũ.

Lịch không phán ngày tốt xấu cho việc nào; cuối thẻ ngày có lối sang "Chọn ngày".

## Chú giải ⓘ và Từ điển

Thuật ngữ khó (tên cung, sao, thập thần, cửa Kỳ Môn, thần sát chọn ngày, Kim Lâu…) chạm vào là hiện thẻ chú giải, bấm ra ngoài hoặc Esc để đóng. Chỗ dày chữ (ô cung lá số, sao chính và sao phụ, bốn trụ, chip) thì chữ có gạch chấm vàng và chạm thẳng vào chữ; ở tiêu đề thì có nút *i* nhỏ cạnh chữ. Trang `#tu-dien` liệt kê toàn bộ, có ô tìm. Dữ liệu nằm trong `static/glossary-data.js`, hàm tra và tấm nghĩa ở `static/glossary.js`: chỉ giải nghĩa thuật ngữ, không phán cát hung.

- Thẻ hiện **lời thường** trước (`GLOSS_PLAIN`: một hai câu ngắn bằng chữ quen thuộc, cho người chưa học thuật số), rồi "Xem chi tiết" là chú giải theo sách (`GLOSS_ROWS`, cột thứ ba), cuối cùng là tên sách. Trang Từ điển cũng xếp như vậy.
- Lời thường chỉ nói lại ý của chú giải và của sách, không thêm ý mới, không đoán tốt xấu cho lá số. Mỗi thuật ngữ có đúng một dòng, dài không quá 180 ký tự, không dùng các chữ như "chắc chắn", "định mệnh" (`web/tests/test_glossary.py`). Viết theo bộ văn phong Writing Style Bundle 1.0.1 của anh Quân: đúng trước, rồi đủ, rõ, gọn; mỗi câu một ý.
- Từ 25/11/2026 có thêm chú giải cho 22 phụ tinh trong ô (Tả Phù, Hữu Bật, Văn Xương, Văn Khúc, Khôi, Việt, Lộc Tồn, Thiên Mã, Kình Dương, Đà La, Hỏa, Linh, Địa Không, Địa Kiếp, Thiên Hình, Thiên Diêu, Long Trì, Phượng Các, Hồng Loan, Thiên Hỷ, Thai Phụ, Phong Cáo) và mục Tam phương tứ chính. Lời sách lấy theo thẻ 諸星問答論 trong `knowledge/cards.yaml`; nhóm sao tốt, sao dữ theo `skills/khk-tu-vi/references/reading-order.md`. Sáu sao chưa có thẻ (Long Trì … Phong Cáo) chỉ ghi cách an.

## Hướng dẫn cho người mới (`static/huong-dan.js`)

Từ 25/11/2026, để một người chưa biết gì về thuật số cũng xem được, nhất là người lớn tuổi xem trên điện thoại:

- **Menu gọn**: trên cùng có 9 mục: Trang chủ, Xem lá số, Chọn ngày, Lịch, Văn khấn, Phong thủy, Từ điển, **Công cụ khác** (`#cong-cu`) và Về KHK. Tám môn chuyên sâu (Tử Vi Đẩu Số, Bát Tự, Lịch tiết khí, Lục Hào, Mai Hoa, Trạch Nhật, Tam Thức, Sổ vận mệnh) nằm trong trang Công cụ khác, mỗi môn một dòng giải thích; đường dẫn `#<môn>` cũ vẫn mở được. Menu màn rộng còn một hàng.
- **Cỡ chữ**: nút **Aa** ở đầu trang đổi Chữ vừa, Chữ to (×1,15), Chữ rất to (×1,3); trình duyệt nhớ lựa chọn (`khk.text`), `theme-boot.js` đặt trước khi vẽ trang. Mọi cỡ chữ trong `style.css` là `calc(Npx * var(--fs))`; chỉ tên trang và hai nút đầu trang giữ cỡ cố định để đầu trang không xuống dòng.
- **Trang chủ**: lần đầu mở sẵn mục Cách dùng (5 bước), bấm "Đã hiểu" thì lần sau ẩn. Mỗi ô có một dòng nói việc ô ấy làm.
- **Thẻ Cách dùng / Cách đọc** đầu mỗi trang (Xem lá số, Chọn ngày, Lịch, Từ điển, Hỏi một việc; các môn chuyên sâu có thẻ chung) và đầu mỗi thẻ kết quả (Tử Vi, Bát Tự, Hướng nhà, Sổ vận mệnh). Lần đầu mở sẵn, đóng lại thì lần sau giữ đóng (`khk.help.<trang>`). Trang Xem lá số có mục Câu hỏi hay gặp: dương hay âm lịch, không nhớ giờ sinh, sinh 23 giờ, tuổi mụ, ngày sinh có được lưu không.
- **Chỉ từng bước trên lá số** (nút trong thẻ Cách đọc Tử Vi): 8 bước, mỗi bước viền vàng đúng chỗ đang nói (ô Mệnh, sao chính, nhãn tứ hóa, sao phụ, tuổi vận, ô giữa), các ô khác mờ đi; khung chữ cố định ở đáy màn hình, có Quay lại, Thôi, Tiếp; Esc để thoát.
- **Chạm một ô** trên lá số (chỗ không phải chữ có gạch chấm, hoặc Tab tới ô rồi Enter): ngoài việc sáng tam phương tứ chính (fx.js), mở **bảng giải thích** ở đáy màn hình: ô ấy nói về gì, Thân, Tuần, Triệt nếu có, từng sao chính kèm độ sáng (bậc 1 đến 7) và tứ hóa năm sinh, năm xem, sao phụ, sao nhỏ khác (gấp), tuổi của vận 10 năm, ĐH, TH, TT, vòng Tràng Sinh, và nút sang ba ô xem cùng. Có nút sang ô trước, ô sau theo thứ tự đọc, nút Đóng; chạm lại ô, chạm ra ngoài hoặc Esc cũng đóng. Từ 26/11/2026: màn rộng (từ 1180px) bảng đứng ở **cạnh phải**, dưới đầu trang, trang dịch sang trái vừa đủ nên lá số và đường nối tam phương không bị che; màn hẹp bảng ở đáy màn hình và có thanh **Thu gọn để xem lá số** (thu gọn rồi thì sang ô khác vẫn giữ thu gọn, đóng bảng thì lần sau mở đầy đủ). Thẻ chú giải nổi trên bảng (`z-index` 80 > 70 > 65); Escape đóng thẻ chú giải trước, bấm lần nữa mới đóng bảng.
- **Đọc từng ô**: lựa chọn thứ ba cạnh Gọn / Đủ sao. Thay lưới bằng 12 ô xếp dọc theo thứ tự đọc truyền thống bắt đầu từ Mệnh (Mệnh, Huynh Đệ, Phu Thê … Phụ Mẫu), mỗi ô dùng chung nội dung với bảng giải thích. Hợp với điện thoại và chữ to.
- **Ranh giới**: bảng chỉ giải nghĩa từng chữ trên lá số và ghi rõ "không phải lời đoán". Bảng **không** trích lời sách cổ của từng sao (thẻ `knowledge/cards.yaml`): nhiều câu nói khi sao ở Thân Mệnh và có câu rất nặng (về thọ yểu, nghèo hèn); đặt vào lá số của người nhà thì thành lời phán. Lời sách vẫn ở mục Lời sách của Sổ vận mệnh.
- Sửa nhỏ đi kèm: trang Lịch và các trang không có ghi chú nguồn không còn in chữ "null" ở cuối; nút đầu trang không đổi sang nền vàng khi rê hoặc chạm.

Lượt soát toàn trang (26/11/2026), mọi trang chứ không riêng lá số:

- **Thẻ theo bước đang làm**: lúc nhập là thẻ "Cách dùng"; có kết quả thì đổi sang thẻ "Cách đọc" của kết quả (`HELP["<trang>-kq"]`, hàm `setHelpResult`): Chọn ngày, Hỏi một việc. Các môn chuyên sâu có kết quả thì bỏ thẻ để kết quả lên đầu. Câu hỏi hay gặp ở Xem lá số gấp thành một dòng, form hiện ngay màn hình đầu.
- **Bấm lại mục đang mở trên menu** thì về màn nhập của trang đó (trước đây không có gì xảy ra vì hash không đổi).
- **Chọn ngày**: màn hẹp mở sẵn lịch Từng tháng (ô ngày to, dễ chạm), màn rộng mở Cả năm. Nhãn trong thẻ một ngày dùng lời thường: "Hợp việc này vì có", "Kỵ việc này vì có" (chú giải vẫn là Nghi, Kỵ), "Tháng cưới theo tục: Tính theo tuổi Cô dâu: tháng …". Ô hướng nhà ghi "Lưng nhà quay về hướng nào".
- **Bát Tự**: dòng tóm tắt và thẻ năm đọc can chi bằng tiếng Việt kèm chữ Hán ("Năm 2026 Bính Ngọ 丙午 … đại vận đang đi Giáp Thân 甲申"), số lẻ viết kiểu Việt (2,5 tháng); hàng Đại vận cuộn sẵn tới vận đang đi.
- **Hỏi một việc (Mai Hoa)**: dòng mô tả bằng lời thường; kết quả thành bảng từng dòng (Quẻ chủ, Quẻ biến, Thể, Dụng, Thể và Dụng, Vạch động, Quẻ hỗ), mỗi dòng có chú giải; bản chữ đầy đủ của CLI gấp lại. Trang vẫn không nói tốt xấu.
- **Sổ vận mệnh** trong Xem lá số: mỗi mục lớn là một khối gấp, đóng sẵn (`renderMd(md, true)`); trang môn Sổ vận mệnh vẫn mở hết.
- **Chữ và vùng chạm**: ô nhập 16px trở lên (iOS không tự phóng trang khi chạm ô); nút "i" to theo cỡ chữ và vùng chạm rộng hơn hình vẽ 12px mỗi phía; các dòng gấp cao hơn. Chữ to, chữ rất to: nhãn bốn trụ Bát Tự xuống hàng thay vì đè nhau, lịch Cả năm còn một cột, ô lịch tháng xếp điểm xuống dòng riêng, dòng nhập người xếp dọc, mã dài trong Sổ vận mệnh tự ngắt (hết tràn ngang).
- **Chú giải**: sửa 13 câu lời thường cho sát lời sách hơn (Thân, Tả Phù, Hữu Bật, Thiên Khôi, Thiên Việt, Tam Thai, Bát Tọa, Thể, Dụng, Quẻ hỗ, Cần xem lại, Giờ hoàng đạo, Tam Tai). Nhãn "Xem thêm theo sách" đổi thành "Xem chi tiết", ở Từ điển là "Chi tiết: … · Nguồn: …", vì phần này là chú giải kỹ thuật của KHK chứ không phải nguyên lời sách.

## Chữ Hán: chạm để xem âm và nghĩa

Chữ Hán trên trang (can chi ở bốn trụ và đại vận, tên quẻ, tiết khí, chữ lớn đầu trang, tên sách…) chạm vào, hoặc rê chuột trên máy tính, là hiện thẻ nhỏ: chữ, âm Hán Việt, nghĩa ngắn; cụm có nghĩa riêng (立春, 七殺, 未濟…) hiện nghĩa cả cụm rồi từng chữ. Esc hoặc chạm ra ngoài để đóng.

- Dữ liệu và mã ở `static/han.js`: `HAN_GROUPS` (khoảng 340 chữ, xếp theo nhóm) và `HAN_WORDS` (khoảng 70 cụm). Trang `hom-nay.html` cũng nạp tệp này.
- Chỉ giải nghĩa **chữ** theo tự điển Hán Việt thông dụng, không luận cát hung. Âm đọc phải khớp `web/han_viet.py` và bảng tên của các skill (tiết khí, tên quẻ, lục thân, lục thần); `web/tests/test_han.py` giữ điều đó.
- Chữ chưa có trong bảng thì để nguyên. Câu trích cổ văn (`blockquote`) không gắn; chuỗi lẫn chữ lạ chỉ gắn các cụm có nghĩa riêng như tên sách.
- Chữ nằm trong nút hay liên kết (ô trang chủ, ô chọn việc) không mở thẻ vì chạm vào đó là làm việc khác: ô trang chủ ghi nhỏ âm đọc bên phải (màn rộng; màn hẹp ẩn đi để nhường chỗ cho dòng giải thích), các chỗ còn lại có `title` khi rê chuột.
- Thuật ngữ đã có chú giải ⓘ mà kèm chữ Hán (chip thần sát ở Chọn ngày) thì thẻ chú giải thêm một dòng âm đọc và nghĩa từng chữ.
- Trang Từ điển có mục "Chữ Hán" in toàn bộ bảng theo nhóm, ô tìm lọc theo chữ, âm hoặc nghĩa.
- Tên lớp CSS của chữ gắn thẻ là `.hanzi` (lớp `.hz` đã dùng cho dòng hạn ở lá số).

## Lá số: chế độ Gọn và Đủ sao

Trên lá số Tử Vi có nút chuyển **Gọn / Đủ sao / Đọc từng ô** (trình duyệt nhớ lựa chọn; Đọc từng ô xem mục Hướng dẫn cho người mới). Gọn chỉ hiện chính tinh và phụ tinh chính. Đủ sao hiện thêm tạp diệu, vòng Bác Sĩ, Mệnh chủ, Thân chủ (`chart.palaces[].minor_stars`). Nhãn Tuần, Triệt luôn hiện ở góc cung. Trang này gọi API với `vn_stars: true`; sao theo sách Việt (không có bài an trong Toàn Thư) mang dấu ᵛ, hai vòng Bác Sĩ và Thái Tuế nằm ở dòng riêng cuối cung.

## Lá số: Khôi, Việt, Hỏa, Linh có dấu °

Trang "Xem lá số" gửi `secondary_aux_profiles: true` cho `api/tu-vi`. Bốn sao Thiên Khôi, Thiên Việt, Hỏa Tinh, Linh Tinh được an theo cách thông dụng và mang dấu ° (dị bản), vì bản chép Toàn Thư chỉ cho cặp cung. Chi tiết và dị bản sách Việt: `docs/KIEM_CHUNG.md`. Trang môn "Tử Vi Đẩu Số" có ô chọn riêng, mặc định tắt.

## Mật mã gia đình 6 số

Đặt `KHK_TOKEN` là 6 chữ số trong file cấu hình lúc chạy (xem mục Phòng vệ). Web hiện ô mật mã; gõ đủ 6 số là tự mở, trình duyệt nhớ, lần sau không hỏi. Mã 6 số chỉ có 1 triệu tổ hợp, nên máy chủ khóa IP nào nhập sai 5 lần trong 15 phút (khóa 15 phút): dò hết mất trên 5 năm cho mỗi IP. Sau reverse proxy phải bật `KHK_TRUST_PROXY=1`, nếu không cả nhà dùng chung IP của proxy và một người nhập sai sẽ khóa cả nhà. Muốn chặt hơn thì dùng mã dài hơn hoặc đặt sau Cloudflare Access.

## Phòng vệ trước tấn công từ ngoài

Mã 6 số chỉ để hạn chế người lạ. Phòng vệ thật nằm ở nhiều lớp, lớp sau vẫn đứng được khi lớp trước hỏng:

| Lớp | Chặn gì | Ở đâu |
|---|---|---|
| 1. Cloudflare (proxy cam) | DDoS, bot quét, IP xấu; luật WAF có sẵn; luật giới hạn tần suất cho `/khk/api/*` | Bảng điều khiển Cloudflare (cần chủ nhà duyệt) |
| 2. Nginx Proxy Manager | Chỉ mở đường `/khk/`, ép HTTPS, bật "Block Common Exploits"; tường lửa chỉ cho proxy gọi cổng KHK | NPM, tường lửa LXC (cần chủ nhà duyệt) |
| 3. Máy chủ KHK | Dò mã theo IP (5 lần/15 phút) và dò mã phân tán (30 lần sai chung thì khóa chung, chỉ IP đã từng vào đúng mới qua); giới hạn tần suất mỗi IP, IPv6 theo dải /64 (240 yêu cầu, 30 phép tính mỗi phút); trần chung 120 phép tính mỗi phút cho cả máy; bộ đệm kết quả; trần 64 kết nối và 4 phép tính cùng lúc; ngắt kết nối treo sau 15 giây; giới hạn kích thước dữ liệu; không tin mục đầu `X-Forwarded-For`; header CSP chặt, `noindex`, `Permissions-Policy`, HSTS khi qua HTTPS | `web/server.py` (biến môi trường ở đầu file) |
| 4. Hệ điều hành | Người dùng riêng không quyền, chỉ đọc mã nguồn, không leo quyền, trần RAM/CPU/luồng | `deploy/khk-web.service` |
| 5. Giám sát | Dòng log `SECURITY AUTH_FAIL / AUTH_LOCK / AUTH_GLOBAL_LOCK / RATE_LIMIT ip=…` | `journalctl -u khk-web`; có thể cho fail2ban đọc |

Mã vào web chỉ đặt ở cấu hình lúc chạy (`/etc/khk/khk-web.env`, quyền 0600, mẫu ở `deploy/khk-web.env.example`), không ghi vào Git. Đổi mã: sửa file đó rồi khởi động lại dịch vụ; trình duyệt cũ sẽ hỏi mã mới. Tránh mở bằng `?token=` trên liên kết vì mã sẽ nằm trong log của proxy; nếu có, trang tự xóa `token` khỏi thanh địa chỉ sau khi đọc.

Chế độ công khai (đang dùng từ 13/12/2026): unit đặt `UnsetEnvironment=KHK_TOKEN` và `KHK_ALLOW_NO_TOKEN=1`, `/api/health` trả `auth_required: false`, trang vào thẳng. Khi đó lớp 3 chỉ còn giới hạn tần suất, trần chung và bộ đệm; luật giới hạn ở Cloudflare (lớp 1) càng nên có. Lấy IP thật qua Cloudflare: NPM cần `real_ip_header CF-Connecting-IP` kèm `set_real_ip_from` các dải IP Cloudflare và ghi đè `X-Real-IP` bằng `$remote_addr`; không đặt `KHK_CLIENT_IP_HEADER=CF-Connecting-IP` nếu đường trong nhà cũng vào được, vì người trong mạng tự ghi header đó được.

Fail2ban (tùy chọn, chặn ở tường lửa IP bị khóa nhiều lần): filter `failregex = SECURITY (AUTH_LOCK|AUTH_FAIL) ip=<HOST>$`, đọc `journalctl -u khk-web`, `maxretry = 10`, `findtime = 1h`, `bantime = 1d`. Chỉ dùng khi KHK thấy IP thật (không phải IP của proxy).

## Giao diện và thẻ "Hôm nay theo KHK"

- Hai giao diện: tối (mực đêm) và sáng (giấy dó). Nút ở góc phải đổi Tự động → Sáng → Tối, trình duyệt nhớ lựa chọn. Tự động theo mặt trời ở TP.HCM giống qhome.cloud: sáng từ lúc mặt trời mọc tới lúc lặn, tối từ lúc lặn tới sáng hôm sau (giờ mọc, lặn tính trong `theme-boot.js`, sai khoảng một phút; trang đang mở tự đổi đúng lúc, không cần tải lại). Ép từ ngoài bằng `?theme=dark` hoặc `?theme=light` (tiện khi nhúng iframe theo màu dashboard).
- Nguyên tắc trình bày (từ 25/11/2026, bản kính): `style.css` giữ bố cục, chữ và nhịp khoảng cách (8 đến 12 px trong một nhóm, 24 px giữa các nhóm, 40 px giữa các phần); `fx.css` và `fx.js` thêm chất liệu kính mờ và hiệu ứng. Nền là trời đêm (Sáng: giấy dó) có chòm Bắc Đẩu, Nam Đẩu và sao nhấp nháy vẽ trên canvas; thẻ, đầu trang, lá số, chú giải là kính mờ; ô con trong một tấm kính không làm mờ thêm để nhẹ máy. Tương tác: kết quả hiện lần lượt, chạm một cung trên lá số thì sáng tam phương tứ chính (màn rộng có thêm đường nối). Từ 25/11/2026 không còn sao băng và hiệu ứng theo chuột: hover chỉ đổi màu chữ hoặc màu viền, bấm không gợn nước, không nhún. Menu trên cùng có 9 mục (đếm lại 08/12/2026), màn rộng một hàng, màn hẹp vuốt ngang; nếu sau này nhiều mục hơn thì màn rộng xuống hàng. Mọi chuyển động tắt khi máy bật "giảm chuyển động"; trình duyệt không hỗ trợ kính mờ thì dùng nền đặc. Chữ trên giao diện chỉ giữ thứ cần để dùng; phần giải thích nằm ở chú giải và mục "Cách dùng". HTML không mang mã nội tuyến (CSP), nên lớp nền do `fx.js` tạo ra lúc chạy.
- Trang chủ (từ 29/11/2026): `home-fx.css` và `home-fx.js` giữ tên 考玄經 dưới huy hiệu (chạm một chữ để xem nghĩa) và hình SVG riêng của sáu thẻ. Hình đứng yên ở trạng thái đã vẽ xong; thẻ nhận lớp `.play` thì diễn một lượt (lúc hiện ra, lúc rê chuột hoặc chạm). Chỉ dùng transform, opacity và nét vẽ. Logo ở thanh đầu trang là huy hiệu bát quái; favicon là bốn file PNG trong `web/static`.
- Chuyển cảnh (từ 02/12/2026): `chuyen-canh.css` và `chuyen-canh.js`. Nhập đúng mật mã lần đầu thì mở kho khoảng 1,55 giây: huy hiệu của ô mật mã thành ấn khóa giữa hai cánh cửa, vòng bát quái xoay một quái, khe cửa sáng lên, hai cánh mở sang hai bên, ánh vàng tràn ra rồi tắt, trang chủ hiện ra phía sau; trang dựng tại chỗ, không tải lại. Chạm, bấm chuột, Esc, Enter hoặc phím cách thì bỏ qua. Sai mật mã giữ như cũ (rung ô, báo "Sai mật mã."); mã đổi giữa chừng thì vẫn tải lại trang như cũ. Đổi trang (menu, thẻ trang chủ, Back): trình duyệt có View Transitions thì trang cũ mờ đi trong 0,18 giây; trang mới hiện dần (0,24 giây) và trượt nhẹ vào, sang ngang theo chiều menu, nhô lên khi mở từ trang chủ hoặc về trang chủ. Đổi thẻ trong trang (Tử Vi / Bát Tự…, các nút chọn ở Phong thủy, Bài khấn / Sắm lễ / Trình tự): tấm mới hiện dần, trượt theo hướng thẻ. Bấm thẻ ở trang chủ thì tiêu điểm chuyển tới tên trang mới. Chỉ dùng transform và opacity; "giảm chuyển động" thì mở và đổi ngay, không hiệu ứng.
- Font tự chứa trong `static/fonts/` (Lexend cho chữ thường, Noto Serif cho tiêu đề, giấy phép OFL; chọn vì dấu tiếng Việt rõ, dễ đọc cho người lớn tuổi), không gọi Google Fonts.
- Thẻ nhỏ để nhúng: `hom-nay.html` (ví dụ `<iframe src="https://<máy-chủ-KHK>/hom-nay.html?theme=dark">`). Thẻ tự tải lại khi sang canh giờ mới; `?gon=1` bỏ lưới cửu cung cho ô thấp. Nút "Gieo quẻ giờ này" hiện quẻ Mai Hoa theo giờ, nút "Mở Khảo Huyền Kinh" mở bản đầy đủ ở tab mới.
- Tính sẵn mỗi canh giờ (đỡ tốn CPU khi nhiều người mở): `1 1-23/2 * * * python web/hom_nay.py --output /var/lib/khk/hom-nay.json` (phút 1 của mỗi giờ lẻ, tức đầu mỗi canh giờ) rồi đặt `KHK_HOM_NAY_FILE=/var/lib/khk/hom-nay.json`. Không có file thì máy chủ tự tính và nhớ trong canh giờ.

### Bố cục desktop từ 1.500 CSS px

`static/wide.css` áp dụng cho màn hình rộng từ 1.500 CSS px có con trỏ chính chính xác và hỗ trợ rê chuột. Khung tối đa 1.920 px. Ngưỡng này tính theo chiều rộng vùng hiển thị của trình duyệt, nên cửa sổ 1.536 px vẫn dùng bố cục rộng. Tablet, điện thoại và `?embed=1` dùng bố cục sẵn có.

- Trang chủ và Công cụ khác xếp ba cột. Lịch vạn niên dành phần rộng hơn cho bảng tháng và đặt chi tiết ngày bên phải. Chọn ngày hiển thị sáu tháng một hàng từ 2.200 CSS px, riêng chế độ Chữ rất to dùng bốn tháng một hàng.
- Xem lá số và các trang có bảng kết quả dùng thêm chiều rộng. Tiêu đề, thẻ Cách dùng và biểu mẫu gọn được căn giữa. Khi mở ngăn giải nghĩa, lá số co lại để vẫn thấy đủ 12 cung. Đoạn đọc dài có giới hạn chiều rộng riêng.
- Phong thủy mở rộng cột các bước và thẻ Kết luận. Văn khấn xếp hai cột khi chọn bài, phần đọc bài vẫn rộng tối đa 760 px.

Điều chỉnh ở mọi độ rộng (kể cả bản nhúng): cụm Ngày / Tháng / Năm luôn đi cùng một hàng. Nút mở lịch và ô giờ xuống hàng khi thiếu chỗ. Trong Chọn ngày, hàng nhập hẹp có thể đưa nút Bỏ người lên cùng dòng với vai. Cách điền ngày, phím tự chuyển ô và định dạng gửi API giữ nguyên.

Khi chuyển trang trong ứng dụng, nội dung hiện dần trong 200 ms bằng độ mờ. Bấm liên tiếp thì hủy hiệu ứng trước, còn tùy chọn Giảm chuyển động cho nội dung hiện ngay. Kiểm mở trực tiếp, menu, nút Back/Forward, đổi tùy chọn Giảm chuyển động và phản hồi API về sau khi đã sang trang khác.

Khi sửa bố cục, kiểm Trang chủ, Lịch vạn niên, Xem lá số, Chọn ngày, Phong thủy và Văn khấn trên cửa sổ 1.536 × 864, 1.920 × 1.080 và 2.560 × 1.440. Kiểm thêm cỡ Chữ rất to, giao diện sáng, thao tác bàn phím trong lá số và chiều rộng 390, 1.024, 1.280 CSS px, hai bên ngưỡng 1.500 px. Chạy với `KHK_BASE_PATH=/khk` để thử cả `/khk/` và `/khk/?embed=1&mon=tu-vi`.

Mã giao diện chia theo việc, đều là script thường (`defer`) dùng chung biến toàn cục, nạp theo thứ tự trong `index.html`: `app-core.js` (tiện ích DOM, bộ nhớ, ô ngày), `app-form.js` (form từng môn, nút Sáng/Tối, cỡ chữ), `app-main.js` (API, định tuyến, báo lỗi), `app-render.js` (hiển thị từng môn), `app-laso.js` (Xem lá số), `app.js` (nạp cuối, gọi `boot()`). Test đọc cả nhóm qua `web/tests/_js.py`. Chưa chuyển sang ES module vì các tệp khác (`glossary.js`, `phong-thuy.js`…) gọi thẳng hàm của nhau.

Kiểm nhanh trên trình duyệt thật: `web/tests/browser_smoke.cjs` (10 trang × điện thoại tối và máy tính sáng: lỗi console, tràn ngang, tiêu đề tab, vùng chạm ≥ 24px, giảm chuyển động không còn hiệu ứng chạy). Bước 2 của 4 bước kiểm tự chạy nó qua `test_browser_smoke.py` khi máy có node và Playwright, không có thì bỏ qua.

Với bản thử Local chạy ở cổng 8787 và chưa bật mật mã, dùng `node web/tests/browser_layout.cjs` trong môi trường có Playwright và Chromium. Đặt `KHK_TEST_URL` nếu dùng URL khác, và `CHROMIUM_EXECUTABLE` nếu dùng trình duyệt có sẵn.

## Đưa cho cả nhà dùng

Quy mô gia đình nên chọn cách không mở máy chủ ra Internet công khai:

1. **Mặc định (đề xuất): Tailscale.** Chạy `KHK_HOST=0.0.0.0 KHK_TOKEN=<mã> python web/server.py` trên một máy luôn bật (PC, mini PC, NAS). Cài Tailscale trên máy đó và điện thoại người nhà, truy cập `http://<tên-máy>:8787`. Miễn phí cho cá nhân, không mở cổng router.
2. **Cần nhúng vào trang web công khai:** Cloudflare Tunnel (`cloudflared`) trỏ về `127.0.0.1:8787`, bật Cloudflare Access (đăng nhập email) hoặc `KHK_TOKEN`, rồi đặt `KHK_FRAME_ANCESTORS` theo trang nhúng.
3. **Docker** (VPS, NAS): `docker build -f web/Dockerfile -t khk-web .` rồi `docker run -p 8787:8787 -e KHK_TOKEN=<mã> khk-web`.

## Thẻ Lịch của dashboard (`lich_ngay.py`) và tệp dùng chung `static/assets/`

Từ 11/12/2026 (anh Quân duyệt phương án A), KHK làm thay dịch vụ `almanac-widget` của repo `qhome-homepage`, để chỉ còn một nơi tính lịch Việt.

`GET /api/lich-ngay` trả lịch của ngày hôm nay theo giờ Việt Nam; mô-đun không đặt quy tắc chọn ngày mới:

- Âm lịch, can chi, nạp âm, trực, thần hoàng đạo hay hắc đạo, ngày kỵ dân gian, `alt` của ngày giao tiết: lấy nguyên một dòng của Lịch vạn niên (`lich_thang.py`).
- `hop`, `ky`: engine Trạch Nhật chạy cho 26 việc thường ngày (`VIEC`, theo thứ tự hiện trên thẻ). Hợp là việc chỉ có nghi khớp (`YI`), Kỵ là việc chỉ có kỵ khớp (`JI`); việc vừa nghi vừa kỵ (`BOTH`) không xếp vào bên nào. Engine chạy một lần mỗi tháng cho mỗi việc (4 luồng, khoảng 2–3 giây), máy chủ nhớ theo tháng và theo ngày. Engine lỗi thì `hop`, `ky` là `null`, có cảnh báo `YIJI_UNAVAILABLE`, phần lịch vẫn trả.
- `huong`: Hỷ thần theo Hiệp Kỷ quyển 7 (喜神) và Ngọc Hạp Ký (喜神方位歌), hai sách chép như nhau; Tài thần, Phúc thần theo Ngọc Hạp Ký (財神方位歌, 福神方位歌), Hiệp Kỷ không chép nên ghi `FOLK_CUSTOM`.
- `truc.nghia`, `truc.tot`: lời 考原 ở Hiệp Kỷ quyển 4; `y_nghia`: lời 神樞經 ở Hiệp Kỷ quyển 7.
- Nguyên văn các câu trích ở `ruleset` của kết quả.

`static/assets/` chứa tệp chuyển từ `almanac-widget` sang, URL công khai dưới `/khk/assets/`:

| Thư mục | Tệp | Nguồn |
|---|---|---|
| `fonts/` | `inter-core.woff2`, `inter-rest.woff2`, `InterVariable.woff2`, `OFL-Inter.txt` | Inter 4.1 (SIL OFL 1.1), hai tệp tách từ `qhome-homepage/images/fonts` |
| `brand/` | `favicon-180.png`, `pwa-192.png`, `pwa-512.png`, `pwa-maskable-512.png`, `qn-dock-96.png`, `qn-dock-on-light-96.png`, `qn-home.svg`, `qn-home-on-light.svg` | logo QN, `qhome-homepage/images/brand` |
| `icons/` | `bitwarden.svg`, `chung-khoan.svg`, `immich.svg` | icon thẻ dashboard, `qhome-homepage/images/icons` |

Sửa tệp ở repo `qhome-homepage` thì chép lại vào đây và đổi tham số `?v=` ở phía dashboard. Test `web/tests/test_lich_ngay.py` giữ danh sách tệp, kiểu nội dung, header cache và CORS.

## Gắn vào dashboard qhome.cloud

Theo cùng mẫu với thẻ Âm lịch (`qhome.cloud/almanac/*`): KHK chạy trên LXC Homepage với `KHK_BASE_PATH=/khk`, NPM thêm một path route `qhome.cloud/khk/` về cổng KHK, và thẻ trong `services.yaml` dùng widget `iframe` trỏ tới `https://qhome.cloud/khk/?embed=1&mon=tu-vi`. Vì cùng tên miền nên không cần chỉnh `KHK_FRAME_ANCESTORS`. Dashboard qhome.cloud công khai, nên phải đặt `KHK_TOKEN`; người trong nhà nhập mã một lần, trình duyệt sẽ nhớ. Unit systemd, thẻ và các bước triển khai nằm trong repo `qhome-homepage`.

## Kiểm tra

```bash
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider -q web
```

Test chạy máy chủ thật trên cổng ngẫu nhiên: cả 8 môn chạy ví dụ, kết quả API trùng CLI, lỗi giữ `ask_user`, các mã lỗi, mã truy cập, CORS, chặn đọc file ngoài `static/`, từ chối mở ra mạng khi chưa có mã.

## Trang "Về KHK" (`#ve-khk`)

Giới thiệu ngắn và toàn bộ nguồn trong một danh sách liền (không chia khung): thư tịch theo môn, hiện hết, có hàng nút lọc; rồi sách Việt và tục lệ, thiên văn và lịch, công cụ đối chiếu, mã nguồn đã xem. Mỗi sách thuộc một trong ba lớp: **Đang trích** (skill hoặc web lấy phép tính từ sách này), **Trong sổ nguồn** (`sources/works.yaml`, chờ đối chiếu), còn lại là thư mục kinh điển của môn (`sources/thu_muc.yaml`, KHK chưa dùng). Trang đọc `static/nguon.json`; file này sinh từ ba file trên và `web/nguon_khac.yaml`:

```bash
python web/tools/gen_nguon.py --write
```

Thêm sách thì sửa `works.yaml` hoặc `thu_muc.yaml`; thêm nguồn khác thì sửa `nguon_khac.yaml` (mỗi mục cần `chung`: file trong repo và đoạn chữ làm bằng chứng). `web/tests/test_nguon.py` kiểm JSON còn khớp và bằng chứng còn đúng.
