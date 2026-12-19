//! Bảng chữ của phần bổ sung, sinh từ `skills/khk-bat-tu/scripts/bo_sung.py` (chép đúng từng chữ).

/// Nguồn trích theo từng mục (`SOURCES` của `bo_sung.py`).
pub(crate) const NGUON: &[(&str, &[(&str, &str)])] = &[
    (
        "nap_am",
        &[
            ("section", "卷一 总论纳音; 释六十甲子性质吉凶"),
            ("text", "纳音之法，同类娶妻，隔八生子，律吕相生之法也"),
        ],
    ),
    (
        "truong_sinh",
        &[
            (
                "section",
                "卷二 论天干阴阳生死; 论五行旺相休囚死并寄生十二宫",
            ),
            (
                "text",
                "五行寄生十二宫：长生、沐浴、冠带、临官、帝旺、衰、病、死、墓、绝、胎、养 … 阳生阴死，阳死阴生，循环逆顺，变化见矣",
            ),
        ],
    ),
    (
        "tuan_khong",
        &[
            ("section", "卷三 论空亡"),
            (
                "text",
                "故以甲旬尽处曰空亡，盖有是位而无禄，曰空；有支而无干，曰亡",
            ),
        ],
    ),
    (
        "triet_lo",
        &[
            ("section", "卷三 论空亡"),
            (
                "text",
                "故甲己见申酉，乙庚见午未，丙辛见辰巳，丁壬见寅卯，戊癸见戌亥",
            ),
        ],
    ),
    (
        "can_hop",
        &[
            ("section", "卷二 论十干合"),
            ("text", "唯阴见阳，阳见阴为合"),
        ],
    ),
    (
        "luc_hop",
        &[("section", "卷二 论支元六合"), ("text", "子合丑，寅合亥")],
    ),
    (
        "tam_hop",
        &[
            ("section", "卷二 论支元三合"),
            ("text", "若三字缺一则化不成局"),
        ],
    ),
    (
        "luc_xung",
        &[
            ("section", "卷二 论冲击"),
            ("text", "地支取七位为冲，犹天干取七位为煞之义"),
        ],
    ),
    (
        "tam_hinh",
        &[
            ("section", "卷二 论三刑"),
            (
                "text",
                "极十数而为无礼之刑；寅逆至巳，巳逆至申，极十数而为无恩之刑；丑顺至戌，戌顺至未，极十数而为恃势之刑",
            ),
        ],
    ),
    (
        "tu_hinh",
        &[("section", "卷二 论三刑"), ("text", "辰午酉亥何以谓之自刑")],
    ),
    (
        "luc_hai",
        &[
            ("section", "卷二 论六害"),
            ("text", "六害者，十二支凌战之辰也"),
        ],
    ),
    (
        "loc",
        &[
            ("section", "卷三 论十干禄"),
            (
                "text",
                "所以甲禄寅，乙禄卯，庚禄申，辛禄酉，壬禄亥，癸禄子，丙禄已，丁禄午，戊寄已，已寄午",
            ),
        ],
    ),
    (
        "duong_nhan",
        &[
            ("section", "卷三 论羊刃"),
            ("text", "故羊刃常居禄前一辰 … 子平以甲丙戊庚壬五阳干有刃"),
        ],
    ),
    (
        "kim_du",
        &[("section", "卷三 论金舆"), ("text", "故金舆常居禄前二辰")],
    ),
    (
        "thien_at",
        &[
            ("section", "卷三 论天乙贵人"),
            (
                "text",
                "所以牛羊为贵 … 所以鼠猴为贵 … 故寻寄火贵于酉亥，寄水贵于卯巳 … 故以马虎为贵",
            ),
        ],
    ),
    (
        "dich_ma",
        &[
            ("section", "卷三 论驿马"),
            (
                "text",
                "寅午戌生人，马在申 … 申子辰人，马在寅 … 巳酉丑人，马在亥 … 亥卯未人，马在巳",
            ),
        ],
    ),
    (
        "tuong_tinh",
        &[
            ("section", "卷二 论将星华盖"),
            ("text", "故以三合中位谓之将星"),
        ],
    ),
    (
        "hoa_cai",
        &[
            ("section", "卷二 论将星华盖"),
            ("text", "故以三合底处得库谓之华盖"),
        ],
    ),
    (
        "ham_tri",
        &[
            ("section", "卷二 论咸池"),
            (
                "text",
                "寅午戌卯、已酉丑午、申子辰酉、亥卯未子即长生第二位沐浴之宫是也",
            ),
        ],
    ),
    (
        "kiep_sat",
        &[
            ("section", "卷三 论劫煞亡神"),
            ("text", "劫在五行绝处，亡在五行临官，俱属寅申巳亥"),
        ],
    ),
    (
        "vong_than",
        &[
            ("section", "卷三 论劫煞亡神"),
            ("text", "劫在五行绝处，亡在五行临官，俱属寅申巳亥"),
        ],
    ),
    (
        "co_than",
        &[
            ("section", "卷三 论孤辰寡宿"),
            (
                "text",
                "如亥子丑逐方三位，进前一辰见寅为孤，退后一辰见戌为寡",
            ),
        ],
    ),
    (
        "qua_tu",
        &[
            ("section", "卷三 论孤辰寡宿"),
            (
                "text",
                "如亥子丑逐方三位，进前一辰见寅为孤，退后一辰见戌为寡",
            ),
        ],
    ),
    (
        "nguyet_duc",
        &[
            ("section", "卷三 论天月德"),
            (
                "text",
                "申子辰会酉出，庚入垣于壬；亥卯未会干出，丙入垣于甲；寅午戌会卯出，甲入垣于丙；巳酉丑会子出，壬入垣于庚",
            ),
        ],
    ),
    (
        "nguyet_duc_hop",
        &[
            ("section", "卷三 论天月德"),
            (
                "text",
                "月备合，如正月丙与辛合，二月甲与己合，三月壬与丁合，四月庚与乙合，余照此",
            ),
            (
                "note",
                "月备合 là chữ chép nhầm của 月德合 (古今圖書集成 第599卷 chép 月德合). Sáu sách cùng một bảng, không có dị bản: 三命通會, 五行精紀 (月合), 玉照定真經, 御定星厯考原, 欽定協紀辨方書, 玉匣記.",
            ),
        ],
    ),
    (
        "thien_duc",
        &[
            ("source_id", "shenfeng_tongkao"),
            (
                "section",
                "神峰通考 (论女命); 星學大成 卷一 論天德貴人歌; 協紀辨方書 卷五 天德",
            ),
            (
                "text",
                "天德贵人，正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚之例",
            ),
            (
                "note",
                "Tháng Mão, Ngọ, Dậu, Tý sách ghi quẻ 坤 乾 艮 巽; trên lá số xét chi Thân, Hợi, Dần, Tỵ (神峰通考: 「二月生见申字 … 五月生见亥字 … 八月生见寅字」).",
            ),
        ],
    ),
];
/// Ba mươi cặp nạp âm (Hán, Việt).
pub(crate) const NAP_AM: [(&str, &str); 30] = [
    ("海中金", "Hải Trung Kim"),
    ("爐中火", "Lư Trung Hỏa"),
    ("大林木", "Đại Lâm Mộc"),
    ("路旁土", "Lộ Bàng Thổ"),
    ("劍鋒金", "Kiếm Phong Kim"),
    ("山頭火", "Sơn Đầu Hỏa"),
    ("澗下水", "Giản Hạ Thủy"),
    ("城頭土", "Thành Đầu Thổ"),
    ("白蠟金", "Bạch Lạp Kim"),
    ("楊柳木", "Dương Liễu Mộc"),
    ("井泉水", "Tuyền Trung Thủy"),
    ("屋上土", "Ốc Thượng Thổ"),
    ("霹靂火", "Tích Lịch Hỏa"),
    ("松柏木", "Tùng Bách Mộc"),
    ("長流水", "Trường Lưu Thủy"),
    ("沙中金", "Sa Trung Kim"),
    ("山下火", "Sơn Hạ Hỏa"),
    ("平地木", "Bình Địa Mộc"),
    ("壁上土", "Bích Thượng Thổ"),
    ("金箔金", "Kim Bạch Kim"),
    ("覆燈火", "Phú Đăng Hỏa"),
    ("天河水", "Thiên Hà Thủy"),
    ("大驛土", "Đại Trạch Thổ"),
    ("釵釧金", "Thoa Xuyến Kim"),
    ("桑柘木", "Tang Đố Mộc"),
    ("大溪水", "Đại Khê Thủy"),
    ("沙中土", "Sa Trung Thổ"),
    ("天上火", "Thiên Thượng Hỏa"),
    ("石榴木", "Thạch Lựu Mộc"),
    ("大海水", "Đại Hải Thủy"),
];
/// Ghi chú tên Việt lệch chữ Hán.
pub(crate) const NAP_AM_GHI_CHU: [(&str, &str); 3] = [
    (
        "井泉水",
        "bản chép viết 井泉水 (Tỉnh Tuyền Thủy); lịch Việt và một số sách viết 泉中水",
    ),
    ("大驛土", "chữ Hán đọc Đại Dịch Thổ"),
    ("桑柘木", "chữ Hán đọc Tang Chá Mộc"),
];
/// Ghi chú chung của Nhận can âm.
pub(crate) const AM_NHAN_NOTE: &str = "Dị bản, chỉ tham khảo: luận Bát Tự chỉ dùng Nhận của can dương; dòng này không tính điểm và không đưa vào lời giải.";
/// Nguồn của Nhận can âm: chi sau Lộc (9 sách).
pub(crate) const AM_NHAN_SAU_LOC: &[(&str, &str)] = &[
    ("source_id", "yilin_buyi"),
    ("position_vi", "chi sau Lộc (禄前一位)"),
    (
        "books",
        "李虛中命書, 五行精紀, 張果星宗, 星學大成, 星命溯源, 易林補遺, 神峰通考 (羊刃歌), 紫微斗數全書, 欽定協紀辨方書",
    ),
    (
        "section",
        "易林補遺 卷74 总论星煞值鬼诀之四 (một trong 9 sách)",
    ),
    (
        "text",
        "羊刃煞起例：甲日在卯，乙日在辰，丙戊日在午，丁己日在未，庚日在酉，辛日在戌，壬日在子，癸日在丑",
    ),
];
/// Nguồn của Nhận can âm: chi trước Lộc (滴天髓闡微).
pub(crate) const AM_NHAN_TRUOC_LOC: &[(&str, &str)] = &[
    ("source_id", "ditiansui_chanwei"),
    ("position_vi", "chi trước Lộc"),
    ("books", "滴天髓闡微 (Nhậm Thiết Tiều)"),
    ("section", "滴天髓闡微 (任氏曰, câu 兵权獬豸弁冠客)"),
    (
        "text",
        "如春之甲用卯刃，乙用寅刃；夏之丙用午刃丁用巳刃，秋之庚用酉刃，辛用申刃，冬之用子刃，癸用亥刃是也",
    ),
    (
        "note",
        "Chữ 「冬之用子刃」 sót chữ 壬. Sách không nói can Kỷ.",
    ),
];
/// Các sao chưa an.
pub(crate) const CHUA_AN: [&str; 7] = [
    "Văn Xương",
    "Học Đường",
    "Từ Quán",
    "Thái Cực",
    "Tam Kỳ",
    "Nguyên Thần",
    "Thiên La Địa Võng",
];
/// Các dị bản đã chọn.
pub(crate) const DI_BAN: [&str; 6] = [
    "Trường sinh: Mậu theo Bính (sinh ở Dần), Kỷ theo Đinh (sinh ở Dậu), khớp với Lộc của Mậu ở Tỵ, Kỷ ở Ngọ mà mọi sách đều chép. Câu 水土长生居申 (Thổ theo Thủy, sinh ở Thân) trong 神峰通考, 玉照定真經 nói về hành Thổ, không phải can Mậu Kỷ.",
    "Can âm đi nghịch (阳生阴死) theo 三命通會, 淵海子平, 神峰通考. Lời chú 滴天髓 dặn 「若專執生死推斷，則誤矣」: đừng lấy riêng chữ Tử, Tuyệt của can âm mà kết luận là yếu.",
    "Dương Nhận: luận Bát Tự chỉ dùng năm can dương theo phép Tử Bình (淵海子平, 三命通會, 神峰通考). Nhận của can âm chỉ hiện ở `than_sat_tham_khao`, gắn nhãn dị bản, không tính điểm, không đưa vào lời giải, theo hai vị trí: (a) chi sau Lộc: Ất Thìn, Đinh Mùi, Kỷ Mùi, Tân Tuất, Quý Sửu (9 sách: 李虛中命書, 五行精紀, 張果星宗, 星學大成, 星命溯源, 易林補遺, 神峰通考 bài 羊刃歌, 紫微斗數全書, 協紀辨方書); (b) chi trước Lộc: Ất Dần, Đinh Tỵ, Tân Thân, Quý Hợi (滴天髓闡微; sách không nói can Kỷ nên để trống).",
    "Tam hợp chỉ tính khi đủ ba chi (若三字缺一则化不成局); không báo bán hợp.",
    "Thiên Ất: Giáp Mậu Canh ở Sửu Mùi, Tân ở Dần Ngọ theo bốn sách (三命通會, 協紀辨方書, 張果星宗, 星學大成). Bài vè trong 神峰通考 để Canh Tân ở Dần Ngọ.",
    "Thiên Đức: tháng Tý ở Tỵ (巽) theo bốn sách; một chỗ trong 神峰通考 ghi Tý, ngờ chép nhầm.",
];
