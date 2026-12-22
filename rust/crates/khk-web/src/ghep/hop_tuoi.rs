//! Xem hợp tuổi hai người (`POST /phan/hop-tuoi`): cưới hỏi hoặc làm ăn. Mỗi cách xem ghi riêng kết
//! quả và câu sách, không cộng điểm vì không sách nào cộng.
//!
//! - Cung mệnh phối hôn: 玉匣記, mục 男女配宮合婚法. Sao phối là *tiểu du niên* (小遊年, 協紀辨方書 卷二:
//!   "後世借以為男女生命合婚之用"), khác *đại du niên* (大遊年) của Bát Trạch dùng để xem nhà.
//! - Bản mệnh tú: 宿曜經, phẩm 三九秘宿, hợp cho kết giao, làm ăn.
//! - Can chi năm: quan hệ hợp, xung, hình, hại của 三命通會 卷二.
//! - Mệnh nạp âm: chỉ để tham khảo; 協紀辨方書 卷三十六 bác cách này.

use khk_bat_tu::bo_sung::nap_am;
use khk_bat_tu::can_chi::{CAN, CAN_VI, CHI, CHI_VI, CanChi, Hanh};
use khk_lich::am_lich::{self, LunarDate};
use khk_lich::thoi_gian::{Ngay, so_ngay_trong_thang};
use serde_json::{Value, json};

use super::bat_trach;
use crate::api::ApiError;

/// Năm sinh nhỏ nhất.
const NAM_MIN: i32 = 1900;
/// Năm sinh lớn nhất.
const NAM_MAX: i32 = 2100;
/// Kinh độ Mặt Trời của Lập Xuân.
const LAP_XUAN: i64 = 315;

/// Việc cần xem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MucDich {
    /// Cưới hỏi.
    Cuoi,
    /// Làm ăn, kết giao.
    LamAn,
}

/// Ngày sinh như người nhập.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NgaySinh {
    /// Dương lịch.
    Duong(Ngay),
    /// Âm lịch.
    Am(LunarDate),
}

/// Một người.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Nguoi {
    pub(crate) ten: String,
    pub(crate) sinh: NgaySinh,
    /// `"nam"` hoặc `"nữ"` (cung mệnh khởi khác nhau).
    pub(crate) gioi: &'static str,
}

/// Kết luận của một cách xem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Muc {
    Hop,
    Binh,
    Ky,
    ThamKhao,
}

impl Muc {
    fn ma(self) -> &'static str {
        match self {
            Self::Hop => "hop",
            Self::Binh => "binh",
            Self::Ky => "ky",
            Self::ThamKhao => "tham_khao",
        }
    }
}

fn sai(ma: &str, thong_bao: impl Into<String>) -> ApiError {
    ApiError::new(422, ma, thong_bao.into())
}

fn idx(v: i64, m: i64) -> usize {
    usize::try_from(v.rem_euclid(m)).unwrap_or(0)
}

// ------------------------------------------------------------------ lịch

fn sang_am(d: Ngay) -> Option<LunarDate> {
    let (n, t, y) = (i64::from(d.ngay), i64::from(d.thang), i64::from(d.nam));
    if y < am_lich::MIN_YEAR {
        am_lich::solar_to_lunar_pre1968(n, t, y).ok()
    } else {
        am_lich::solar_to_lunar(n, t, y).ok()
    }
}

/// Ngày dương của ngày âm: dò từ mùng 1 tháng Giêng dương lịch, vì trước 1968 thư viện lịch chỉ đổi
/// một chiều.
fn sang_duong(am: LunarDate) -> Option<Ngay> {
    let dau = Ngay {
        nam: i32::try_from(am.year).ok()?,
        thang: 1,
        ngay: 1,
    };
    // Năm âm bắt đầu sau 20/01 và dài nhất 385 ngày.
    (19..420)
        .map(|n| dau.cong(n))
        .find(|d| sang_am(*d) == Some(am))
}

fn doi_lich(s: NgaySinh) -> Result<(Ngay, LunarDate), ApiError> {
    let ngoai = || {
        sai(
            "YEAR_INVALID",
            format!("Năm sinh từ {NAM_MIN} đến {NAM_MAX}"),
        )
    };
    match s {
        NgaySinh::Duong(d) => {
            if !(NAM_MIN..=NAM_MAX).contains(&d.nam) {
                return Err(ngoai());
            }
            if !(1..=12).contains(&d.thang)
                || d.ngay == 0
                || d.ngay > so_ngay_trong_thang(d.nam, d.thang)
            {
                return Err(sai("DATE_INVALID", "Ngày này không có trong lịch"));
            }
            sang_am(d).map(|am| (d, am)).ok_or_else(ngoai)
        }
        NgaySinh::Am(am) => {
            if !(i64::from(NAM_MIN)..i64::from(NAM_MAX)).contains(&am.year) {
                return Err(ngoai());
            }
            sang_duong(am).map(|d| (d, am)).ok_or_else(|| {
                sai(
                    "DATE_INVALID",
                    "Ngày âm này không có trong lịch (kiểm lại ngày 30 hoặc tháng nhuận)",
                )
            })
        }
    }
}

/// Năm can chi tính từ Lập Xuân, khi khác năm âm lịch.
fn nam_lap_xuan_khac(d: Ngay, nam_am: i64) -> Option<i64> {
    let lx = khk_lich::terms_in_year(i128::from(d.nam))
        .ok()?
        .into_iter()
        .find(|t| i64::from(t.longitude) == LAP_XUAN)?
        .utc
        .cong_micro(7 * 3_600_000_000)
        .ngay();
    let nam = i64::from(d.nam) - i64::from(d < lx);
    (nam != nam_am).then_some(nam)
}

// ------------------------------------------------------------------ tiểu du niên

/// Tám quẻ theo số hào nhị phân (hào sơ là bit 0, dương là 1).
const QUE: [&str; 8] = ["坤", "震", "坎", "兌", "艮", "離", "巽", "乾"];
/// Thứ tự lật hào của phép 翻卦: thượng, trung, hạ, trung, thượng, trung, hạ, trung.
const LAT: [usize; 8] = [4, 2, 1, 2, 4, 2, 1, 2];

/// Tám sao tiểu du niên theo thứ tự lật: (Hán, Việt, bậc của hợp hôn, kết luận).
const SAO: [(&str, &str, &str, Muc); 8] = [
    ("生氣", "Sinh Khí", "bậc trên", Muc::Hop),
    ("天醫", "Thiên Y", "bậc trên", Muc::Hop),
    ("絕體", "Tuyệt Thể", "bậc giữa", Muc::Binh),
    ("遊魂", "Du Hồn", "bậc giữa", Muc::Binh),
    ("五鬼", "Ngũ Quỷ", "bậc dưới", Muc::Ky),
    ("福德", "Phúc Đức", "bậc trên", Muc::Hop),
    ("絕命", "Tuyệt Mệnh", "bậc dưới", Muc::Ky),
    ("歸魂", "Quy Hồn", "bậc giữa", Muc::Binh),
];

/// Sao tiểu du niên của hai cung.
fn tieu_du_nien(a: &str, b: &str) -> Option<(&'static str, &'static str, &'static str, Muc)> {
    let mut q = QUE.iter().position(|x| *x == a)?;
    let dich = QUE.iter().position(|x| *x == b)?;
    for (hao, sao) in LAT.into_iter().zip(SAO) {
        q ^= hao;
        if q == dich {
            return Some(sao);
        }
    }
    None
}

/// Cung hợp hôn của nam theo 選擇要略: thượng nguyên khởi 7, trung nguyên 1, hạ nguyên 4, đi nghịch, cung 5
/// gửi 坤. KHK theo cách kia (điểm mệnh quái trong `du-lieu/so-nguon/doi_chieu.yaml`), cách này chỉ ghi chú.
fn cung_nam_yeu_luoc(nam: i64) -> &'static str {
    const LAC_THU: [&str; 9] = ["離", "坎", "坤", "震", "巽", "坤", "乾", "兌", "艮"];
    // 1864 là Giáp Tý thượng nguyên.
    LAC_THU[idx(7 - (nam - 1864), 9)]
}

/// Ghi chú kết quả cung mệnh khi tính cung của nam theo 選擇要略.
fn ghi_yeu_luoc(a: &TinhNguoi, b: &TinhNguoi) -> Option<String> {
    let cung = |x: &TinhNguoi| x.cung_yeu_luoc.unwrap_or(&x.gua).to_owned();
    let doi: Vec<String> = [a, b]
        .into_iter()
        .filter_map(|x| {
            let g = x.cung_yeu_luoc?;
            Some(format!("{} là cung {}", x.ten, bat_trach::ten_gua(g)))
        })
        .collect();
    if doi.is_empty() {
        return None;
    }
    let ket = tieu_du_nien(&cung(a), &cung(b)).map_or("Quy Hồn", |s| s.1);
    Some(format!(
        "Tuyển Trạch Yếu Lược, sách Triều Tiên thế kỷ 15, tính cung hợp hôn của nam theo cách khác: {}, hai \
         người thành {ket}. Ở đây theo cách của Ngọc Hạp Ký và phần lớn các sách.",
        doi.join(", ")
    ))
}

// ------------------------------------------------------------------ bản mệnh tú

/// 27 tú của 宿曜經 (không có 牛).
const TU: [(&str, &str); 27] = [
    ("角", "Giác"),
    ("亢", "Cang"),
    ("氐", "Đê"),
    ("房", "Phòng"),
    ("心", "Tâm"),
    ("尾", "Vĩ"),
    ("箕", "Cơ"),
    ("斗", "Đẩu"),
    ("女", "Nữ"),
    ("虛", "Hư"),
    ("危", "Nguy"),
    ("室", "Thất"),
    ("壁", "Bích"),
    ("奎", "Khuê"),
    ("婁", "Lâu"),
    ("胃", "Vị"),
    ("昴", "Mão"),
    ("畢", "Tất"),
    ("觜", "Chủy"),
    ("參", "Sâm"),
    ("井", "Tỉnh"),
    ("鬼", "Quỷ"),
    ("柳", "Liễu"),
    ("星", "Tinh"),
    ("張", "Trương"),
    ("翼", "Dực"),
    ("軫", "Chẩn"),
];
/// Tú của ngày rằm từng tháng: tháng Giêng 翼, tháng Hai 角... tháng Chạp 星.
const TU_RAM: [i64; 12] = [25, 0, 2, 4, 6, 8, 11, 14, 16, 18, 21, 23];
/// Chín bậc của một 九 (一九, 二九, 三九 chỉ khác bậc đầu).
const BAC: [&str; 9] = [
    "", "Vinh", "Suy", "An", "Nguy", "Thành", "Hoại", "Hữu", "Thân",
];

/// Vị trí tú bản mệnh của ngày sinh âm lịch (tháng nhuận tính như tháng thường).
fn ban_menh_tu(am: LunarDate) -> usize {
    idx(TU_RAM[idx(am.month - 1, 12)] + am.day - 15, 27)
}

/// Bậc của tú `b` đếm từ tú `a`, và bậc đó có "nên kết giao" không.
fn bac_tu(a: usize, b: usize) -> (&'static str, bool) {
    let d = (b + 27 - a) % 27;
    match d {
        0 => ("Mệnh", false),
        9 => ("Nghiệp", false),
        18 => ("Thai", false),
        _ => (BAC[d % 9], matches!(d % 9, 1 | 3 | 5 | 7 | 8)),
    }
}

// ------------------------------------------------------------------ can chi

/// Quan hệ hai chi: (câu, là tốt).
fn quan_he_chi(a: usize, b: usize) -> Vec<(&'static str, bool)> {
    let mut ra = Vec::new();
    if a == b {
        if matches!(a, 4 | 6 | 9 | 11) {
            ra.push(("tự hình", false));
        }
        return ra;
    }
    if (a + b) % 12 == 1 {
        ra.push(("lục hợp", true));
    }
    if a % 4 == b % 4 {
        ra.push(("tam hợp", true));
    }
    if a.abs_diff(b) == 6 {
        ra.push(("lục xung", false));
    }
    if (a + b) % 12 == 7 {
        ra.push(("lục hại", false));
    }
    let nhom = |n: [usize; 3]| n.contains(&a) && n.contains(&b);
    if nhom([2, 5, 8]) || nhom([1, 7, 10]) || (a.min(b), a.max(b)) == (0, 3) {
        ra.push(("tương hình", false));
    }
    ra
}

// ------------------------------------------------------------------ dựng kết quả

struct TinhNguoi {
    json: Value,
    gua: String,
    gua_vi: String,
    /// Cung theo 選擇要略, chỉ có ở nam.
    cung_yeu_luoc: Option<&'static str>,
    dong: bool,
    can_chi: CanChi,
    menh: Hanh,
    tu: usize,
    ten: String,
}

fn tinh_nguoi(n: &Nguoi, mac_dinh: &str, ghi_chu: &mut Vec<Value>) -> Result<TinhNguoi, ApiError> {
    let (duong, am) = doi_lich(n.sinh)?;
    let ten = if n.ten.is_empty() {
        mac_dinh.to_owned()
    } else {
        n.ten.clone()
    };
    let cung = bat_trach::build(&json!({"year": am.year, "gender": n.gioi}))?;
    let menh_cung = &cung["menh"];
    let can_chi = CanChi::tu_vi_tri(idx(am.year - 4, 60));
    let na = nap_am(can_chi);
    let menh = Hanh::TAT_CA
        .into_iter()
        .find(|h| na["element"] == h.vi())
        .unwrap_or(Hanh::Tho);
    let tu = ban_menh_tu(am);
    let gz_vi = format!("{} {}", CAN_VI[can_chi.can], CHI_VI[can_chi.chi]);
    if let Some(khac) = nam_lap_xuan_khac(duong, am.year) {
        let g = CanChi::tu_vi_tri(idx(khac - 4, 60));
        let c = bat_trach::build(&json!({"year": khac, "gender": n.gioi}))?;
        ghi_chu.push(Value::from(format!(
            "{ten} sinh giữa Tết và Lập Xuân. Ở đây tính theo năm âm lịch ({gz_vi}). Tính từ Lập Xuân thì là \
             năm {} {}, cung {}.",
            CAN_VI[g.can],
            CHI_VI[g.chi],
            super::chuoi(&c["menh"]["vi"]),
        )));
    }
    if am.is_leap {
        ghi_chu.push(Value::from(format!(
            "{ten} sinh tháng nhuận. Tú Diệu Kinh không nói tháng nhuận, ở đây tính như tháng thường."
        )));
    }
    let gua = super::chuoi(&menh_cung["gua"]).to_owned();
    let gua_vi = super::chuoi(&menh_cung["vi"]).to_owned();
    Ok(TinhNguoi {
        json: json!({
            "ten": ten, "gioi": n.gioi,
            "duong": format!("{:02}/{:02}/{}", duong.ngay, duong.thang, duong.nam),
            "am": format!("{}/{}{}/{}", am.day, am.month, if am.is_leap { " nhuận" } else { "" }, am.year),
            "can_chi": format!("{}{}", CAN[can_chi.can], CHI[can_chi.chi]), "can_chi_vi": gz_vi,
            "nap_am": na, "cung": {"gua": gua, "vi": gua_vi, "nhom_vi": menh_cung["group_vi"]},
            "tu": {"han": TU[tu].0, "vi": TU[tu].1},
        }),
        dong: menh_cung["group"] == "dong",
        gua,
        gua_vi,
        cung_yeu_luoc: (n.gioi == "nam").then(|| cung_nam_yeu_luoc(am.year)),
        can_chi,
        menh,
        tu,
        ten,
    })
}

fn sach(han: &str, vi: &str, nguon: &str) -> Value {
    json!({"han": han, "vi": vi, "nguon": nguon})
}

fn dong_cung(a: &TinhNguoi, b: &TinhNguoi) -> Value {
    let (han, vi, bac, muc) =
        tieu_du_nien(&a.gua, &b.gua).unwrap_or(("歸魂", "Quy Hồn", "bậc giữa", Muc::Binh));
    let cung_nhom = a.dong == b.dong;
    let nhom = |x: &TinhNguoi| if x.dong { "Đông tứ" } else { "Tây tứ" };
    let nhom_cau = if cung_nhom {
        format!(
            "Hai người cùng nhóm {}, đúng lời dặn chọn người cùng nhóm.",
            nhom(a)
        )
    } else {
        format!(
            "Hai người khác nhóm ({} và {}). Cùng sách dặn nên chọn người cùng nhóm.",
            nhom(a),
            nhom(b)
        )
    };
    let dai = bat_trach::du_nien(&a.gua, &b.gua);
    let mut giai = vec![
        format!(
            "Cung {} gặp cung {} thành {vi}, sách xếp {bac}.",
            a.gua_vi, b.gua_vi
        ),
        nhom_cau,
    ];
    if muc == Muc::Ky {
        giai.push(
            "Sách cũng nói gặp bậc dưới thì xét thêm bát tự của hai người, tương xứng vẫn dùng được."
                .to_owned(),
        );
    }
    json!({
        "ma": "cung", "ten": "Cung mệnh", "ket": vi, "han": han, "muc": muc.ma(), "giai": giai,
        "phu": format!(
            "Bảng hợp hôn phổ biến ngày nay dùng sao của Bát Trạch, có trong 八宅明鏡 (Bát Trạch Minh Cảnh) quyển \
             thượng; cặp này ra {}. Hiệp Kỷ quyển 2 phân biệt \
             hai bảng: bảng dùng cho hợp hôn là tiểu du niên, tức kết quả ở trên.",
            super::chuoi(&dai["vi"])
        ),
        "sach": [
            sach(
                "大抵婚姻之事，理無十全，但得中平就是好。如遇下等婚，按八字中神煞相敵，用之無妨。",
                "Việc hôn nhân không có mười phần vẹn, được bậc giữa đã là tốt. Gặp bậc dưới thì xét thần sát \
                 trong bát tự, tương xứng thì dùng không hại.",
                "玉匣記 (Ngọc Hạp Ký), mục 男女配宮合婚法",
            ),
            sach(
                "合得生氣天醫福徳為上吉",
                "Hợp được Sinh Khí, Thiên Y, Phúc Đức là tốt nhất.",
                "欽定協紀辨方書 (Hiệp Kỷ Biện Phương Thư) quyển 36, dẫn 通書",
            ),
        ],
    })
}

fn dong_tu(a: &TinhNguoi, b: &TinhNguoi) -> Value {
    let (bac_b, tot_b) = bac_tu(a.tu, b.tu);
    let (bac_a, tot_a) = bac_tu(b.tu, a.tu);
    let (ket, muc) = match (tot_a, tot_b) {
        (true, true) => ("Hợp hai chiều", Muc::Hop),
        (false, false) => ("Không hợp", Muc::Ky),
        _ => ("Hợp một chiều", Muc::Binh),
    };
    let cau = |x: &TinhNguoi, y: &TinhNguoi, bac: &str, tot: bool| {
        format!(
            "Từ sao {} của {} đếm tới sao {} của {} là bậc {bac}, {}.",
            TU[x.tu].1,
            x.ten,
            TU[y.tu].1,
            y.ten,
            if tot {
                "nên kết giao"
            } else {
                "không nên"
            }
        )
    };
    json!({
        "ma": "tu", "ten": "Sao bản mệnh", "ket": ket, "han": "", "muc": muc.ma(),
        "giai": [cau(a, b, bac_b, tot_b), cau(b, a, bac_a, tot_a)],
        "phu": "Sách viết cho việc kết giao nói chung, không riêng hôn nhân.",
        "sach": [sach(
            "凡与人初结交者。先须看彼人命宿押我何宿。又看我命宿押彼人何宿。大抵以荣安成友亲为善。堪结交。",
            "Khi mới kết giao, xem sao của người kia rơi vào bậc nào của mình, rồi xem ngược lại. Các bậc Vinh, An, \
             Thành, Hữu, Thân là tốt, nên kết giao.",
            "宿曜經 (Tú Diệu Kinh), phẩm 三九秘宿",
        )],
    })
}

fn dong_can_chi(a: &TinhNguoi, b: &TinhNguoi) -> Value {
    let (ga, gb) = (a.can_chi, b.can_chi);
    let can_hop = ga.can.abs_diff(gb.can) == 5;
    let qh = quan_he_chi(ga.chi, gb.chi);
    let tot = can_hop || qh.iter().any(|q| q.1);
    let xau = qh.iter().any(|q| !q.1);
    let muc = match (tot, xau) {
        (true, false) => Muc::Hop,
        (false, true) => Muc::Ky,
        _ => Muc::Binh,
    };
    let mut giai = Vec::new();
    if can_hop {
        giai.push(format!(
            "Can {} hợp can {}.",
            CAN_VI[ga.can], CAN_VI[gb.can]
        ));
    }
    let (ca, cb) = (CHI_VI[ga.chi], CHI_VI[gb.chi]);
    if qh.is_empty() {
        giai.push(if ga.chi == gb.chi {
            format!("Hai người cùng tuổi {ca}, sách không xếp là hợp hay xung.")
        } else {
            format!("{ca} và {cb} không hợp, cũng không xung, hình hay hại.")
        });
    } else {
        let ten: Vec<&str> = qh.iter().map(|q| q.0).collect();
        giai.push(format!("{ca} và {cb}: {}.", ten.join(", ")));
    }
    let ket = match muc {
        Muc::Hop => "Hợp",
        Muc::Ky => "Xung khắc",
        _ if tot => "Vừa hợp vừa kỵ",
        _ => "Bình thường",
    };
    json!({
        "ma": "can_chi", "ten": "Can chi năm sinh", "ket": ket, "han": "", "muc": muc.ma(), "giai": giai,
        "phu": "Sách nói các quan hệ này giữa bốn trụ của một lá số. Đem so năm sinh hai người là tục lệ.",
        "sach": [
            sach(
                "夫合者和也，乃陰陽相和，其氣自合。",
                "Hợp là hòa: âm dương hòa nhau thì khí tự hợp.",
                "三命通會 (Tam Mệnh Thông Hội) quyển 2, 論支元六合",
            ),
            sach(
                "六害者，十二支凌战之辰也",
                "Lục hại là các chi lấn át, đánh nhau.",
                "三命通會 quyển 2, 論六害",
            ),
        ],
    })
}

fn dong_nap_am(a: &TinhNguoi, b: &TinhNguoi) -> Value {
    let (x, y) = (a.menh, b.menh);
    let ket = if x == y {
        format!("Cùng mệnh {}", x.vi())
    } else if x.sinh() == y {
        format!("{} sinh {}", x.vi(), y.vi())
    } else if y.sinh() == x {
        format!("{} sinh {}", y.vi(), x.vi())
    } else if x.khac() == y {
        format!("{} khắc {}", x.vi(), y.vi())
    } else {
        format!("{} khắc {}", y.vi(), x.vi())
    };
    json!({
        "ma": "nap_am", "ten": "Mệnh nạp âm", "ket": ket, "han": "", "muc": Muc::ThamKhao.ma(),
        "giai": [
            "Tục nay cho mệnh tương sinh là hợp, tương khắc là kỵ.",
            "Hiệp Kỷ chép một cách khác: nam lấy mệnh mình khắc làm vợ. Sách đó bác cả hai lối, vì phép gốc xét \
             theo ngày sinh, không theo nạp âm của năm.",
        ],
        "phu": "",
        "sach": [sach(
            "乃祿命之法論日干非論年納音也",
            "Phép xem mệnh xét can ngày, không xét nạp âm của năm.",
            "欽定協紀辨方書 quyển 36",
        )],
    })
}

/// Tính hợp tuổi hai người.
///
/// # Errors
///
/// `DATE_INVALID`, `YEAR_INVALID` (422) khi ngày sinh không có trong lịch hoặc ngoài 1900–2100.
pub(crate) fn build(muc_dich: MucDich, nguoi: [&Nguoi; 2]) -> Result<Value, ApiError> {
    let mut ghi_chu = Vec::new();
    let a = tinh_nguoi(nguoi[0], "Người thứ nhất", &mut ghi_chu)?;
    let b = tinh_nguoi(nguoi[1], "Người thứ hai", &mut ghi_chu)?;
    if muc_dich == MucDich::Cuoi {
        ghi_chu.extend(ghi_yeu_luoc(&a, &b).map(Value::from));
    }
    // Cung mệnh phối hôn chỉ nói chuyện cưới; làm ăn thì xem sao bản mệnh trước.
    let dong = match muc_dich {
        MucDich::Cuoi => vec![
            dong_cung(&a, &b),
            dong_can_chi(&a, &b),
            dong_tu(&a, &b),
            dong_nap_am(&a, &b),
        ],
        MucDich::LamAn => vec![dong_tu(&a, &b), dong_can_chi(&a, &b), dong_nap_am(&a, &b)],
    };
    let phan_bien = (muc_dich == MucDich::Cuoi).then(|| {
        sach(
            "夫婦之道人倫之始，書載釐降，詩咏關雎，未嘗有合婚之説也。",
            "Đạo vợ chồng là gốc của luân thường. Kinh Thư, Kinh Thi nói về hôn nhân nhưng chưa từng nói tới hợp hôn.",
            "欽定協紀辨方書 quyển 36",
        )
    });
    Ok(json!({
        "ok": true,
        "muc_dich": if muc_dich == MucDich::Cuoi { "cuoi" } else { "lam-an" },
        "nguoi": [a.json, b.json],
        "dong": dong,
        "phan_bien": phan_bien,
        "ghi_chu": ghi_chu,
    }))
}

#[cfg(test)]
mod tests {
    use khk_lich::am_lich::LunarDate;
    use khk_lich::thoi_gian::Ngay;

    use super::{
        Muc, MucDich, NgaySinh, Nguoi, TU, bac_tu, ban_menh_tu, build, cung_nam_yeu_luoc,
        quan_he_chi, sang_am, sang_duong, tieu_du_nien,
    };

    fn am(year: i64, month: i64, day: i64) -> LunarDate {
        LunarDate {
            year,
            month,
            day,
            is_leap: false,
        }
    }

    fn nguoi(nam: i32, thang: u32, ngay: u32, gioi: &'static str) -> Nguoi {
        Nguoi {
            ten: String::new(),
            sinh: NgaySinh::Duong(Ngay { nam, thang, ngay }),
            gioi,
        }
    }

    /// Bốn ví dụ in trong 玉匣記: 一四 Sinh Khí, 一八 Thiên Y, 一六 Du Hồn, 一七 Ngũ Quỷ.
    #[test]
    fn vi_du_ngoc_hap_ky() {
        for (que, sao) in [
            ("巽", "生氣"),
            ("艮", "天醫"),
            ("乾", "遊魂"),
            ("兌", "五鬼"),
        ] {
            assert_eq!(tieu_du_nien("坎", que).unwrap().0, sao, "坎 {que}");
        }
        assert_eq!(tieu_du_nien("坎", "坎").unwrap().0, "歸魂");
    }

    #[test]
    fn tieu_du_nien_hai_chieu_nhu_nhau() {
        for a in super::QUE {
            let mut da_co = Vec::new();
            for b in super::QUE {
                let s = tieu_du_nien(a, b).unwrap();
                assert_eq!(s, tieu_du_nien(b, a).unwrap(), "{a} {b}");
                da_co.push(s.0);
            }
            da_co.sort_unstable();
            da_co.dedup();
            assert_eq!(da_co.len(), 8, "{a} đủ tám sao");
        }
    }

    /// Hai ví dụ in trong 宿曜經: sinh 17 tháng Hai là 氐, mùng 5 tháng Hai là 畢.
    #[test]
    fn vi_du_tu_dieu_kinh() {
        assert_eq!(TU[ban_menh_tu(am(2000, 2, 17))].0, "氐");
        let tat = ban_menh_tu(am(2000, 2, 5));
        assert_eq!(TU[tat].0, "畢");
        // 以畢宿為第一命: 觜 Vinh, 參 Suy, 井 An, 鬼 Nguy, 柳 Thành, 星 Hoại, 張 Hữu, 翼 Thân, 軫 Nghiệp, 女 Thai.
        for (han, bac) in [
            ("觜", "Vinh"),
            ("參", "Suy"),
            ("井", "An"),
            ("鬼", "Nguy"),
            ("柳", "Thành"),
            ("星", "Hoại"),
            ("張", "Hữu"),
            ("翼", "Thân"),
            ("軫", "Nghiệp"),
            ("女", "Thai"),
            ("虛", "Vinh"),
        ] {
            let b = TU.iter().position(|t| t.0 == han).unwrap();
            assert_eq!(bac_tu(tat, b).0, bac, "{han}");
        }
    }

    #[test]
    fn chi() {
        assert_eq!(quan_he_chi(0, 1), [("lục hợp", true)]);
        assert_eq!(quan_he_chi(0, 6), [("lục xung", false)]);
        assert_eq!(quan_he_chi(0, 7), [("lục hại", false)]);
        assert_eq!(quan_he_chi(8, 0), [("tam hợp", true)]);
        assert_eq!(
            quan_he_chi(5, 8),
            [("lục hợp", true), ("tương hình", false)]
        );
        assert_eq!(quan_he_chi(3, 0), [("tương hình", false)]);
        assert_eq!(quan_he_chi(0, 2).len(), 0);
    }

    #[test]
    fn doi_lich_hai_chieu() {
        for d in [(1955, 6, 1), (1967, 12, 31), (1990, 4, 21), (2001, 6, 10)] {
            let d = Ngay {
                nam: d.0,
                thang: d.1,
                ngay: d.2,
            };
            assert_eq!(sang_duong(sang_am(d).unwrap()), Some(d));
        }
        assert_eq!(sang_duong(am(1990, 2, 31)), None);
    }

    #[test]
    fn cuoi_va_lam_an() {
        // Nam 1990 cung Khảm, nữ 1992 cung Khôn: Tuyệt Mệnh, khác nhóm.
        let (a, b) = (nguoi(1990, 5, 1, "nam"), nguoi(1992, 5, 1, "nữ"));
        let r = build(MucDich::Cuoi, [&a, &b]).unwrap();
        assert_eq!(r["nguoi"][0]["can_chi_vi"], "Canh Ngọ");
        let gua_b = r["nguoi"][1]["cung"]["gua"].as_str().unwrap();
        let s = tieu_du_nien("坎", gua_b).unwrap();
        assert_eq!(r["dong"][0]["ket"], s.1);
        assert_eq!(r["dong"].as_array().unwrap().len(), 4);
        assert!(r["phan_bien"].is_object());
        let r = build(MucDich::LamAn, [&a, &b]).unwrap();
        assert_eq!(r["dong"][0]["ma"], "tu");
        assert!(r["phan_bien"].is_null());
        assert_eq!(Muc::Ky.ma(), "ky");
    }

    /// Ba ví dụ in trong 選擇要略: nam Mậu Thìn hạ nguyên cung 9, Mậu Ngọ trung nguyên cung 1, Quý Hợi trung
    /// nguyên cung 5 gửi 坤.
    #[test]
    fn vi_du_yeu_luoc() {
        assert_eq!(cung_nam_yeu_luoc(1988), "離");
        assert_eq!(cung_nam_yeu_luoc(1978), "坎");
        assert_eq!(cung_nam_yeu_luoc(1983), "坤");
        let (a, b) = (nguoi(1988, 5, 1, "nam"), nguoi(1990, 5, 1, "nữ"));
        let r = build(MucDich::Cuoi, [&a, &b]).unwrap();
        let gc = r["ghi_chu"].as_array().unwrap();
        assert!(gc[0].as_str().unwrap().contains("thành Ngũ Quỷ"), "{gc:?}");
    }

    #[test]
    fn giua_tet_va_lap_xuan() {
        // Tết Canh Ngọ 27/01/1990, Lập Xuân 04/02/1990.
        let a = nguoi(1990, 1, 30, "nam");
        let r = build(MucDich::LamAn, [&a, &nguoi(1990, 5, 1, "nữ")]).unwrap();
        let gc = r["ghi_chu"].as_array().unwrap();
        assert_eq!(gc.len(), 1);
        assert!(gc[0].as_str().unwrap().contains("Kỷ Tỵ"), "{gc:?}");
    }

    #[test]
    fn ngay_sai() {
        let mut a = nguoi(1990, 2, 30, "nam");
        let b = nguoi(1990, 5, 1, "nữ");
        assert_eq!(
            build(MucDich::Cuoi, [&a, &b]).unwrap_err().code,
            "DATE_INVALID"
        );
        a.sinh = NgaySinh::Am(LunarDate {
            is_leap: true,
            ..am(1990, 1, 1)
        });
        assert_eq!(
            build(MucDich::Cuoi, [&a, &b]).unwrap_err().code,
            "DATE_INVALID"
        );
    }
}
