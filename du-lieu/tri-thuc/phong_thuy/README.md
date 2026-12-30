# Phong thủy

Khung tra cứu Phong thủy (bước P1, đối chiếu sách ở bước P0 ngày 28/11/2026):

- `son24.yaml`: 24 sơn, độ tâm của mỗi sơn, quái và phương.
- Tam nguyên cửu vận theo năm. Ví dụ năm 2024 đến 2043 là vận 9, Hạ nguyên.
- Sao năm (Tử Bạch) vào trung cung và bay thuận chín cung. Ví dụ năm 2026 Nhất Bạch vào giữa.
- `the_dat.yaml`: bảng kiểm thế đất quanh nhà, 37 câu của Dương Trạch Thập Thư (mục 論宅外形第一), mỗi câu ghi nguyên văn và nghĩa. Chỉ đếm câu khớp, không chấm điểm.
- `bo_tri.yaml`: lời sách dặn bố trí nhà theo từng cung mệnh (thiên 論福元第二 của Dương Trạch Thập Thư): gian nên ở, nhà quay hướng nào, cửa, lối đi, giếng, bếp, cối xay, chuồng, đường thoát nước; kèm cách chia gian khi vợ chồng khác nhóm và phép ngăn riêng từng phần nhà (截路分房). 89 câu Hán đã so từng chữ với bản Wikisource ngày 28/11/2026.
- `ngu_hanh.yaml`: bài 五行生剋訣 (quyển 676): sao du niên hành gì rơi vào phương hành gì thì sách nói sao; đủ 25 cặp hành.
- `noi_hinh.yaml`: bảng kiểm trong nhà, 19 câu của thiên 論宅內形第八 (quyển 677): cửa và lối đi, dáng nhà, bếp, sinh hoạt.
- `cai_tao.yaml`: 12 cách sửa có câu sách (dời cửa, ngăn riêng từng phần, dời bếp sang phương xấu, phần cao ở phương tốt, đá chắn đường đâm, lấp ao sau nhà…), mỗi cách ghi lúc nào dùng và cách hiểu cho nhà ngày nay (ghi là suy luận). Không có vật phẩm hóa giải vì sách không nói.
- `huyen_khong.yaml`: phi tinh Huyền Không theo *Thẩm Thị Huyền Không Học* (沈氏玄空學, mã `tttkh`): vận 20 năm, vận bàn, sơn tinh, hướng tinh, thuận nghịch theo nguyên long, sao thế khi kiêm hướng từ 3° trở lên, các cách đáo sơn đáo hướng, thượng sơn hạ thủy, phục ngâm, phản ngâm, nhập tù. Mỗi quy tắc ghi quyển, mục, câu Hán và nghĩa. Đã so với bảng lập sẵn trong sách: hạ quái 216/216 dòng, khởi tinh 428/432 nửa bàn (4 chỗ sách chép sai, ghi trong `du-lieu/tri-thuc/huyen_khong_mau/`).
- `boi_mach.yaml`: bồi bổ và giữ mạch, 30 câu của chín sách cổ (Phát Vi Luận, Táng Thư, Hoàng Đế Trạch Kinh, Quản Thị Địa Lý Chỉ Mông, Bác Sơn Thiên, Thần Bảo Kinh, Táng Kinh Dực, Thủy Long Kinh, Thiên Nguyên Ngũ Ca), chia năm nhóm: sức người làm được gì, chỗ không sửa được, điều làm đứt mạch, cách đắp và chắn, khơi nước. Câu gốc âm trạch chỉ lấy phần nguyên lý. Phần `truyen_thuyet` (trấn yểm, xây tháp trấn, khai mở long mạch) mang nhãn "Truyền thuyết, chưa có sách", không hướng dẫn cách làm.
- `the_nuoc.yaml`: bảng kiểm thế nước đồng bằng (sông, rạch, kênh quanh nhà), 22 câu của Thủy Long Kinh quyển 671, Quản Thị quyển 663, Táng Kinh Dực quyển 670. Chỉ đếm câu khớp.
- Huyền Không bổ sung (trong `huyen_khong.yaml`, Thẩm thị quyển 1 và 2): thành môn (hai cung kề cung trước mặt, sơn cùng nguyên với hướng, dùng được khi sơn ứng với số vận bàn là âm), chính thần và linh thần của vận, năm Ngũ Hoàng bay tới phía sau nhà thì kỵ xây sửa, phương Thái Tuế của năm.
- Thủy pháp, cách cục, sao tháng (thêm 11/12/2026): nước và đất cao theo vận đang xem (sao vượng bàn hướng hợp chỗ thấp có nước, bàn sơn hợp đất cao; so với linh thần, chính thần; Thẩm thị quyển 1 論陰陽零正), toàn cục hợp thập, toàn cục hợp tam ban, thất tinh đả kiếp thật/giả (quyển 1 論七星打劫), sao tháng (Hiệp Kỷ Biện Phương Thư quyển 8 và Thẩm thị quyển 6 cùng phép). Hợp thập, tam ban, đả kiếp khớp 24/24 dòng tóm tắt đầu mỗi sơn ở quyển 4; thành môn khớp 21/24, ba dòng lệch ghi ở `doi_chieu` (`du-lieu/tri-thuc/huyen_khong_mau/huyen_khong_tom_tat.json`). Chưa làm: bảng nhập tù của đả kiếp (sách in thành hình, bản gõ mất), thu sơn xuất sát.
- `thuoc_lo_ban.yaml`: Thước Lỗ Ban theo ba sách (xem mục Quy ước): tám cung, câu thơ từng cung, mặt sau, áp bạch, ví dụ của sách dùng để kiểm, các chỗ sách lệch nhau.
- `cua_chu_bep.yaml`: 64 cặp cửa lớn và phòng chính, mỗi cặp tám vị trí bếp, theo Dương Trạch Tam Yếu. Sách khen 92 trên 128 trường hợp cửa, phòng chính, bếp cùng nhóm Đông tứ hoặc Tây tứ, và chê 310 trên 384 trường hợp khác nhóm (mức khen chê do người đọc xếp từ lời sách).
- `bat_trach_minh_canh.yaml`: lời Bát Trạch Minh Kính về chỗ đặt bếp, hướng miệng bếp, giường, bàn thờ, nhà vệ sinh, và 19 thế nhà nên tránh.
- `xem_nha` (trong công cụ): gộp người ở, hướng nhà, chỗ cửa, bếp, phòng ngủ, thế đất, trong nhà thành một danh sách điều sách nói tốt, kỵ, tùy lúc, kèm cách sửa. Không cộng điểm.

Phần này không chấm nhà và không phán tốt xấu.

```bash
(cd rust && cargo run -q -p khk-cong-cu -- kiem)
echo '{"action":"toa_huong","huong":172}' | khk phong-thuy --input -   # Tọa Nhâm hướng Bính
echo '{"action":"van","nam":2026}' | khk phong-thuy --input -   # Hạ nguyên, vận 9 (2024–2043), sao năm Nhất Bạch
echo '{"action":"the_dat","chon":["thanh_long","truoc_cao"]}' | khk phong-thuy --input -
echo '{"action":"bo_tri","cung":"坎"}' | khk phong-thuy --input -   # người cung Khảm: cửa Đông Nam là Sinh Khí…
echo '{"action":"ngu_hanh","cung":"坎"}' | khk phong-thuy --input -   # tám phương: sao hành gì vào phương hành gì
echo '{"action":"phi_tinh","huong":180,"nam":2015}' | khk phong-thuy --input -   # Tọa Tý hướng Ngọ, vận 8
echo '{"action":"phi_tinh","huong":0,"nam":2015,"nam_xem":2026}' | khk phong-thuy --input -   # thêm thành môn, Ngũ Hoàng và Thái Tuế năm 2026
echo '{"action":"boi_mach","chon":["ao_moi"]}' | khk phong-thuy --input -   # câu sách về bồi bổ, giữ mạch; đánh dấu câu dính tới mục thế đất đã chọn
echo '{"action":"the_nuoc","chon":["om_nha","dam_thang"]}' | khk phong-thuy --input -   # thế nước đồng bằng theo Thủy Long Kinh
echo '{"action":"xem_nha","nguoi":["坎"],"huong":180,"bep":"艮"}' | khk phong-thuy --input -
echo '{"action":"thuoc_lo_ban","tac":28}' | khk phong-thuy --input -   # 2 thước 8 tấc thước thợ: cung Cát, tấc Bát Bạch
echo '{"action":"thuoc_lo_ban","cm":87,"thuoc_tho_cm":29.8}' | khk phong-thuy --input -   # nhập cm thì phải cho độ dài thước thợ
```

## Quy ước

- **Nguồn**: sổ nguồn ở `nguon.yaml`, gồm các sách cổ có bản chép trên Wikisource.
  - Thứ tự vòng 24 sơn theo *Thiên Ngọc Kinh nội truyện*.
  - Mỗi quái quản 3 sơn, chia đều 15 độ, Tý ở giữa chính Bắc theo *Hiệp Kỷ Biện Phương Thư* (xkbf) quyển 33 và quyển 12. Định hướng đọc ở vòng Chính châm.
  - Tam nguyên 180 năm, mỗi nguyên 60 năm; Giáp Tý 1504 và 1684 là Thượng nguyên (*Dương Trạch Thập Thư*, xkbf quyển 8), khớp với mô-đun Bát Trạch.
  - Năm đổi ở Lập Xuân (xkbf, *Ngọc Hạp Ký*; sách nói gián tiếp).
  - Sao năm bay thuận theo Lạc thư: giữa, Càn, Đoài, Cấn, Ly, Khảm, Khôn, Chấn, Tốn (xkbf quyển 8, *Ngọc Hạp Ký*).
- **Vận 20 năm**: theo *Thẩm Thị Huyền Không Học* quyển 4 (玄空浅说) và quyển 5. Chỉ một sách nói thẳng, kết quả ghi rõ là một nguồn.
- **Thước Lỗ Ban** (`thuoc_lo_ban.yaml`, tìm nguồn ngày 12/12/2026): ba sách nói tới thước này là *Sự Lâm Quảng Ký* (slqj, Nam Tống, bản khắc đời Nguyên), *Lỗ Ban Kinh* (lbk, ảnh bản khắc 1750 và 1870 trên Internet Archive, chép tay từ ảnh) và *Dương Trạch Thập Thư* (dttt quyển 676).
  - Tám cung theo cả ba sách: Tài, Bệnh, Ly, Nghĩa, Quan, Kiếp, Hại, Cát. Câu đầu mục của lbk khắc 凶 thay 義 (KHK coi là lỗi khắc, vì thơ và ví dụ cùng sách đều là 義) và 本 thay 吉 (slqj nói đây là một loại thước khác tên, cùng cung).
  - Độ dài theo lbk: 1 thước 4 tấc 4 phân thước thợ, mỗi cung 1 tấc 8 phân; bảy ví dụ của sách khớp cả bảy. slqj ghi 1 thước 2 tấc thước quan, đơn vị khác. Mặt sau (Quý Nhân tới Tể Tướng) chỉ dttt có, cùng độ dài với mặt trước.
  - Áp bạch: tấc thứ 1, 6, 8 trong mỗi thước thợ là sao Bạch, tốt (slqj, lbk).
  - Ba sách không ghi thước thợ dài bao nhiêu cm. Công cụ nhận số tấc thước thợ, hoặc cm kèm độ dài thước thợ người dùng nhập; không tự chọn số cm.
  - Trên web: nút "Thước cửa" ở bước 3 trang Phong thủy (API `action: thuoc_lo_ban`; không kèm số đo thì trả bảng tám cung). Hai đơn vị là cụm nút cm / Tấc thước thợ; chọn cm thì phải nhập độ dài một thước thợ, trang không điền sẵn.
  - *Lỗ Ban Toàn Thư* (魯班全書, bản in chữ giản thể thời nay, đọc trọn trên ảnh ngày 30/12/2026): phần thước cửa ở tờ 129 đến 135 cũng ghi 1 thước 4 tấc 4 phân, nhưng nhiều lỗi in và ghi tám cung là 財病離義官却吉本. Không dùng làm chứng.
  - Các thước đang bán ở Việt Nam (52,2 cm, 42,9 cm, 38,8 cm) không có trong ba sách: ghi nhãn "Tục lệ, chưa có sách". Thước 38,8 cm (mười chữ Đinh, Hại, Vượng…) chưa tìm được sách cổ nào.
- **Phi tinh là một phái**: nguyên long, âm dương, sao thế theo riêng *Thẩm Thị Huyền Không Học*. Âm dương 24 sơn khớp *Thiên Ngọc Kinh* ở 10/24 sơn; các phái khác chia khác, KHK không trộn. Ngưỡng 3° dùng sao thế lấy từ lời Thân Thính Thiền chép ở quyển 5.
- **Thành môn chính ở bốn hướng góc**: sách chỉ nêu ví dụ cho bốn hướng chính; bốn hướng góc KHK xét theo cùng phép hợp số Hà Đồ và ghi là suy luận.
- **Thái Tuế cùng tới (年盘太岁并临)**: ví dụ trong sách chưa đủ rõ để lập phép tính, KHK chỉ nêu phương Thái Tuế.
- **Trấn yểm, khai mở long mạch**: sách đã đọc không dạy cách làm; chỉ ghi là truyền thuyết.
- **Chưa làm**: sao tháng, thất tinh đả kiếp, tam ban quái, bảng 24 lộ của Trạch Kinh (phương hình họa, phúc đức), hình vẽ của Thủy Long Kinh (Wikisource không có hình).
