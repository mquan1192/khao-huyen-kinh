# Đối chiếu chéo giữa các sách

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `du-lieu/so-nguon/doi_chieu.yaml`, `docs/DOI_CHIEU_SACH.md` · State: current

## Quy tắc chọn

Chủ nhà dặn ngày 2026-11-26: lấy kết quả trùng nhiều nhất giữa các sách; khi các sách lệch nhau nhiều thì suy luận kỹ nên dùng bản nào và ghi lý do. Mỗi sách chỉ tính một phiếu cho một cách, dù nhắc nhiều lần. Sách chép lại cả hai cách thì được ghi ở cả hai bên.

## 62 điểm đối chiếu

| Mã | Môn | Bảng | Câu hỏi | KHK chọn | Suy luận | Mã nguồn |
|---|---|---|---|---|---|---|
| `bt_thien_at` | Bát Tự | Thiên Ất Quý Nhân (天乙貴人) | Can Canh và can Tân có quý nhân ở đâu? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (THIEN_AT) |
| `bt_tang_can` | Bát Tự | Can tàng trong chi (地支藏干) | Mỗi chi chứa những can nào? | A |  | rust/crates/khk-bat-tu/src/lib.rs (HIDDEN_STEMS) |
| `bt_loc` | Bát Tự | Lộc của mười can (十干祿) | Lộc của Mậu và Kỷ ở đâu? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (LOC) |
| `bt_duong_nhan` | Bát Tự | Dương Nhận (羊刃, 陽刃) | Can âm (Ất Đinh Kỷ Tân Quý) có Nhận không? | A | có | rust/crates/khk-bat-tu/src/bo_sung.rs (cac_sao) |
| `bt_truong_sinh_tho` | Bát Tự | Trường sinh của Thổ (戊己長生) | Mậu và Kỷ khởi vòng trường sinh ở đâu? | A | có | rust/crates/khk-bat-tu/src/bo_sung.rs (SINH) |
| `bt_am_can_nghich` | Bát Tự | Vòng trường sinh của can âm (陽生陰死) | Can âm có đi nghịch (chỗ can dương sinh là chỗ can âm tử) không? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (truong_sinh) |
| `bt_thien_duc` | Bát Tự | Thiên Đức (天德) | Thiên Đức của mười hai tháng ở đâu? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (THIEN_DUC) |
| `bt_nguyet_duc` | Bát Tự | Nguyệt Đức (月德) | Nguyệt Đức của mười hai tháng ở đâu? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (NGUYET_DUC) |
| `bt_nguyet_duc_hop` | Bát Tự | Nguyệt Đức Hợp (月德合) | Nguyệt Đức Hợp của mười hai tháng ở can nào? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (NGUYET_DUC_HOP) |
| `bt_sao_tam_hop` | Bát Tự | Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp) | Dịch Mã, Hàm Trì, Kiếp Sát an theo chi năm ra sao? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (cuc) |
| `bt_khoi_van` | Bát Tự | Tuổi vào đại vận (起運) | Đổi số ngày tới tiết ra tuổi vào vận thế nào? | A |  | rust/crates/khk-bat-tu/src/engine.rs (start_age, progress) |
| `lh_quai_than` | Lục Hào | Quái thân (卦身) | Có tính quái thân không, và dùng nó ra sao? | A |  | rust/crates/khk-cli/src/luc_hao.rs (quai_than) |
| `lh_phuc_than` | Lục Hào | Phục thần (伏神) | Khi dụng thần không hiện trên quẻ thì tìm ở đâu? | A |  | rust/crates/khk-cli/src/luc_hao.rs (build); rust/crates/khk-dich/src/lib.rs (fushen_locate) |
| `lh_tien_thoai` | Lục Hào | Tiến thần, thoái thần (進神, 退神) | Những cặp hào nào hóa tiến, những cặp nào hóa thoái? | A | có | rust/crates/khk-dich/src/luc_hao_sau.rs |
| `lh_phan_ngam` | Lục Hào | Phản ngâm (反吟) | Quẻ hóa thế nào thì gọi là phản ngâm? | A |  | rust/crates/khk-dich/src/luc_hao_sau.rs |
| `lh_phuc_ngam` | Lục Hào | Phục ngâm (伏吟) | Quẻ hóa thế nào thì gọi là phục ngâm? | A |  | rust/crates/khk-dich/src/luc_hao_sau.rs |
| `tc_cung_do` | Thất Chính | Ranh mười hai cung (過宮度數) | Mười hai cung chia theo mốc nào? | A |  | rust/crates/khk-tam-thuc/src/that_chinh.rs (ci_of) |
| `tn_thien_xa` | Trạch Nhật | Thiên Xá (天赦) | Ngày Thiên Xá là những ngày nào? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (天赦) |
| `tn_thien_an` | Trạch Nhật | Thiên Ân (天恩) | Ngày Thiên Ân là những ngày nào? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (天恩) |
| `tn_mau_thuong` | Trạch Nhật | Mẫu Thương (母倉) | Ngày Mẫu Thương theo mùa là những chi nào? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (母倉) |
| `tn_cuu_kham` | Trạch Nhật | Cửu Khảm, Cửu Tiêu (九坎, 九焦) | Cửu Khảm và Cửu Tiêu ở chi nào trong từng tháng? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (九坎, 九焦) |
| `tn_thien_hoa` | Trạch Nhật | Thiên Hỏa (天火) | Thiên Hỏa từ tháng Giêng ở Tý rồi đi thuận hay đi nghịch? | A | có | rust/crates/khk-trach-nhat/data/xjbf.json (天火) |
| `km_cuc_tiet_khi` | Kỳ Môn | Số cục theo tiết khí (陰陽遁局) | Mỗi tiết khí dùng ba cục nào cho thượng, trung, hạ nguyên? | A |  | rust/crates/khk-tam-thuc/src/ky_mon.rs (JU_TABLE) |
| `ta_hanh_cung` | Thái Ất | Thái Ất đi cung (太乙行宮) | Thái Ất ở mỗi cung mấy năm, có vào cung giữa không? | A |  | rust/crates/khk-tam-thuc/src/thai_at.rs (year_chart) |
| `pt_dai_du_nien` | Phong thủy | Bài Đại Du Niên (大遊年歌) | Tám sao du niên xếp vào tám hướng theo bài nào? | A |  | rust/crates/khk-web/src/ghep/bat_trach.rs (YOU_NIAN) |
| `bt_nap_am` | Bát Tự | Nạp âm sáu mươi Giáp Tý (納音) | Ba mươi cặp can chi ứng với hành nạp âm nào; có cặp nào các sách chép khác hành không? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (nap_am); rust/crates/khk-tu-vi/src/dong_co.rs (NAP_AM) |
| `bt_co_than_qua_tu` | Bát Tự | Cô Thần, Quả Tú (孤辰, 寡宿) | Cô Thần, Quả Tú tính theo chi năm, ba chi một phương, ở chi nào? | A |  | rust/crates/khk-bat-tu/src/bo_sung.rs (cac_sao); rust/crates/khk-tu-vi/src/sao_phu.rs (CO_THAN, QUA_TU) |
| `km_luc_nghi_kich_hinh` | Kỳ Môn | Lục nghi kích hình (六儀擊刑) | Sáu nghi tới cung nào thì gọi là kích hình? | A |  | rust/crates/khk-tam-thuc/src/ky_mon.rs (liuyi_jixing) |
| `km_bat_than` | Kỳ Môn | Tên tám thần (八神) | Vị thứ năm và thứ sáu của tám thần gọi là 白虎 玄武 hay 勾陳 朱雀? | A | có | rust/crates/khk-tam-thuc/src/ky_mon.rs (SPIRITS, plates) |
| `lh_nap_giap` | Lục Hào | Nạp giáp (納甲) | Tám quẻ nạp can nào, và nạp chi từng hào thế nào? | A |  | rust/crates/khk-dich/src/lib.rs (najia) |
| `tv_khoi_viet` | Tử Vi | Thiên Khôi, Thiên Việt (天魁, 天鉞) | Can Bính, Đinh có Khôi Việt ở Hợi Dậu hay Hợi Tuất? | K | có | rust/crates/khk-tu-vi/src/dong_co.rs (KHOI_VIET) |
| `tv_tu_hoa` | Tử Vi | Tứ hóa của can Canh (庚年四化) | Năm Canh, Hóa Khoa và Hóa Kỵ ở sao nào? | T | có | rust/crates/khk-tu-vi/src/dong_co.rs (TU_HOA) |
| `tn_trung_nhat` | Trạch Nhật | Trùng nhật (重日) | Trùng nhật là riêng ngày Kỷ Hợi hay mọi ngày Tỵ và ngày Hợi? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (重日) |
| `tn_phuc_nhat` | Trạch Nhật | Phục nhật (復日) | Mỗi tháng có một hay hai can là Phục nhật? | A | có | rust/crates/khk-trach-nhat/data/xjbf.json (復日) |
| `tn_tam_sat` | Trạch Nhật | Tam Sát (三煞) | Tam Sát theo tam hợp nằm ở ba chi nào? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (劫煞, 災煞, 月煞 theo tháng); chưa có Tam Sát theo năm |
| `tn_hoang_dao` | Trạch Nhật | Hoàng đạo, hắc đạo (黃道黑道) | Thanh Long khởi ở giờ nào theo chi ngày, và thứ tự mười hai thần? | A |  | rust/crates/khk-web/src/ghep/xem_ngay.rs (HOANG_DAO_SEQ, hoang_dao) |
| `km_trung_ngu` | Kỳ Môn | Cung giữa gửi ở đâu (中五寄宮) | Cung 5 và sao Thiên Cầm gửi ở Khôn 2 hay có lúc gửi Cấn 8? | A |  | rust/crates/khk-tam-thuc/src/ky_mon.rs (lodge, RING) |
| `tn_nguyet_yem` | Trạch Nhật | Nguyệt Yếm (月厭) | Nguyệt Yếm của mười hai tháng ở chi nào? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (月厭 theo từng tháng) |
| `tn_nguyet_an` | Trạch Nhật | Nguyệt Ân, Tứ Tướng, Thời Đức (月恩, 四相, 時德) | Nguyệt Ân theo tháng, Tứ Tướng và Thời Đức theo mùa ở can chi nào? | A |  | rust/crates/khk-trach-nhat/data/xjbf.json (月恩, 四相, 時徳) |
| `km_cuu_tinh_bat_mon` | Kỳ Môn | Cung gốc của chín sao, tám cửa (九星, 八門) | Chín sao và tám cửa vốn ở cung nào? | A |  | rust/crates/khk-tam-thuc/src/ky_mon.rs (star_of, door_of) |
| `km_sieu_than` | Kỳ Môn | Siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) | Định cục theo phù đầu có siêu thần, tiếp khí, đặt nhuận, hay chỉ theo tiết đang hành (sách bổ)? | A |  | rust/crates/khk-tam-thuc/src/ky_mon_cuc.rs (block_for, ZHIRUN_MIN_DAYS); mặc định siêu tiếp, sách bổ là dị bản |
| `ta_tich_nien` | Thái Ất | Tích niên Thái Ất (太乙積年) | Số tích niên tính từ mốc nào và chia thế nào để ra cục? | A |  | rust/crates/khk-tam-thuc/src/thai_at.rs (EPOCH_YEAR, EPOCH_ACCUMULATED, year_chart) |
| `ta_thien_muc` | Thái Ất | Thiên Mục, chủ toán, khách toán (天目, 主算, 客算) | Thiên Mục đi mười sáu thần thế nào ở dương độn và âm độn? | A |  | rust/crates/khk-tam-thuc/src/thai_at.rs (tianmu_yang, RING16, count_suan) |
| `pt_menh_quai` | Phong thủy | Mệnh quái Bát Trạch (命卦) | Mệnh quái nam nữ khởi từ cung nào theo tam nguyên, số 5 gửi cung nào? | A |  | rust/crates/khk-web/src/ghep/bat_trach.rs (YUAN_EPOCH, fu_yuan) |
| `pt_24_son` | Phong thủy | Hai mươi bốn sơn (二十四山) | Mỗi quẻ quản ba sơn nào? | A |  | du-lieu/tri-thuc/phong_thuy/son_van.yaml (son24) |
| `pt_bep` | Phong thủy | Chỗ đặt bếp (竈座, 火門) | Bếp đặt ở phương tốt hay phương xấu, tính từ đâu? | A |  | rust/crates/khk-tri-thuc/src/phong_thuy/xem_nha.rs; du-lieu/tri-thuc/phong_thuy/noi_hinh.yaml (bep_phuong_tot) |
| `pt_tam_nguyen` | Phong thủy | Tam nguyên và năm mốc (三元) | Một vòng tam nguyên bao nhiêu năm, năm Giáp Tý nào vào thượng nguyên? | A |  | rust/crates/khk-web/src/ghep/bat_trach.rs (YUAN_EPOCH); rust/crates/khk-tri-thuc/src/phong_thuy/mod.rs (NIEN_EPOCH, VAN_YEARS) |
| `pt_sao_nam` | Phong thủy | Sao năm và đường bay (年家九星) | Sao năm khởi từ sao nào, đổi mỗi năm ra sao, bay ra tám phương theo đường nào? | A |  | rust/crates/khk-tri-thuc/src/phong_thuy/mod.rs (nien_tinh, LUO_PATH) |
| `lh_luc_thu` | Lục Hào | Lục thú (六獸) | Lục thú khởi từ con nào theo can ngày? | A |  | rust/crates/khk-dich/src/lib.rs (six_spirits) |
| `tv_menh_chu` | Tử Vi | Mệnh chủ, Thân chủ (命主, 身主) | Sao Mệnh chủ và Thân chủ theo chi nào? | A |  | rust/crates/khk-tu-vi/src/sao_phu.rs (MENH_CHU, THAN_CHU, than_chu) |
| `bt_tieu_van` | Bát Tự | Tiểu vận (小運) | Tiểu vận khởi từ đâu cho nam và nữ? | none |  | KHK chưa có (không thấy 小運/tieu_van trong repo) |
| `tc_phan_da` | Thất Chính | Phân dã (分野) | Mười hai thứ và hai mươi tám tú ứng với nước nào? | none |  | KHK chưa có (that_chinh.rs chỉ có bảng 十二次 theo chi và cung, không có nước, châu) |
| `bt_ranh_nam` | Bát Tự | Ranh năm và ranh tháng (立春, 節) | Lập mệnh Bát Tự thì tháng tính theo tiết hay theo sóc, năm đổi ở Lập Xuân hay mồng một? | A |  | rust/crates/khk-lich/src/lib.rs (four_pillars, lap_xuan_truoc) |
| `km_thu_tu_doc` | Kỳ Môn | Thứ tự đọc một bàn Kỳ Môn | Đọc bàn Kỳ Môn bắt đầu từ ô nào, các ô khác xem lúc nào? | A |  | skills/khk-tam-thuc/references/reading-order.md; rust/crates/khk-giao-dien/src/tam_thuc.rs |
| `km_minh_la_can_nao` | Kỳ Môn | Người hỏi ứng với can nào | Khi xem việc theo giờ lập bàn, người hỏi (mình) là can giờ hay can ngày? | A | có | skills/khk-tam-thuc/references/reading-order.md (bước 1); rust/crates/khk-giao-dien/src/tam_thuc.rs |
| `km_ky_mon_hoi_hop` | Kỳ Môn | Cửa và ba kỳ cùng ô | Trong ô của việc, cửa và kỳ cái nào nặng hơn? | A |  | rust/crates/khk-giao-dien/src/tam_thuc.rs |
| `ln_thiep_hai` | Lục Nhâm | Phép thiệp hại (涉害) | Khi nhiều khắc cùng hợp hoặc cùng không hợp âm dương với can ngày, lấy thần nào làm sơ truyền? | A |  | rust/crates/khk-tam-thuc/src/luc_nham.rs (lap_khoa) |
| `ln_quy_nhan` | Lục Nhâm | Quý nhân ngày và đêm trong Lục Nhâm | Can Canh lấy quý nhân nào, và quý nhân nào dùng cho ban ngày? | A |  | rust/crates/khk-tam-thuc/src/luc_nham.rs (thien_tuong) |
| `ln_thuan_nghich` | Lục Nhâm | Chiều xếp mười hai thiên tướng | Khi nào xếp thuận, khi nào xếp nghịch? | A |  | rust/crates/khk-tam-thuc/src/luc_nham.rs (thien_tuong) |
| `ln_nguyet_tuong` | Lục Nhâm | Ngày đổi nguyệt tướng | Nguyệt tướng đổi lúc nào? | A |  | rust/crates/khk-tam-thuc/src/luc_nham.rs (nguyet_tuong) |
| `ln_ngay_dem` | Lục Nhâm | Ranh ngày và đêm khi chọn quý nhân | Giờ nào dùng quý nhân ngày, giờ nào dùng quý nhân đêm? | A |  | rust/crates/khk-tam-thuc/src/luc_nham.rs (mat_troi) |
| `pt_kim` | Phong thủy | Vòng 24 sơn dùng để định hướng (正針, 縫針, 中針) | La bàn có ba vòng 24 sơn lệch nhau nửa sơn; định tọa hướng lấy vòng nào làm chủ? | A |  | du-lieu/tu-dien/tu_dien.yaml (正針); du-lieu/tri-thuc/phong_thuy/nguon.yaml |

Câu trích và lý do từng điểm: `docs/DOI_CHIEU_SACH.md`.
