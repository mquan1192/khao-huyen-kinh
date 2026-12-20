//! Đọc biểu mẫu Phong thủy (`POST /phan/phong-thuy`) và lập thân yêu cầu cho các phép tính, như bản cũ
//! gửi `POST /api/phong-thuy` và `POST /api/bat-trach`. Hàm thuần, không tính gì.
//!
//! Tên ô: `che_do` (`o` nhà đang ở, `chon` đang chọn nhà), `nam1`, `gioi1`, `nam2`, `gioi2` (người ở),
//! `so_can` (1–3), `can` (căn đang điền, từ 1), `nam_xem`, `thang` (0 là cả năm), và với căn thứ `i`:
//! `c{i}_kieu` (`nha` / `cc`), `c{i}_lay` (`cua` / `ban_cong`), `c{i}_huong`, `c{i}_ban_cong`, `c{i}_cua`,
//! `c{i}_bep`, `c{i}_phong`, `c{i}_xay`, `c{i}_dat`, `c{i}_noi`, `c{i}_nuoc` (lặp lại, mỗi điều một ô).

use serde_json::{Value, json};

use super::chung::CUNG;

/// Số căn tối đa khi so nhà.
pub const TOI_DA_CAN: usize = 3;
/// Số điều tối đa của một nhóm (chặn biểu mẫu quá dài).
const TOI_DA_DIEU: usize = 64;

/// Một người ở.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Nguoi {
    /// Năm sinh âm lịch, đủ 4 chữ số; `None` khi chưa điền hoặc sai.
    pub nam: Option<i64>,
    /// Nữ (khởi cung khác nam).
    pub nu: bool,
}

/// Một căn nhà.
#[derive(Debug, Clone, PartialEq)]
pub struct Can {
    /// Chung cư.
    pub chung_cu: bool,
    /// Chung cư tính theo ban công (khác: theo cửa căn hộ).
    pub theo_ban_cong: bool,
    /// Độ la bàn của cửa chính (chung cư: cửa căn hộ).
    pub huong: f64,
    /// Độ la bàn của ban công (chung cư), nếu đã đo.
    pub ban_cong: Option<f64>,
    /// Phương của cửa chính (nhà đất), bếp, phòng ngủ.
    pub cua: Option<&'static str>,
    /// Phương của bếp.
    pub bep: Option<&'static str>,
    /// Phương của phòng ngủ.
    pub phong: Option<&'static str>,
    /// Năm xây xong (1504–2400).
    pub xay: Option<i64>,
    /// Điều đã chọn ở Quanh nhà.
    pub the_dat: Vec<String>,
    /// Điều đã chọn ở Trong nhà.
    pub noi_hinh: Vec<String>,
    /// Điều đã chọn ở Sông, rạch.
    pub the_nuoc: Vec<String>,
}

impl Default for Can {
    fn default() -> Self {
        Self {
            chung_cu: false,
            theo_ban_cong: false,
            huong: 180.0,
            ban_cong: None,
            cua: None,
            bep: None,
            phong: None,
            xay: None,
            the_dat: Vec::new(),
            noi_hinh: Vec::new(),
            the_nuoc: Vec::new(),
        }
    }
}

impl Can {
    /// Hướng dùng để tính: chung cư theo ban công thì lấy ban công, còn lại lấy cửa.
    pub fn chinh(&self) -> f64 {
        match (self.chung_cu && self.theo_ban_cong, self.ban_cong) {
            (true, Some(bc)) => bc,
            _ => self.huong,
        }
    }

    /// Đang tính theo ban công.
    pub fn lay_ban_cong(&self) -> bool {
        self.chung_cu && self.theo_ban_cong && self.ban_cong.is_some()
    }

    /// Số điều đã chọn ở bước 3.
    pub fn so_dieu(&self) -> usize {
        self.the_dat.len() + self.noi_hinh.len() + self.the_nuoc.len()
    }
}

/// Biểu mẫu đã đọc.
#[derive(Debug, Clone, PartialEq)]
pub struct Vao {
    /// Đang chọn nhà (so 2–3 căn); khác: nhà đang ở.
    pub chon: bool,
    /// Người ở: chủ nhà, rồi người thứ hai nếu có ô.
    pub nguoi: Vec<Nguoi>,
    /// Các căn (ít nhất một).
    pub can: Vec<Can>,
    /// Căn đang điền (từ 0).
    pub dang: usize,
    /// Năm cần xem vận.
    pub nam_xem: Option<i64>,
    /// Tháng cần xem sao tháng (1–12), `None` là cả năm.
    pub thang: Option<i64>,
}

fn lay<'a>(f: &'a [(String, String)], k: &str) -> Option<&'a str> {
    f.iter().rev().find(|(a, _)| a == k).map(|(_, v)| v.trim())
}

fn moi<'a>(f: &'a [(String, String)], k: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    f.iter().filter(move |(a, _)| a == k).map(|(_, v)| v.trim())
}

fn so_thuc(s: &str) -> Option<f64> {
    let x: f64 = s.replace(',', ".").parse().ok()?;
    x.is_finite().then_some(x)
}

fn so_nguyen(s: &str) -> Option<i64> {
    s.parse().ok()
}

/// Độ về [0, 360).
fn chuan_do(x: f64) -> f64 {
    let d = x.rem_euclid(360.0);
    if d >= 360.0 { 0.0 } else { d }
}

fn cung(s: Option<&str>) -> Option<&'static str> {
    let s = s?;
    CUNG.iter().copied().find(|g| *g == s)
}

fn dieu(f: &[(String, String)], k: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for x in moi(f, k) {
        let hop_le = !x.is_empty()
            && x.len() <= 40
            && x.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if hop_le && !v.iter().any(|y| y == x) && v.len() < TOI_DA_DIEU {
            v.push(x.to_owned());
        }
    }
    v
}

fn doc_nguoi(f: &[(String, String)], i: usize) -> Nguoi {
    let nam = lay(f, &format!("nam{i}"))
        .filter(|s| s.len() == 4)
        .and_then(so_nguyen);
    let nu = lay(f, &format!("gioi{i}")) == Some("nu");
    Nguoi { nam, nu }
}

fn doc_can(f: &[(String, String)], i: usize) -> Can {
    let k = |t: &str| format!("c{i}_{t}");
    let chung_cu = lay(f, &k("kieu")) == Some("cc");
    let huong = lay(f, &k("huong"))
        .and_then(so_thuc)
        .map_or(180.0, chuan_do);
    let ban_cong = lay(f, &k("ban_cong"))
        .and_then(so_thuc)
        .filter(|x| (0.0..360.0).contains(x));
    // Chưa đo ban công thì vẫn tính theo cửa (như bản cũ).
    let theo_ban_cong = chung_cu && lay(f, &k("lay")) == Some("ban_cong") && ban_cong.is_some();
    Can {
        chung_cu,
        theo_ban_cong,
        huong,
        ban_cong,
        cua: if chung_cu {
            None
        } else {
            cung(lay(f, &k("cua")))
        },
        bep: cung(lay(f, &k("bep"))),
        phong: cung(lay(f, &k("phong"))),
        xay: lay(f, &k("xay"))
            .and_then(so_nguyen)
            .filter(|y| (1504..=2400).contains(y)),
        the_dat: dieu(f, &k("dat")),
        noi_hinh: dieu(f, &k("noi")),
        the_nuoc: dieu(f, &k("nuoc")),
    }
}

impl Vao {
    /// Đọc biểu mẫu; `nam_nay` là năm hiện tại (năm cần xem mặc định).
    pub fn doc(f: &[(String, String)], nam_nay: i32) -> Self {
        let chon = lay(f, "che_do") == Some("chon");
        let mut nguoi = vec![doc_nguoi(f, 1)];
        if f.iter().any(|(k, _)| k == "nam2") {
            nguoi.push(doc_nguoi(f, 2));
        }
        let so_can = if chon {
            lay(f, "so_can")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, TOI_DA_CAN)
        } else {
            1
        };
        let can: Vec<Can> = (1..=so_can).map(|i| doc_can(f, i)).collect();
        let dang = lay(f, "can")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1)
            .clamp(1, so_can)
            - 1;
        let nam_xem = match lay(f, "nam_xem") {
            Some(s) if !s.is_empty() => so_nguyen(s),
            _ => Some(i64::from(nam_nay)),
        };
        let thang = lay(f, "thang")
            .and_then(so_nguyen)
            .filter(|m| (1..=12).contains(m));
        Self {
            chon,
            nguoi,
            can,
            dang,
            nam_xem,
            thang,
        }
    }

    /// Căn đang điền.
    pub fn can_dang(&self) -> &Can {
        &self.can[self.dang.min(self.can.len() - 1)]
    }

    /// Thân `POST /api/bat-trach` của người thứ `i` (từ 0), nếu năm sinh hợp lệ.
    pub fn bat_trach(&self, i: usize) -> Option<Value> {
        let p = self.nguoi.get(i)?;
        let nam = p.nam?;
        Some(json!({"year": nam, "gender": if p.nu { "nu" } else { "nam" }}))
    }

    /// Thân `ngu_hanh` của cung chủ nhà.
    pub fn ngu_hanh(gua: &str) -> Value {
        json!({"action": "ngu_hanh", "cung": gua})
    }

    /// Thân `toa_huong` của căn đang điền.
    pub fn toa_huong(&self) -> Value {
        json!({"action": "toa_huong", "huong": self.can_dang().chinh()})
    }

    /// Thân `van` của năm cần xem.
    pub fn van(&self) -> Option<Value> {
        self.nam_xem.map(|y| json!({"action": "van", "nam": y}))
    }

    /// Thân `phi_tinh` của căn đang điền (cần năm xây); `van_xem` là kết quả `van` của năm cần xem,
    /// chỉ khi tính được (bản cũ chỉ gửi `nam_xem` khi đó).
    pub fn phi_tinh(&self, van_xem: Option<&Value>) -> Option<Value> {
        let c = self.can_dang();
        let xay = c.xay?;
        let mut p = json!({"action": "phi_tinh", "huong": c.chinh(), "nam": xay});
        if van_xem.is_some()
            && let Some(y) = self.nam_xem
        {
            p["nam_xem"] = Value::from(y);
            if let Some(m) = self.thang {
                p["thang_xem"] = Value::from(m);
            }
        }
        Some(p)
    }

    /// Các căn cần xét ở bước 5: nhà đang ở chỉ một căn.
    pub fn cac_can(&self) -> &[Can] {
        if self.chon { &self.can } else { &self.can[..1] }
    }

    /// Thân `xem_nha` của một căn; `nguoi` là cung mệnh của những người đã có năm sinh.
    pub fn xem_nha(c: &Can, nguoi: &[String]) -> Value {
        let mut p = json!({"action": "xem_nha", "nguoi": nguoi, "huong": c.huong,
                           "the_dat": c.the_dat, "noi_hinh": c.noi_hinh});
        for (k, v) in [("cua", c.cua), ("bep", c.bep), ("phong", c.phong)] {
            if let Some(g) = v {
                p[k] = Value::from(g);
            }
        }
        if c.chung_cu
            && let Some(bc) = c.ban_cong
        {
            p["ban_cong"] = Value::from(bc);
            p["lay"] = Value::from(if c.theo_ban_cong { "ban_cong" } else { "cua" });
        }
        if !c.the_nuoc.is_empty() {
            p["the_nuoc"] = json!(c.the_nuoc);
        }
        p
    }
}

/// Biểu mẫu Thước Lỗ Ban (`POST /phan/phong-thuy-thuoc`): `don` (`cm` / `tac`), `so`, `tho`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Thuoc {
    /// Đo bằng cm, kèm độ dài một thước thợ (cm).
    Cm {
        /// Số đo.
        so: f64,
        /// Một thước thợ dài bao nhiêu cm (20–40).
        tho: f64,
    },
    /// Đo bằng tấc thước thợ.
    Tac(f64),
    /// Chưa có số đo.
    ThieuSo,
    /// Đo bằng cm mà chưa có độ dài thước thợ.
    ThieuTho,
}

impl Thuoc {
    /// Đọc biểu mẫu.
    pub fn doc(f: &[(String, String)]) -> Self {
        let so = lay(f, "so").and_then(so_thuc).filter(|x| *x > 0.0);
        let Some(so) = so else {
            return Self::ThieuSo;
        };
        if lay(f, "don") == Some("tac") {
            return Self::Tac(so);
        }
        match lay(f, "tho")
            .and_then(so_thuc)
            .filter(|t| (20.0..=40.0).contains(t))
        {
            Some(tho) => Self::Cm { so, tho },
            None => Self::ThieuTho,
        }
    }

    /// Thân `thuoc_lo_ban`, nếu đủ số.
    pub fn yeu_cau(self) -> Option<Value> {
        match self {
            Self::Cm { so, tho } => {
                Some(json!({"action": "thuoc_lo_ban", "cm": so, "thuoc_tho_cm": tho}))
            }
            Self::Tac(t) => Some(json!({"action": "thuoc_lo_ban", "tac": t})),
            Self::ThieuSo | Self::ThieuTho => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Thuoc, Vao};

    fn bm(cap: &[(&str, &str)]) -> Vec<(String, String)> {
        cap.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn doc_mac_dinh() {
        let v = Vao::doc(&[], 2026);
        assert!(!v.chon);
        assert_eq!(v.nguoi.len(), 1);
        assert_eq!(v.nguoi[0].nam, None);
        assert_eq!(v.can.len(), 1);
        assert!((v.can[0].huong - 180.0).abs() < f64::EPSILON);
        assert_eq!(v.nam_xem, Some(2026));
        assert_eq!(
            v.toa_huong(),
            json!({"action": "toa_huong", "huong": 180.0})
        );
        assert_eq!(v.phi_tinh(Some(&Value::Null)), None);
    }

    #[test]
    fn doc_hai_can() {
        let f = bm(&[
            ("che_do", "chon"),
            ("nam1", "1990"),
            ("gioi1", "nam"),
            ("nam2", "199"),
            ("gioi2", "nu"),
            ("so_can", "2"),
            ("can", "2"),
            ("c1_huong", "-3"),
            ("c1_cua", "離"),
            ("c1_dat", "thanh_long"),
            ("c1_dat", "thanh_long"),
            ("c1_dat", "<script>"),
            ("c2_kieu", "cc"),
            ("c2_lay", "ban_cong"),
            ("c2_huong", "90"),
            ("c2_ban_cong", "270,5"),
            ("c2_cua", "離"),
            ("c2_xay", "2015"),
            ("thang", "3"),
        ]);
        let v = Vao::doc(&f, 2026);
        assert_eq!(v.nguoi.len(), 2);
        assert_eq!(v.nguoi[1].nam, None);
        assert_eq!(v.bat_trach(0), Some(json!({"year": 1990, "gender": "nam"})));
        assert_eq!(v.can.len(), 2);
        assert_eq!(v.dang, 1);
        assert!((v.can[0].huong - 357.0).abs() < 1e-9);
        assert_eq!(v.can[0].the_dat, vec!["thanh_long".to_owned()]);
        let c = &v.can[1];
        assert!(c.lay_ban_cong());
        assert_eq!(c.cua, None);
        assert!((c.chinh() - 270.5).abs() < 1e-9);
        assert_eq!(
            v.phi_tinh(Some(&Value::Null)),
            Some(
                json!({"action": "phi_tinh", "huong": 270.5, "nam": 2015, "nam_xem": 2026, "thang_xem": 3})
            )
        );
        let p = Vao::xem_nha(c, &["坎".to_owned()]);
        assert_eq!(p["lay"], "ban_cong");
        assert_eq!(p["ban_cong"], 270.5);
        assert!(p.get("the_nuoc").is_none());
        // Nhà đang ở: chỉ một căn dù biểu mẫu có ô của căn khác.
        let mut f2 = f;
        f2[0].1 = "o".to_owned();
        assert_eq!(Vao::doc(&f2, 2026).cac_can().len(), 1);
    }

    #[test]
    fn thuoc() {
        assert_eq!(Thuoc::doc(&bm(&[("so", "")])), Thuoc::ThieuSo);
        assert_eq!(
            Thuoc::doc(&bm(&[("so", "81"), ("don", "cm")])),
            Thuoc::ThieuTho
        );
        assert_eq!(
            Thuoc::doc(&bm(&[("so", "81"), ("tho", "28,5")])).yeu_cau(),
            Some(json!({"action": "thuoc_lo_ban", "cm": 81.0, "thuoc_tho_cm": 28.5}))
        );
        assert_eq!(
            Thuoc::doc(&bm(&[("so", "5.2"), ("don", "tac")])),
            Thuoc::Tac(5.2)
        );
    }
}
