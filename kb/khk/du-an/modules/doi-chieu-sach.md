# Đối chiếu chéo giữa các sách

<!-- Trang sinh tự động: python sources/tools/kb_dong_bo.py --write. Đừng sửa tay; sửa file nguồn rồi sinh lại. -->

- Nguồn: `sources/doi_chieu.yaml`, `docs/DOI_CHIEU_SACH.md`, `sources/tools/doi_chieu.py` · Số file: 3 · Dấu nguồn: `6933f1c5ddfb` · State: current

## Quy tắc chọn

Chủ nhà dặn ngày 2026-11-26: lấy kết quả trùng nhiều nhất giữa các sách; khi các sách lệch nhau nhiều thì suy luận kỹ nên dùng bản nào và ghi lý do. Mỗi sách chỉ tính một phiếu cho một cách, dù nhắc nhiều lần. Sách chép lại cả hai cách thì được ghi ở cả hai bên.

## 56 điểm đối chiếu

| Mã | Môn | Bảng | Câu hỏi | KHK chọn | Suy luận | Mã nguồn |
|---|---|---|---|---|---|---|
| `bt_thien_at` | Bát Tự | Thiên Ất Quý Nhân (天乙貴人) | Can Canh và can Tân có quý nhân ở đâu? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_THIEN_AT) |
| `bt_tang_can` | Bát Tự | Can tàng trong chi (地支藏干) | Mỗi chi chứa những can nào? | A |  | skills/khk-bat-tu/scripts/bat_tu_cli.py (HIDDEN_STEMS) |
| `bt_loc` | Bát Tự | Lộc của mười can (十干祿) | Lộc của Mậu và Kỷ ở đâu? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_LOC) |
| `bt_duong_nhan` | Bát Tự | Dương Nhận (羊刃, 陽刃) | Can âm (Ất Đinh Kỷ Tân Quý) có Nhận không? | A | có | skills/khk-bat-tu/scripts/bo_sung.py (than_sat_targets) |
| `bt_truong_sinh_tho` | Bát Tự | Trường sinh của Thổ (戊己長生) | Mậu và Kỷ khởi vòng trường sinh ở đâu? | A | có | skills/khk-bat-tu/scripts/bo_sung.py (_SINH) |
| `bt_am_can_nghich` | Bát Tự | Vòng trường sinh của can âm (陽生陰死) | Can âm có đi nghịch (chỗ can dương sinh là chỗ can âm tử) không? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (truong_sinh) |
| `bt_thien_duc` | Bát Tự | Thiên Đức (天德) | Thiên Đức của mười hai tháng ở đâu? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_THIEN_DUC) |
| `bt_nguyet_duc` | Bát Tự | Nguyệt Đức (月德) | Nguyệt Đức của mười hai tháng ở đâu? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_NGUYET_DUC) |
| `bt_nguyet_duc_hop` | Bát Tự | Nguyệt Đức Hợp (月德合) | Nguyệt Đức Hợp của mười hai tháng ở can nào? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_NGUYET_DUC_HOP) |
| `bt_sao_tam_hop` | Bát Tự | Dịch Mã, Hàm Trì, Kiếp Sát (các sao theo tam hợp) | Dịch Mã, Hàm Trì, Kiếp Sát an theo chi năm ra sao? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_by_cuc) |
| `bt_khoi_van` | Bát Tự | Tuổi vào đại vận (起運) | Đổi số ngày tới tiết ra tuổi vào vận thế nào? | A |  | skills/khk-bat-tu/scripts/bat_tu_cli.py (đại vận) |
| `lh_quai_than` | Lục Hào | Quái thân (卦身) | Có tính quái thân không, và dùng nó ra sao? | A |  | skills/khk-luc-hao/scripts/luc_hao_cli.py (quai_than) |
| `lh_phuc_than` | Lục Hào | Phục thần (伏神) | Khi dụng thần không hiện trên quẻ thì tìm ở đâu? | A |  | skills/khk-luc-hao/scripts/luc_hao_cli.py (useful.fushen) |
| `lh_tien_thoai` | Lục Hào | Tiến thần, thoái thần (進神, 退神) | Những cặp hào nào hóa tiến, những cặp nào hóa thoái? | A | có | knowledge/tools/luc_hao.py; chưa có trên trang |
| `lh_phan_ngam` | Lục Hào | Phản ngâm (反吟) | Quẻ hóa thế nào thì gọi là phản ngâm? | A |  | knowledge/tools/luc_hao.py; chưa có trên trang |
| `lh_phuc_ngam` | Lục Hào | Phục ngâm (伏吟) | Quẻ hóa thế nào thì gọi là phục ngâm? | A |  | knowledge/tools/luc_hao.py; chưa có trên trang |
| `tc_cung_do` | Thất Chính | Ranh mười hai cung (過宮度數) | Mười hai cung chia theo mốc nào? | A |  | skills/khk-tam-thuc/scripts/khk_qizheng.py (ci_of) |
| `tn_thien_xa` | Trạch Nhật | Thiên Xá (天赦) | Ngày Thiên Xá là những ngày nào? | A |  | artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml (天赦) |
| `tn_thien_an` | Trạch Nhật | Thiên Ân (天恩) | Ngày Thiên Ân là những ngày nào? | A |  | artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml (天恩) |
| `tn_mau_thuong` | Trạch Nhật | Mẫu Thương (母倉) | Ngày Mẫu Thương theo mùa là những chi nào? | A |  | artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml (母倉) |
| `km_cuc_tiet_khi` | Kỳ Môn | Số cục theo tiết khí (陰陽遁局) | Mỗi tiết khí dùng ba cục nào cho thượng, trung, hạ nguyên? | A |  | artifact/ENGINE/CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py (JU_TABLE) |
| `ta_hanh_cung` | Thái Ất | Thái Ất đi cung (太乙行宮) | Thái Ất ở mỗi cung mấy năm, có vào cung giữa không? | A |  | skills/khk-tam-thuc/scripts/khk_taiyi.py (taiyi_palace) |
| `pt_dai_du_nien` | Phong thủy | Bài Đại Du Niên (大遊年歌) | Tám sao du niên xếp vào tám hướng theo bài nào? | A |  | web/bat_trach.py (YOU_NIAN) |
| `bt_nap_am` | Bát Tự | Nạp âm sáu mươi Giáp Tý (納音) | Ba mươi cặp can chi ứng với hành nạp âm nào; có cặp nào các sách chép khác hành không? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_NAP_AM, nap_am); artifact/ENGINE/CURRENT_RUN4304/ZIWEI/ziwei_core.py (NAYIN_PAIRS, NAYIN_ELEMENT) dùng qua skills/khk-tu- |
| `bt_co_than_qua_tu` | Bát Tự | Cô Thần, Quả Tú (孤辰, 寡宿) | Cô Thần, Quả Tú tính theo chi năm, ba chi một phương, ở chi nào? | A |  | skills/khk-bat-tu/scripts/bo_sung.py (_PHUONG, than_sat_targets: co_than, qua_tu theo year_branch); skills/khk-tu-vi/scripts/sao_phu.py (CO_THAN, QUA_TU, lớp SA |
| `km_luc_nghi_kich_hinh` | Kỳ Môn | Lục nghi kích hình (六儀擊刑) | Sáu nghi tới cung nào thì gọi là kích hình? | A |  | skills/khk-tam-thuc/scripts/khk_qimen.py (LIUYI_JIXING; patterns của từng cung có key 六儀擊刑) |
| `km_bat_than` | Kỳ Môn | Tên tám thần (八神) | Vị thứ năm và thứ sáu của tám thần gọi là 白虎 玄武 hay 勾陳 朱雀? | A | có | skills/khk-tam-thuc/scripts/khk_qimen.py (SPIRITS; dòng 86-87 đặt thần) |
| `lh_nap_giap` | Lục Hào | Nạp giáp (納甲) | Tám quẻ nạp can nào, và nạp chi từng hào thế nào? | A |  | artifact/ENGINE/CURRENT_RUN28254/LIUYAO/najia_six_spirits_k3.py (NAJIA, profile ZENSHAN_BUYI_WIKISOURCE_AUGMENTED_NAJIA_K3; cảnh báo NAJIA_EDITORIAL_LAYER ở ski |
| `tv_khoi_viet` | Tử Vi | Thiên Khôi, Thiên Việt (天魁, 天鉞) | Can Bính, Đinh có Khôi Việt ở Hợi Dậu hay Hợi Tuất? | T | có | skills/khk-tu-vi/scripts/tuvi_cli.py (KHOI_VIET_VARIANTS) |
| `tn_tam_sat` | Trạch Nhật | Tam Sát (三煞) | Tam Sát theo tam hợp nằm ở ba chi nào? | A |  | artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/MONTH_FACTOR_PROFILE_XJBF_V20_31.yaml (劫煞, 災煞, 月煞 theo tháng); factor_engine.py MONTH_KEYS. Chưa có Tam Sát theo NĂM |
| `tn_hoang_dao` | Trạch Nhật | Hoàng đạo, hắc đạo (黃道黑道) | Thanh Long khởi ở giờ nào theo chi ngày, và thứ tự mười hai thần? | A |  | web/xem_ngay.py (HOANG_DAO_SEQ, HOANG_DAO_GOOD, HOANG_DAO_START) |
| `km_trung_ngu` | Kỳ Môn | Cung giữa gửi ở đâu (中五寄宮) | Cung 5 và sao Thiên Cầm gửi ở Khôn 2 hay có lúc gửi Cấn 8? | A |  | skills/khk-tam-thuc/scripts/khk_qimen.py (_lodge: 5 thành 2; RING; palaces lodged_in=2) |
| `tn_nguyet_yem` | Trạch Nhật | Nguyệt Yếm (月厭) | Nguyệt Yếm của mười hai tháng ở chi nào? | A |  | artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/MONTH_FACTOR_PROFILE_XJBF_V20_31.yaml (trường 月厭 theo từng tháng; MONTH_KEYS trong factor_engine.py dòng 9) |
| `tn_nguyet_an` | Trạch Nhật | Nguyệt Ân, Tứ Tướng, Thời Đức (月恩, 四相, 時德) | Nguyệt Ân theo tháng, Tứ Tướng và Thời Đức theo mùa ở can chi nào? | A |  | artifact/ENGINE/CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml (factor 月恩 MONTH_STEM_LOOKUP; 四相 SEASON_STEM_SET; 時徳 SEASON_BRANCH_SET) |
| `km_cuu_tinh_bat_mon` | Kỳ Môn | Cung gốc của chín sao, tám cửa (九星, 八門) | Chín sao và tám cửa vốn ở cung nào? | A |  | artifact/ENGINE/CURRENT_RUN9604/QIMEN/qimen_core.py (STARS, DOORS); khk_qimen.py nhận STARS/DOORS qua tham số plates() |
| `km_sieu_than` | Kỳ Môn | Siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) | Định cục theo phù đầu có siêu thần, tiếp khí, đặt nhuận, hay chỉ theo tiết đang hành (sách bổ)? | A |  | skills/khk-tam-thuc/scripts/khk_qimen_ju.py (block_for, ZHIRUN_MIN_DAYS); tam_thuc_cli.py qimen(): profile mặc định CHAOJIE, CHAIBU là dị bản (other_arrangement, ghi chú ARRANGEMENT_VARIANT) |
| `ta_tich_nien` | Thái Ất | Tích niên Thái Ất (太乙積年) | Số tích niên tính từ mốc nào và chia thế nào để ra cục? | A |  | skills/khk-tam-thuc/scripts/khk_taiyi.py (EPOCH_YEAR=724, EPOCH_ACCUMULATED=1_937_281, year_chart; hàm chia _one_based(acc,360) rồi 72 ở dòng 99-100) |
| `ta_thien_muc` | Thái Ất | Thiên Mục, chủ toán, khách toán (天目, 主算, 客算) | Thiên Mục đi mười sáu thần thế nào ở dương độn và âm độn? | A |  | skills/khk-tam-thuc/scripts/khk_taiyi.py (TIANMU_YANG, TIANMU_YIN, RING16, count_suan, ju_chart) |
| `pt_menh_quai` | Phong thủy | Mệnh quái Bát Trạch (命卦) | Mệnh quái nam nữ khởi từ cung nào theo tam nguyên, số 5 gửi cung nào? | A |  | web/bat_trach.py (START, YUAN_EPOCH, EAST, fu_yuan) |
| `pt_24_son` | Phong thủy | Hai mươi bốn sơn (二十四山) | Mỗi quẻ quản ba sơn nào? | A |  | artifact/ENGINE/CURRENT_RUN17154/REGISTRIES/C35_FENGSHUI_DIRECTIONAL_PROFILES_V1.yaml (XIEJI_24SHAN_V1.groups) |
| `pt_bep` | Phong thủy | Chỗ đặt bếp (竈座, 火門) | Bếp đặt ở phương tốt hay phương xấu, tính từ đâu? | A |  | knowledge/tools/phong_thuy.py (xem_nha); knowledge/phong_thuy/noi_hinh.yaml (bep_phuong_tot) |
| `pt_tam_nguyen` | Phong thủy | Tam nguyên và năm mốc (三元) | Một vòng tam nguyên bao nhiêu năm, năm Giáp Tý nào vào thượng nguyên? | A |  | web/bat_trach.py (YUAN_EPOCH); knowledge/tools/phong_thuy.py (NIEN_EPOCH, VAN_YEARS) |
| `pt_sao_nam` | Phong thủy | Sao năm và đường bay (年家九星) | Sao năm khởi từ sao nào, đổi mỗi năm ra sao, bay ra tám phương theo đường nào? | A |  | knowledge/tools/phong_thuy.py (nien_tinh, LUO_PATH) |
| `lh_luc_thu` | Lục Hào | Lục thú (六獸) | Lục thú khởi từ con nào theo can ngày? | A |  | artifact/ENGINE/CURRENT_RUN28254/LIUYAO/najia_six_spirits_k3.py (SPIRITS, START; gọi từ skills/khk-luc-hao/scripts/luc_hao_cli.py:161) |
| `tv_menh_chu` | Tử Vi | Mệnh chủ, Thân chủ (命主, 身主) | Sao Mệnh chủ và Thân chủ theo chi nào? | A |  | skills/khk-tu-vi/scripts/sao_phu.py (MENH_CHU, THAN_CHU; 子午 Thân chủ xử lý riêng ở dòng ~126 là 火星/鈴星) |
| `bt_tieu_van` | Bát Tự | Tiểu vận (小運) | Tiểu vận khởi từ đâu cho nam và nữ? | none |  | KHK chưa có (không thấy 小運/tieu_van trong repo) |
| `tc_phan_da` | Thất Chính | Phân dã (分野) | Mười hai thứ và hai mươi tám tú ứng với nước nào? | none |  | KHK chưa có (khk_qizheng.py chỉ có bảng 十二次-chi-cung, dòng 49, không có nước/châu) |
| `bt_ranh_nam` | Bát Tự | Ranh năm và ranh tháng (立春, 節) | Lập mệnh Bát Tự thì tháng tính theo tiết hay theo sóc, năm đổi ở Lập Xuân hay mồng một? | A |  | skills/khk-lich/scripts/khk_lich.py (four_pillars: lichun = tiết 315 gần nhất đã qua, year_num = lichun.utc.year; month_branch theo prev_jie) |
| `km_thu_tu_doc` | Kỳ Môn | Thứ tự đọc một bàn Kỳ Môn | Đọc bàn Kỳ Môn bắt đầu từ ô nào, các ô khác xem lúc nào? | A |  | skills/khk-tam-thuc/references/reading-order.md; web/static/huong-dan.js (HELP_DOC ky-mon-kq, kymonDoc) |
| `km_minh_la_can_nao` | Kỳ Môn | Người hỏi ứng với can nào | Khi xem việc theo giờ lập bàn, người hỏi (mình) là can giờ hay can ngày? | A | có | skills/khk-tam-thuc/references/reading-order.md (bước 1); web/static/huong-dan.js (kymonDoc) |
| `km_ky_mon_hoi_hop` | Kỳ Môn | Cửa và ba kỳ cùng ô | Trong ô của việc, cửa và kỳ cái nào nặng hơn? | A |  | web/static/huong-dan.js (kymonDoc, bước cửa và bước kỳ) |
| `ln_thiep_hai` | Lục Nhâm | Phép thiệp hại (涉害) | Khi nhiều khắc cùng hợp hoặc cùng không hợp âm dương với can ngày, lấy thần nào làm sơ truyền? | A |  | knowledge/tools/luc_nham.py (khoa) |
| `ln_quy_nhan` | Lục Nhâm | Quý nhân ngày và đêm trong Lục Nhâm | Can Canh lấy quý nhân nào, và quý nhân nào dùng cho ban ngày? | A |  | knowledge/tools/luc_nham.py (thien_tuong) |
| `ln_thuan_nghich` | Lục Nhâm | Chiều xếp mười hai thiên tướng | Khi nào xếp thuận, khi nào xếp nghịch? | A |  | knowledge/tools/luc_nham.py (thien_tuong) |
| `ln_nguyet_tuong` | Lục Nhâm | Ngày đổi nguyệt tướng | Nguyệt tướng đổi lúc nào? | A |  | rust/crates/khk-tam-thuc/src/luc_nham.rs (nguyet_tuong) |
| `ln_ngay_dem` | Lục Nhâm | Ranh ngày và đêm khi chọn quý nhân | Giờ nào dùng quý nhân ngày, giờ nào dùng quý nhân đêm? | A |  | rust/crates/khk-tam-thuc/src/luc_nham.rs (mat_troi) |

Câu trích và lý do từng điểm: `docs/DOI_CHIEU_SACH.md`. Sinh lại: `python sources/tools/doi_chieu.py --write`.
