//! Xét từng ngày và tìm ngày: bản Rust của chuỗi operator mà gate `practical_source_operator_gate_p1`
//! gọi qua `search_dates_safe`: `planner_search_j3` → `planner_core_j3` → `future_date_api_d3`
//! (`action_evaluator_d3`, `date_decision_d2` gồm `balance_resolver_d2`, `adjudicator_d2`, `formal_ranker_d2`),
//! `compatibility_envelope_j2` (`personal_time_compat_j2`, `site_action_compat_j2`), `user_constraints_j3`,
//! `hour_table_j1` (bảng giờ quyển 32 đã kiểm, hoặc `hour_selector_d3`).
//!
//! Planner gọi các operator không kèm ngày âm, không kèm việc con, không kèm lớp cân bằng: mọi điều kiện
//! của việc đều thành "chưa giải" và ngày vừa nghi vừa kỵ luôn là `NO_AUTO_PICK`.

use std::collections::{BTreeMap, HashMap, HashSet};

use khk_lich::thoi_gian::{Ngay, US_PER_DAY, so_ngay};

use crate::du_lieu::du_lieu;
use crate::mui_gio::MuiGio;
use crate::than_sat::{BoiCanh, CAN, CHI, boi_canh, than_sat};
use crate::thien_van::{
    LoiLich, ORDINAL_1970, TietNam, can_chi_ngay, sang_utc, thang_tiet, tiet_nam,
};

/// Lỗi khi tìm ngày, cùng phân loại với Python.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoiChonNgay {
    /// `ValueError` (CLI báo `INVALID_INPUT`).
    GiaTri(String),
    /// Ngoại lệ không ai bắt (`KeyError` khi can chi năm sinh không phải can chi), Python sập.
    Sap(String),
}

impl From<LoiLich> for LoiChonNgay {
    fn from(e: LoiLich) -> Self {
        Self::GiaTri(e.0)
    }
}

/// Tiết (節) mở đầu tháng tiết 1..12.
pub const TIET_THANG: [&str; 12] = [
    "立春", "驚蟄", "清明", "立夏", "芒種", "小暑", "立秋", "白露", "寒露", "立冬", "大雪", "小寒",
];

/// Trạng thái nghi kỵ của việc trong ngày (`raw_state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrangThai {
    /// Có thần sát nghi, không có kỵ.
    Yi,
    /// Có kỵ, không có nghi.
    Ji,
    /// Có cả hai.
    Both,
    /// Không có cả hai.
    Neither,
    /// Việc "được làm trừ ngày kỵ" và không có kỵ.
    DefaultPermissive,
}

impl TrangThai {
    /// Tên như engine.
    pub fn ten(self) -> &'static str {
        match self {
            Self::Yi => "YI",
            Self::Ji => "JI",
            Self::Both => "BOTH",
            Self::Neither => "NEITHER",
            Self::DefaultPermissive => "DEFAULT_PERMISSIVE",
        }
    }

    /// `publication` của `TraditionalAdjudicatorD2` (không có lớp cân bằng nào được cung cấp).
    pub fn cong_bo(self) -> &'static str {
        match self {
            Self::Yi => "YI_ONLY",
            Self::DefaultPermissive => "PERMISSIVE_NO_POSITIVE_CLAIM",
            Self::Ji => "JI_ONLY",
            Self::Neither => "NO_ASSERTION",
            Self::Both => "NO_AUTO_PICK",
        }
    }

    fn bac(self) -> i64 {
        match self.cong_bo() {
            "YI_ONLY" => 4,
            "PERMISSIVE_NO_POSITIVE_CLAIM" => 2,
            "NO_ASSERTION" => 1,
            "JI_ONLY" => 0,
            _ => -3,
        }
    }
}

/// Quan hệ của can chi năm sinh một người với can chi ngày.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuanHeNguoi {
    /// Chỉ số người trong danh sách đầu vào.
    pub nguoi: usize,
    /// `天比地衝`, `天剋地衝`, `衝命`, `六合`, `三合`.
    pub quan_he: &'static str,
}

/// Giờ của ngày.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gio {
    /// Bảng giờ quyển 32 đã kiểm: (chi giờ, thần sát) theo thứ tự trong bảng.
    BangQ32(&'static [(String, Vec<String>)]),
    /// Quan hệ chi ngày với chi giờ (quyển 34), đã bỏ 時破, 時刑: (chỉ số chi giờ, quan hệ), xếp theo điểm.
    QuanHe(Vec<(usize, &'static str)>),
}

/// Kết quả xét một ngày (`TrachNhatPlannerJ3.evaluate`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NgayXet {
    /// Ngày dương.
    pub ngay: Ngay,
    /// Chỉ số can chi ngày (0 = 甲子).
    pub can_chi: usize,
    /// Tháng tiết 1..12 lúc 12:00 giờ địa phương.
    pub thang: u8,
    /// Nghi kỵ của việc.
    pub trang_thai: TrangThai,
    /// Thần sát nghi khớp.
    pub nghi: Vec<&'static str>,
    /// Thần sát kỵ khớp.
    pub ky: Vec<&'static str>,
    /// Thần sát của ngày.
    pub than_sat: Vec<&'static str>,
    /// Loại các điều kiện chưa giải của việc.
    pub chua_giai: Vec<&'static str>,
    /// Khóa xếp hạng hình thức (càng lớn càng trước).
    pub khoa: (i64, i64, i64, i64, i64),
    /// Ngày đủ điều kiện (chưa xét giờ).
    pub dat_ngay: bool,
    /// Ngày và giờ đủ điều kiện.
    pub dat_ngay_gio: bool,
    /// Lý do cần xem lại.
    pub ly_do: Vec<&'static str>,
    /// Xung với tuổi người.
    pub xung: Vec<QuanHeNguoi>,
    /// Hợp với tuổi người.
    pub hop: Vec<QuanHeNguoi>,
    /// Giờ.
    pub gio: Gio,
    /// Hợp ràng buộc của người dùng (ngày cấm, thứ trong tuần).
    pub hop_rang_buoc: bool,
}

/// Yêu cầu tìm ngày (tham số của `search_dates_safe` sau khi CLI đã chuẩn hóa).
#[derive(Debug, Clone)]
pub struct YeuCau<'a> {
    /// Ngày đầu.
    pub bat_dau: Ngay,
    /// Ngày cuối.
    pub ket_thuc: Ngay,
    /// Việc (chữ Hán, khóa của bảng nghi kỵ).
    pub viec: &'a str,
    /// Múi giờ.
    pub mui_gio: &'a MuiGio,
    /// Can chi năm sinh từng người (đúng 2 ký tự, chưa kiểm là can chi).
    pub nguoi: &'a [Vec<char>],
    /// Tọa nhà đã khai hợp lệ (`validate_site` trả `READY`).
    pub toa_hop_le: bool,
    /// Ngày bị loại (`forbidden_dates`, dạng `YYYY-MM-DD`).
    pub ngay_cam: &'a HashSet<String>,
    /// Thứ cho phép theo `date.weekday()` (0 = Thứ Hai); `None` là không giới hạn.
    pub thu_cho_phep: Option<&'a HashSet<i128>>,
    /// `require_verified_hour_table`.
    pub can_bang_gio: bool,
    /// `top_n` (cắt như Python, kể cả số âm).
    pub top_n: i128,
}

/// Kết quả tìm (`PlannerSearchJ3.search`), chỉ số trỏ vào `ngay`.
#[derive(Debug, Clone)]
pub struct KetQuaTim {
    /// Mọi ngày đã xét, theo thứ tự ngày.
    pub ngay: Vec<NgayXet>,
    /// Ngày đủ điều kiện, đã xếp và cắt theo `top_n`.
    pub dat: Vec<usize>,
    /// Có ít nhất một ngày đủ điều kiện (trước khi cắt): `status` là `OK`.
    pub co_ngay_dat: bool,
    /// Ngày cần xem lại.
    pub xem_lai: Vec<usize>,
    /// Ngày kỵ hoặc bị người dùng loại.
    pub loai: Vec<usize>,
}

const SITE_ACTIONS: [&str; 5] = ["修造動土", "興造動土", "安牀", "入宅", "移徙"];
const DE: [&str; 4] = ["天徳", "月徳", "天徳合", "月徳合"];

const fn xung(c: usize) -> usize {
    (c + 6) % 12
}

const fn luc_hop(c: usize) -> usize {
    // 子丑, 寅亥, 卯戌, 辰酉, 巳申, 午未.
    (13 - c) % 12
}

fn tam_hop(a: usize, b: usize) -> bool {
    a != b && a % 4 == b % 4
}

/// Hành của can (`E` của `personal_time_compat_j2`): 0 Mộc, 1 Hỏa, 2 Thổ, 3 Kim, 4 Thủy.
const fn hanh(can: usize) -> usize {
    can / 2
}

/// Hành mà hành `h` khắc (`OVER`): Mộc→Thổ, Thổ→Thủy, Thủy→Hỏa, Hỏa→Kim, Kim→Mộc.
const fn khac(h: usize) -> usize {
    match h {
        0 => 2,
        2 => 4,
        4 => 1,
        1 => 3,
        _ => 0,
    }
}

fn chi_so(bang: &[&str], c: char) -> Option<usize> {
    let mut buf = [0u8; 4];
    let s: &str = c.encode_utf8(&mut buf);
    bang.iter().position(|x| *x == s)
}

/// `personal_time_compat_j2.relation(benming, day)`: `None` là không có quan hệ (NEUTRAL).
fn quan_he_nguoi(
    menh: &[char],
    can: usize,
    chi: usize,
) -> Result<Option<(&'static str, bool)>, LoiChonNgay> {
    let (bs, bb) = (menh[0], menh[1]);
    let sap = || LoiChonNgay::Sap(format!("KeyError: {bb:?}"));
    let chi_menh = chi_so(&CHI, bb).ok_or_else(sap)?;
    if xung(chi_menh) == chi {
        if chi_so(&CAN, bs) == Some(can) {
            return Ok(Some(("天比地衝", true)));
        }
        let can_menh =
            chi_so(&CAN, bs).ok_or_else(|| LoiChonNgay::Sap(format!("KeyError: {bs:?}")))?;
        if khac(hanh(can)) == hanh(can_menh) {
            return Ok(Some(("天剋地衝", true)));
        }
        return Ok(Some(("衝命", true)));
    }
    if luc_hop(chi_menh) == chi {
        return Ok(Some(("六合", false)));
    }
    if tam_hop(chi_menh, chi) {
        return Ok(Some(("三合", false)));
    }
    Ok(None)
}

/// `hour_selector_d3.relation(day, hour)`: (quan hệ, điểm).
fn quan_he_gio(ngay: usize, gio: usize) -> (&'static str, i64) {
    const TU_HINH: [usize; 4] = [4, 6, 9, 11];
    const HINH: [&[usize]; 3] = [&[2, 5, 8], &[1, 10, 7], &[0, 3]];
    if xung(ngay) == gio {
        return ("時破", -4);
    }
    if (ngay == gio && TU_HINH.contains(&ngay))
        || HINH
            .iter()
            .any(|g| g.contains(&ngay) && g.contains(&gio) && ngay != gio)
    {
        return ("時刑", -2);
    }
    if luc_hop(ngay) == gio {
        return ("六合", 3);
    }
    if tam_hop(ngay, gio) {
        return ("三合", 2);
    }
    if ngay == gio {
        return ("比和", 1);
    }
    ("NEUTRAL", 0)
}

fn gio_cua_ngay(can_chi: usize) -> Gio {
    let gz = format!("{}{}", CAN[can_chi % 10], CHI[can_chi % 12]);
    if let Some(cells) = du_lieu().bang_gio.get(&gz) {
        return Gio::BangQ32(cells);
    }
    let ngay = can_chi % 12;
    let mut v: Vec<(usize, &'static str, i64)> = (0..12)
        .map(|h| {
            let (r, d) = quan_he_gio(ngay, h);
            (h, r, d)
        })
        .filter(|x| x.1 != "時破" && x.1 != "時刑")
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.2));
    Gio::QuanHe(v.into_iter().map(|(h, r, _)| (h, r)).collect())
}

fn bo_trung(v: Vec<&'static str>) -> Vec<&'static str> {
    let mut da = HashSet::with_capacity(v.len());
    v.into_iter().filter(|x| da.insert(*x)).collect()
}

/// `ActionEvaluatorD3.evaluate` không có ngày âm, không có việc con: (trạng thái, nghi, kỵ, điều kiện chưa giải).
fn xet_viec(
    viec: &str,
    fs: &HashSet<&str>,
) -> (
    TrangThai,
    Vec<&'static str>,
    Vec<&'static str>,
    Vec<&'static str>,
) {
    let Some(r) = du_lieu().viec(viec) else {
        return (TrangThai::Neither, Vec::new(), Vec::new(), Vec::new());
    };
    let loc = |v: &'static [String]| {
        bo_trung(
            v.iter()
                .filter(|x| fs.contains(x.as_str()))
                .map(String::as_str)
                .collect(),
        )
    };
    let nghi = loc(&r.yi);
    let ky = loc(&r.ji);
    let mut tt = match (nghi.is_empty(), ky.is_empty()) {
        (false, false) => TrangThai::Both,
        (false, true) => TrangThai::Yi,
        (true, false) => TrangThai::Ji,
        (true, true) => TrangThai::Neither,
    };
    if r.default_policy.as_deref() == Some("PERMISSIVE_EXCEPT_JI") && ky.is_empty() {
        tt = TrangThai::DefaultPermissive;
    }
    (
        tt,
        nghi,
        ky,
        r.conditions.iter().map(String::as_str).collect(),
    )
}

struct BoXet<'a> {
    yc: &'a YeuCau<'a>,
    tiet: HashMap<i32, TietNam>,
}

impl BoXet<'_> {
    fn xet(&mut self, ngay: Ngay) -> Result<NgayXet, LoiChonNgay> {
        let yc = self.yc;
        let so = so_ngay(ngay.nam, ngay.thang, ngay.ngay);
        // Tháng tiết lúc 12:00 giờ địa phương.
        let trua = sang_utc(so * US_PER_DAY + US_PER_DAY / 2, yc.mui_gio);
        let thang = thang_tiet(trua)?;
        let tiet = if let Some(t) = self.tiet.get(&ngay.nam) {
            *t
        } else {
            let t = tiet_nam(ngay.nam, yc.mui_gio)?;
            self.tiet.insert(ngay.nam, t);
            t
        };
        let bc: BoiCanh = boi_canh(so + ORDINAL_1970, &tiet);
        let gz = usize::try_from(can_chi_ngay(so)).expect("can chi 0..60");
        let (can, chi) = (gz % 10, gz % 12);
        let ts = than_sat(thang, can, chi, bc);

        // action_evaluator_d3.
        let fs: HashSet<&str> = ts.iter().copied().collect();
        let (trang_thai, nghi, ky, chua_giai) = xet_viec(yc.viec, &fs);

        // date_decision_d2: mọi điều kiện đều chưa giải.
        let chua = i64::try_from(chua_giai.len()).unwrap_or(i64::MAX);
        let de = DE.iter().filter(|x| fs.contains(**x)).count();
        let dem = |v: &[&str]| i64::try_from(v.iter().collect::<HashSet<_>>().len()).unwrap_or(0);
        let khoa = (
            trang_thai.bac(),
            dem(&nghi),
            i64::try_from(de).unwrap_or(0),
            -dem(&ky),
            -chua,
        );
        let tu_chon = trang_thai == TrangThai::Yi && chua == 0;

        // compatibility_envelope_j2.
        let mut xung_v = Vec::new();
        let mut hop_v = Vec::new();
        for (i, m) in yc.nguoi.iter().enumerate() {
            match quan_he_nguoi(m, can, chi)? {
                Some((r, true)) => xung_v.push(QuanHeNguoi {
                    nguoi: i,
                    quan_he: r,
                }),
                Some((r, false)) => hop_v.push(QuanHeNguoi {
                    nguoi: i,
                    quan_he: r,
                }),
                None => {}
            }
        }
        let thieu_toa = SITE_ACTIONS.contains(&yc.viec) && !yc.toa_hop_le;
        let hop_tuoi = xung_v.is_empty() && !thieu_toa;

        // user_constraints_j3.
        let iso = format!("{:04}-{:02}-{:02}", ngay.nam, ngay.thang, ngay.ngay);
        let mut ly_do_rb = Vec::new();
        if yc.ngay_cam.contains(&iso) {
            ly_do_rb.push("USER_FORBIDDEN_DATE");
        }
        if let Some(thu) = yc.thu_cho_phep {
            let wd = i128::from((so + 3).rem_euclid(7));
            if !thu.contains(&wd) {
                ly_do_rb.push("WEEKDAY_NOT_ALLOWED");
            }
        }
        let hop_rang_buoc = ly_do_rb.is_empty();

        let gio = gio_cua_ngay(gz);
        let gio_da_kiem = matches!(gio, Gio::BangQ32(_));
        let dat_ngay = tu_chon && hop_tuoi && hop_rang_buoc;
        let dat_ngay_gio = dat_ngay && (gio_da_kiem || !yc.can_bang_gio);
        let mut ly_do = Vec::new();
        if !tu_chon {
            ly_do.push("GENERIC_DATE_NOT_STRICT");
        }
        if !hop_tuoi {
            ly_do.push("PERSON_SITE_REVIEW_OR_CONFLICT");
        }
        ly_do.extend(ly_do_rb);
        if yc.can_bang_gio && !gio_da_kiem {
            ly_do.push("VERIFIED_HOUR_TABLE_REQUIRED");
        }
        Ok(NgayXet {
            ngay,
            can_chi: gz,
            thang,
            trang_thai,
            nghi,
            ky,
            than_sat: ts,
            chua_giai,
            khoa,
            dat_ngay,
            dat_ngay_gio,
            ly_do,
            xung: xung_v,
            hop: hop_v,
            gio,
            hop_rang_buoc,
        })
    }
}

/// Tìm ngày (`search_dates_safe`).
///
/// # Errors
/// [`LoiChonNgay::GiaTri`] khi lịch báo `ValueError`; [`LoiChonNgay::Sap`] khi can chi năm sinh của một
/// người không tra được ở một ngày trong khoảng (bản Python sập vì `KeyError`).
pub fn tim(yc: &YeuCau<'_>) -> Result<KetQuaTim, LoiChonNgay> {
    let dau = so_ngay(yc.bat_dau.nam, yc.bat_dau.thang, yc.bat_dau.ngay);
    let cuoi = so_ngay(yc.ket_thuc.nam, yc.ket_thuc.thang, yc.ket_thuc.ngay);
    if cuoi < dau {
        return Err(LoiChonNgay::GiaTri("end before start".into()));
    }
    if cuoi - dau > 400 {
        return Err(LoiChonNgay::GiaTri("range exceeds 400 days".into()));
    }
    let mut bx = BoXet {
        yc,
        tiet: HashMap::new(),
    };
    let mut ngay = Vec::new();
    for so in dau..=cuoi {
        ngay.push(bx.xet(khk_lich::thoi_gian::ngay_cua(so))?);
    }
    let mut dat: Vec<usize> = (0..ngay.len()).filter(|&i| ngay[i].dat_ngay_gio).collect();
    dat.sort_by(|&a, &b| ngay[b].khoa.cmp(&ngay[a].khoa));
    let co_ngay_dat = !dat.is_empty();
    let n = i128::try_from(dat.len()).unwrap_or(i128::MAX);
    let giu = if yc.top_n >= 0 {
        yc.top_n.min(n)
    } else {
        (n + yc.top_n).max(0)
    };
    dat.truncate(usize::try_from(giu).unwrap_or(0));
    let xem_lai = (0..ngay.len())
        .filter(|&i| !ngay[i].dat_ngay_gio && ngay[i].trang_thai != TrangThai::Ji)
        .collect();
    let loai = (0..ngay.len())
        .filter(|&i| ngay[i].trang_thai == TrangThai::Ji || !ngay[i].hop_rang_buoc)
        .collect();
    Ok(KetQuaTim {
        ngay,
        dat,
        co_ngay_dat,
        xem_lai,
        loai,
    })
}

/// Bảng giờ quyển 32 của các ngày đã kiểm (can chi → các ô), để CLI tra `cells.get(b, [])`.
pub fn bang_gio() -> &'static BTreeMap<String, Vec<(String, Vec<String>)>> {
    &du_lieu().bang_gio
}

#[cfg(test)]
mod tests {
    use super::{khac, luc_hop, quan_he_gio, tam_hop, xung};

    #[test]
    fn quan_he_chi() {
        assert_eq!(xung(0), 6);
        assert_eq!(luc_hop(0), 1);
        assert_eq!(luc_hop(2), 11);
        assert_eq!(luc_hop(6), 7);
        assert!(tam_hop(8, 0) && tam_hop(11, 7) && !tam_hop(0, 0));
        // Mộc khắc Thổ, Kim khắc Mộc.
        assert_eq!(khac(0), 2);
        assert_eq!(khac(3), 0);
        assert_eq!(quan_he_gio(0, 6), ("時破", -4));
        assert_eq!(quan_he_gio(0, 3), ("時刑", -2));
        assert_eq!(quan_he_gio(4, 4), ("時刑", -2));
        assert_eq!(quan_he_gio(0, 0), ("比和", 1));
    }
}
