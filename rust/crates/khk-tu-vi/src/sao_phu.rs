//! Tạp diệu và các vòng sao an ngoài engine, bản Rust của `skills/khk-tu-vi/scripts/sao_phu.py`.
//!
//! Mỗi sao mang nhãn lớp nguồn: `TOAN_THU` (có bài an trong Toàn Thư quyển 2) hoặc `SACH_VIET`
//! (Tân Biên, chỉ an khi bật `vn_stars`). Sao theo tháng sinh để ngỏ khi sinh tháng nhuận.

use serde_json::{Value, json};

use crate::can_chi::{dich, du, so};
use crate::{GioiTinh, TuyChon};

/// Mã profile (`PROFILE_ID`).
pub const PROFILE_ID: &str = "KHK_TUVI_SAO_PHU_V1";

/// Mô tả các lớp nguồn (`SOURCES`); lớp sách Việt chỉ có khi bật `vn_stars`.
pub(crate) fn nguon(tuy_chon: TuyChon) -> Value {
    let mut v = json!({
        "TOAN_THU": {
            "source_id": "ziwei_quanshu", "label_vi": "Toàn Thư",
            "locator": "紫微斗數全書/卷二, các bài 安…訣",
            "url": "https://zh.wikisource.org/wiki/紫微斗數全書/卷二", "scan_verified": false,
        },
    });
    if tuy_chon.sao_sach_viet {
        v["SACH_VIET"] = json!({
            "source_id": "tuvi_tan_bien", "label_vi": "sách Việt",
            "locator": "Tử Vi Đẩu Số Tân Biên (Vân Đằng Thái Thứ Lang), chương An sao",
            "witness": "bảng an sao kèm số mục Tân Biên trong mã nguồn thư viện Nhật Nguyệt; chưa đối chiếu bản in",
            "scan_verified": false,
        });
    }
    v
}

/// Nguyên văn các bài an (`VERSES`).
pub(crate) fn bai_an() -> Value {
    json!({
        "bac_si": "安十二宫太岁杀禄诀：博士力士青龙续，小耗将军及奏书，蜚廉喜神病符录，天耗伏兵至宫府。\
                   要知不论男女命寻禄存星起，阳男阴女顺推轮，阴男阳女逆流行。",
        "thuong_su": "安天伤天使诀：命前六位是天伤，命后六位天使当。天伤安在奴仆宫，天使安在疾厄宫。",
        "thai_toa": "安三台八座二星诀：三台寻左辅将初一日加在左辅宫，顺数至本生日安之。\
                     八座寻右弼将初一加右弼宫逆数至本生日安之是也。",
        "khoc_hu": "安天哭天虚星诀（论本生年支）：天哭天虚起午宫，午宫起子两分踪，哭逆巳兮虚顺未，数到生年便居中。",
        "giai_than": "安天德月德解神诀：解神从戌上起子，逆数至当生年太岁上是也。",
        "triet": "安截路空亡诀（论本生年）：甲己申酉宫，乙庚午未宫，丙辛辰巳宫，丁壬寅卯宫，戊癸子丑宫。",
        "tuan": "安旬中空亡诀（论本生年）：甲子旬中空戌亥，甲寅旬中空子丑，甲辰旬中空寅卯，\
                 甲午旬中空辰巳，甲申旬中空午未，甲戌旬中空申酉。",
        "menh_chu": "安命主：贪狼子宫，巨门丑亥宫，禄存寅戌宫，文曲卯酉宫，廉真申辰宫，武曲巳未宫，破军午宫。",
        "than_chu": "安身主：子午人火玲星，丑未人天相星，寅申人天梁星，卯酉人天同星，辰戌人文昌星，巳亥人天机星。",
        "luu_tang_ho": "安丧门白虎吊客官府四飞星诀：流年太岁前二位是丧门，后二位是吊客，丧门对照安白虎，吊客对照安官府。",
        "luu_duc": "安天德月德解神诀：天德星从酉上起子，顺数至流年太岁上是也。月德星从子上起子，顺数至流年太岁上是也。",
    })
}

const BAC_SI: [(&str, &str, &str); 12] = [
    ("bac_si", "博士", "Bác Sĩ"),
    ("luc_si", "力士", "Lực Sĩ"),
    ("thanh_long", "青龍", "Thanh Long"),
    ("tieu_hao", "小耗", "Tiểu Hao"),
    ("tuong_quan", "將軍", "Tướng Quân"),
    ("tau_thu", "奏書", "Tấu Thư"),
    ("phi_liem", "蜚廉", "Phi Liêm"),
    ("hy_than", "喜神", "Hỷ Thần"),
    ("benh_phu", "病符", "Bệnh Phù"),
    ("dai_hao", "大耗", "Đại Hao"),
    ("phuc_binh", "伏兵", "Phục Binh"),
    ("quan_phu_bs", "官府", "Quan Phủ"),
];
const TRIET: [(usize, usize); 5] = [(8, 9), (6, 7), (4, 5), (2, 3), (0, 1)];
/// Mệnh chủ theo chi cung Mệnh.
const MENH_CHU: [&str; 12] = [
    "貪狼", "巨門", "祿存", "文曲", "廉貞", "武曲", "破軍", "武曲", "廉貞", "文曲", "祿存", "巨門",
];
/// Thân chủ theo chi năm (Tý, Ngọ để ngỏ).
const THAN_CHU: [&str; 12] = [
    "", "天相", "天梁", "天同", "文昌", "天機", "", "天相", "天梁", "天同", "文昌", "天機",
];

const THAI_TUE: [(&str, &str, &str); 12] = [
    ("thai_tue", "太歲", "Thái Tuế"),
    ("thieu_duong", "少陽", "Thiếu Dương"),
    ("tang_mon", "喪門", "Tang Môn"),
    ("thieu_am", "少陰", "Thiếu Âm"),
    ("quan_phu", "官符", "Quan Phù"),
    ("tu_phu", "死符", "Tử Phù"),
    ("tue_pha", "歲破", "Tuế Phá"),
    ("long_duc", "龍德", "Long Đức"),
    ("bach_ho", "白虎", "Bạch Hổ"),
    ("phuc_duc", "福德", "Phúc Đức"),
    ("dieu_khach", "弔客", "Điếu Khách"),
    ("truc_phu", "直符", "Trực Phù"),
];
const CO_THAN: [i64; 12] = [2, 2, 5, 5, 5, 8, 8, 8, 11, 11, 11, 2];
const QUA_TU: [i64; 12] = [10, 10, 1, 1, 1, 4, 4, 4, 7, 7, 7, 10];
const KIEP_SAT: [i64; 4] = [5, 2, 11, 8];
const HOA_CAI: [i64; 4] = [4, 1, 10, 7];
const DAO_HOA: [i64; 4] = [9, 6, 3, 0];
const PHA_TOAI: [i64; 3] = [5, 1, 9];
const LUU_HA: [i64; 10] = [9, 10, 7, 4, 5, 6, 8, 3, 11, 2];
const THIEN_TRU: [i64; 10] = [5, 6, 0, 5, 6, 8, 2, 6, 9, 10];
const VAN_TINH: [i64; 10] = [5, 6, 8, 9, 8, 9, 11, 0, 2, 3];
const THIEN_QUAN: [i64; 10] = [7, 4, 5, 2, 3, 9, 11, 9, 10, 6];
const THIEN_PHUC: [i64; 10] = [9, 8, 0, 11, 3, 2, 6, 5, 6, 5];

const NOTE_THAI_TUE: &str = "Toàn Thư chỉ an Tang Môn, Bạch Hổ, Điếu Khách, Quan Phù theo Thái Tuế lưu niên; sách Việt an cả vòng theo chi năm sinh";
const NOTE_THIEN_DUC: &str = "Toàn Thư an theo Thái Tuế lưu niên; sách Việt an theo chi năm sinh";
const NOTE_THIEN_KHONG: &str = "sao của sách Việt, an trước Thái Tuế một cung; khác sao 天空 của Toàn Thư (ở KHK ghi là Địa Không)";
const NOTE_THIEN_QUY: &str = "sách Việt đếm nghịch từ Văn Khúc; sách Trung Hoa đếm thuận";
const NOTE_LUU_HA: &str =
    "can Đinh và Canh: sách Trung Hoa (丁猴, 庚龍) an Đinh ở Thân, Canh ở Thìn, ngược với Tân Biên";
const NOTE_THIEN_TRU: &str = "can Quý: Tân Biên ở Tuất, sách Trung Hoa ở Hợi";

/// Một sao đã an.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sao {
    /// Mã sao.
    pub id: &'static str,
    /// Chữ Hán.
    pub han: &'static str,
    /// Tên tiếng Việt.
    pub vi: &'static str,
    /// Chi của ô.
    pub branch: usize,
    /// Nhóm (`bac_si`, `tap_dieu`, `thai_tue`).
    pub group: &'static str,
    /// Lớp nguồn.
    pub tier: &'static str,
    /// Ghi chú dị bản (chỉ lớp sách Việt).
    pub note: Option<&'static str>,
}

/// Sao chưa an được, kèm lý do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeNgo {
    /// Mã sao.
    pub id: &'static str,
    /// Tên tiếng Việt.
    pub vi: &'static str,
    /// Lý do.
    pub reason: &'static str,
}

impl DeNgo {
    pub(crate) fn json(&self) -> Value {
        json!({"id": self.id, "vi": self.vi, "reason": self.reason})
    }
}

/// Đầu vào của phép an (đã lấy từ engine).
#[derive(Debug, Clone)]
pub(crate) struct ThongTin<'a> {
    pub(crate) can: usize,
    pub(crate) chi: usize,
    pub(crate) thang: i64,
    pub(crate) ngay: i64,
    pub(crate) nhuan: bool,
    pub(crate) gioi_tinh: GioiTinh,
    /// Bật lớp sao sách Việt.
    pub(crate) sach_viet: bool,
    pub(crate) gio: usize,
    pub(crate) menh: usize,
    pub(crate) than: usize,
    /// Chi của Nô Bộc và Tật Ách.
    pub(crate) no_boc: usize,
    pub(crate) tat_ach: usize,
    /// Sao phụ engine đã an (chữ Hán, chi).
    pub(crate) phu_tinh: &'a [(&'static str, usize)],
}

impl ThongTin<'_> {
    fn phu(&self, ten: &str) -> Option<usize> {
        self.phu_tinh
            .iter()
            .find(|(t, _)| *t == ten)
            .map(|(_, b)| *b)
    }
}

/// Kết quả an sao (`sp.place`).
#[derive(Debug, Clone)]
pub(crate) struct KetQua {
    pub(crate) stars: Vec<Sao>,
    pub(crate) unresolved: Vec<DeNgo>,
    pub(crate) tuan: [usize; 2],
    pub(crate) triet: [usize; 2],
    pub(crate) menh_chu: Value,
    pub(crate) than_chu: Value,
}

fn i(v: usize) -> i64 {
    i64::try_from(v).expect("chỉ số nhỏ")
}

fn toan_thu(
    id: &'static str,
    han: &'static str,
    vi: &'static str,
    branch: usize,
    group: &'static str,
) -> Sao {
    Sao {
        id,
        han,
        vi,
        branch,
        group,
        tier: "TOAN_THU",
        note: None,
    }
}

/// Tuần (theo can chi năm) và Triệt (theo can năm).
fn tuan_triet(can: usize, chi: usize) -> ([usize; 2], [usize; 2]) {
    let dau = du(so(chi) - so(can), 12);
    let (t1, t2) = TRIET[can % 5];
    ([dich(dau, 10), dich(dau, 11)], [t1, t2])
}

fn ten_chu(han: &str) -> &'static str {
    match han {
        "貪狼" => "Tham Lang",
        "巨門" => "Cự Môn",
        "祿存" => "Lộc Tồn",
        "文曲" => "Văn Khúc",
        "廉貞" => "Liêm Trinh",
        "武曲" => "Vũ Khúc",
        "破軍" => "Phá Quân",
        "天相" => "Thiên Tướng",
        "天梁" => "Thiên Lương",
        "天同" => "Thiên Đồng",
        "文昌" => "Văn Xương",
        _ => "Thiên Cơ",
    }
}

fn menh_chu(menh: usize) -> Value {
    let han = MENH_CHU[menh];
    json!({"han": han, "vi": ten_chu(han), "tier": "TOAN_THU", "verse": "menh_chu"})
}

fn than_chu(chi: usize) -> Value {
    if chi.is_multiple_of(6) {
        return json!({
            "han": "火星 / 鈴星", "vi": "Hỏa Tinh hoặc Linh Tinh", "tier": "TOAN_THU", "verse": "than_chu",
            "resolved": false,
            "note": "nguyên văn gộp 「子午人火玲星」, không tách sao nào cho tuổi Tý, sao nào cho tuổi Ngọ; \
                     sách và phần mềm chia khác nhau, KHK để ngỏ",
        });
    }
    let han = THAN_CHU[chi];
    json!({"han": han, "vi": ten_chu(han), "tier": "TOAN_THU", "verse": "than_chu", "resolved": true})
}

/// Một sao lớp sách Việt: (mã, chữ Hán, tên, chỉ số ô chưa lấy dư, ghi chú).
type SaoViet = (
    &'static str,
    &'static str,
    &'static str,
    i64,
    Option<&'static str>,
);

fn sao_viet((id, han, vi, idx, note): SaoViet, group: &'static str) -> Sao {
    Sao {
        id,
        han,
        vi,
        branch: dich(0, idx),
        group,
        tier: "SACH_VIET",
        note,
    }
}

/// An lớp `SACH_VIET` (`place_vn`), đúng thứ tự bản Python.
#[expect(
    clippy::too_many_lines,
    reason = "bảng 30 sao viết theo thứ tự bản Python để dễ đối chiếu"
)]
fn an_sach_viet(t: &ThongTin<'_>, stars: &mut Vec<Sao>, unresolved: &mut Vec<DeNgo>) {
    let (can, nam) = (t.can, i(t.chi));
    for (k, (id, han, vi)) in THAI_TUE.iter().enumerate() {
        stars.push(sao_viet(
            (id, han, vi, nam + i(k), Some(NOTE_THAI_TUE)),
            "thai_tue",
        ));
    }
    // Can Đinh (3), Canh (6) có ghi chú Lưu Hà; can Quý (9) có ghi chú Thiên Trù.
    let theo_nam: [SaoViet; 18] = [
        (
            "thien_duc",
            "天德",
            "Thiên Đức",
            9 + nam,
            Some(NOTE_THIEN_DUC),
        ),
        (
            "nguyet_duc",
            "月德",
            "Nguyệt Đức",
            5 + nam,
            Some(NOTE_THIEN_DUC),
        ),
        (
            "thien_khong",
            "天空",
            "Thiên Không",
            nam + 1,
            Some(NOTE_THIEN_KHONG),
        ),
        ("co_than", "孤辰", "Cô Thần", CO_THAN[t.chi], None),
        ("qua_tu", "寡宿", "Quả Tú", QUA_TU[t.chi], None),
        ("dao_hoa", "桃花", "Đào Hoa", DAO_HOA[t.chi % 4], None),
        ("hoa_cai", "華蓋", "Hoa Cái", HOA_CAI[t.chi % 4], None),
        ("kiep_sat", "劫煞", "Kiếp Sát", KIEP_SAT[t.chi % 4], None),
        ("pha_toai", "破碎", "Phá Toái", PHA_TOAI[t.chi % 3], None),
        ("thien_quan", "天官", "Thiên Quan", THIEN_QUAN[can], None),
        ("thien_phuc", "天福", "Thiên Phúc", THIEN_PHUC[can], None),
        (
            "luu_ha",
            "流霞",
            "Lưu Hà",
            LUU_HA[can],
            (can == 3 || can == 6).then_some(NOTE_LUU_HA),
        ),
        (
            "thien_tru",
            "天廚",
            "Thiên Trù",
            THIEN_TRU[can],
            (can == 9).then_some(NOTE_THIEN_TRU),
        ),
        (
            "van_tinh",
            "流年文星",
            "Lưu Niên Văn Tinh",
            VAN_TINH[can],
            None,
        ),
        ("thien_la", "天羅", "Thiên La", 4, None),
        ("dia_vong", "地網", "Địa Võng", 10, None),
        ("thien_tai", "天才", "Thiên Tài", i(t.menh) + nam, None),
        ("thien_tho", "天壽", "Thiên Thọ", i(t.than) + nam, None),
    ];
    stars.extend(theo_nam.into_iter().map(|s| sao_viet(s, "tap_dieu")));

    if let Some(lt) = t.phu("祿存") {
        stars.push(sao_viet(
            ("quoc_an", "國印", "Quốc Ấn", i(lt) + 8, None),
            "tap_dieu",
        ));
        stars.push(sao_viet(
            ("duong_phu", "唐符", "Đường Phù", i(lt) - 7, None),
            "tap_dieu",
        ));
    } else {
        for (id, vi) in [("quoc_an", "Quốc Ấn"), ("duong_phu", "Đường Phù")] {
            unresolved.push(DeNgo {
                id,
                vi,
                reason: "chưa có vị trí Lộc Tồn",
            });
        }
    }
    let d = t.ngay;
    if let (Some(xuong), Some(khuc)) = (t.phu("文昌"), t.phu("文曲")) {
        stars.push(sao_viet(
            ("an_quang", "恩光", "Ân Quang", i(xuong) + (d - 1) - 1, None),
            "tap_dieu",
        ));
        let quy = (
            "thien_quy",
            "天貴",
            "Thiên Quý",
            i(khuc) - (d - 1) + 1,
            Some(NOTE_THIEN_QUY),
        );
        stars.push(sao_viet(quy, "tap_dieu"));
    } else {
        for (id, vi) in [("an_quang", "Ân Quang"), ("thien_quy", "Thiên Quý")] {
            unresolved.push(DeNgo {
                id,
                vi,
                reason: "chưa có vị trí Văn Xương, Văn Khúc",
            });
        }
    }
    let m = t.thang;
    let theo_thang: [SaoViet; 4] = [
        ("thien_y", "天醫", "Thiên Y", 1 + (m - 1), None),
        ("thien_giai", "天解", "Thiên Giải", 8 + (m - 1), None),
        ("dia_giai", "地解", "Địa Giải", 7 + (m - 1), None),
        (
            "dau_quan",
            "斗君",
            "Đẩu Quân",
            nam - (m - 1) + i(t.gio),
            None,
        ),
    ];
    for s in theo_thang {
        if t.nhuan {
            unresolved.push(DeNgo {
                id: s.0,
                vi: s.2,
                reason: "sinh tháng nhuận: sao an theo tháng để ngỏ",
            });
        } else {
            stars.push(sao_viet(s, "tap_dieu"));
        }
    }
}

/// An lớp `TOAN_THU`; bật `sach_viet` thì an thêm lớp `SACH_VIET`.
pub(crate) fn an_sao(t: &ThongTin<'_>) -> KetQua {
    let y = i(t.chi);
    let mut stars = Vec::new();
    let mut unresolved = Vec::new();

    if let Some(lt) = t.phu("祿存") {
        let buoc = if crate::dong_co::can_duong(t.can) == (t.gioi_tinh == GioiTinh::Nam) {
            1
        } else {
            -1
        };
        for (k, (id, han, vi)) in BAC_SI.iter().enumerate() {
            stars.push(toan_thu(id, han, vi, dich(lt, buoc * i(k)), "bac_si"));
        }
    } else {
        unresolved.push(DeNgo {
            id: "bac_si",
            vi: "Vòng Bác Sĩ",
            reason: "chưa có vị trí Lộc Tồn",
        });
    }
    stars.push(toan_thu(
        "thien_thuong",
        "天傷",
        "Thiên Thương",
        t.no_boc,
        "tap_dieu",
    ));
    stars.push(toan_thu(
        "thien_su",
        "天使",
        "Thiên Sứ",
        t.tat_ach,
        "tap_dieu",
    ));

    for (id, han, vi, goc, buoc) in [
        ("tam_thai", "三台", "Tam Thai", "左輔", 1),
        ("bat_toa", "八座", "Bát Tọa", "右弼", -1),
    ] {
        match t.phu(goc) {
            Some(b) if !t.nhuan => {
                stars.push(toan_thu(
                    id,
                    han,
                    vi,
                    dich(b, buoc * (t.ngay - 1)),
                    "tap_dieu",
                ));
            }
            _ => unresolved.push(DeNgo {
                id,
                vi,
                reason: "sinh tháng nhuận: Tả Phù, Hữu Bật chưa an nên chưa an sao này",
            }),
        }
    }
    stars.push(toan_thu(
        "thien_khoc",
        "天哭",
        "Thiên Khốc",
        dich(6, -y),
        "tap_dieu",
    ));
    stars.push(toan_thu(
        "thien_hu",
        "天虛",
        "Thiên Hư",
        dich(6, y),
        "tap_dieu",
    ));
    stars.push(toan_thu(
        "giai_than",
        "解神",
        "Giải Thần",
        dich(10, -y),
        "tap_dieu",
    ));

    if t.sach_viet {
        an_sach_viet(t, &mut stars, &mut unresolved);
    }
    let (tuan, triet) = tuan_triet(t.can, t.chi);
    KetQua {
        stars,
        unresolved,
        tuan,
        triet,
        menh_chu: menh_chu(t.menh),
        than_chu: than_chu(t.chi),
    }
}

/// Sao lưu niên Toàn Thư theo Thái Tuế năm xem (`luu_nien`): (mã, chi).
pub(crate) fn luu_nien(chi_xem: usize) -> [(&'static str, usize); 6] {
    [
        ("tang_mon", dich(chi_xem, 2)),
        ("dieu_khach", dich(chi_xem, -2)),
        ("bach_ho", dich(chi_xem, 8)),
        ("quan_phu", dich(chi_xem, 4)),
        ("thien_duc", dich(9, i(chi_xem))),
        ("nguyet_duc", dich(5, i(chi_xem))),
    ]
}

/// Ghi chú Nguyệt Đức lưu niên.
pub(crate) const NGUYET_DUC_NOTE: &str = "bản chép ghi 「月德星从子上起子」 (trùng với chính Thái Tuế, ngờ là chép sai); \
                                          KHK dùng lối thông dụng khởi Tý tại Tỵ";
