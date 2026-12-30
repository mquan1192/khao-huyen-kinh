//! Biểu mẫu ngày giờ sinh của trang Lá số: đọc, kiểm, dựng dữ liệu gửi cho Tử Vi, Bát Tự, Sổ vận mệnh
//! đúng như `submitLaSo` của `app-laso.js`.

use serde_json::{Map, Value, json};

use crate::html::Html;

/// Năm nhỏ nhất, lớn nhất của ô năm sinh và ô năm xem (như bản cũ và máy chủ).
pub const NAM_MIN: i32 = 1900;
/// Năm lớn nhất.
pub const NAM_MAX: i32 = 2100;

/// Cách tính ngày khi sinh 23:00–23:59.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TyMuon {
    /// Tính sang ngày hôm sau.
    NgaySau,
    /// Giữ ngày cũ.
    NgayCu,
}

/// Lời báo khi để trống giờ sinh ở trang cho chọn "Không rõ giờ sinh".
pub(super) const THIEU_GIO: &str = "Gõ giờ sinh, hoặc chọn “Không rõ giờ sinh”.";

impl TyMuon {
    fn ma(self) -> &'static str {
        match self {
            Self::NgaySau => "next_day",
            Self::NgayCu => "same_day",
        }
    }
}

/// Dữ liệu đã kiểm của biểu mẫu.
#[derive(Debug, Clone, PartialEq)]
pub struct Nhap {
    /// Ngày sinh theo âm lịch.
    pub am_lich: bool,
    /// Ngày.
    pub ngay: u32,
    /// Tháng.
    pub thang: u32,
    /// Năm.
    pub nam: i32,
    /// Tháng nhuận (chỉ khi âm lịch).
    pub nhuan: bool,
    /// Giờ sinh `HH:MM`.
    pub gio: String,
    /// Nữ.
    pub nu: bool,
    /// Cách tính ngày khi sinh 23:00–23:59 (chỉ khi giờ là 23).
    pub ty_muon: Option<TyMuon>,
    /// Năm xem.
    pub nam_xem: i32,
    /// Múi giờ (giờ lệch so với UTC), bội của 0,5.
    pub mui_gio: f64,
}

fn lay<'a>(f: &'a [(String, String)], ten: &str) -> &'a str {
    f.iter()
        .find(|(k, _)| k == ten)
        .map_or("", |(_, v)| v.trim())
}

fn ngay_trong_thang(nam: i32, thang: u32) -> u32 {
    match thang {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (nam % 4 == 0 && nam % 100 != 0) || nam % 400 == 0 => 29,
        _ => 28,
    }
}

impl Nhap {
    /// Đọc biểu mẫu (`cal`, `d`, `m`, `y`, `leap`, `t`, `g`, `late`, `qy`, `utc`); `nam_nay` là năm xem
    /// mặc định.
    ///
    /// # Errors
    ///
    /// Lời báo tiếng Việt cho người nhập khi một ô chưa đúng.
    pub fn doc(bm: &[(String, String)], nam_nay: i32) -> Result<Self, String> {
        let am_lich = lay(bm, "cal") == "lunar";
        let (o_ngay, o_thang, o_nam) = (lay(bm, "d"), lay(bm, "m"), lay(bm, "y"));
        let so = |s: &str, n: usize| {
            (!s.is_empty() && s.len() <= n && s.bytes().all(|b| b.is_ascii_digit()))
                .then(|| s.parse::<u32>().ok())
                .flatten()
        };
        let (Some(ngay), Some(thang), Some(nam)) = (so(o_ngay, 2), so(o_thang, 2), so(o_nam, 4))
        else {
            return Err("Gõ đủ ngày, tháng và năm sinh (năm 4 số).".to_owned());
        };
        let nam = i32::try_from(nam).unwrap_or_default();
        if o_nam.len() != 4 || !(NAM_MIN..=NAM_MAX).contains(&nam) {
            return Err(format!("Năm sinh từ {NAM_MIN} đến {NAM_MAX}."));
        }
        let toi_da = if am_lich {
            30
        } else {
            ngay_trong_thang(nam, thang)
        };
        if !(1..=12).contains(&thang) || ngay == 0 || ngay > toi_da {
            return Err("Ngày này không có trong lịch.".to_owned());
        }
        let o_gio = lay(bm, "t");
        let gio_phut = o_gio
            .get(..5)
            .filter(|g| g.as_bytes().get(2) == Some(&b':'))
            .and_then(|g| Some((g[..2].parse::<u32>().ok()?, g[3..].parse::<u32>().ok()?)));
        let Some((gio, phut)) = gio_phut.filter(|(g, p)| *g < 24 && *p < 60) else {
            return Err("Gõ giờ sinh (giờ:phút).".to_owned());
        };
        let ty_muon = if gio == 23 {
            match lay(bm, "late") {
                "next_day" => Some(TyMuon::NgaySau),
                "same_day" => Some(TyMuon::NgayCu),
                _ => {
                    return Err(
                        "Sinh từ 23:00 tới 23:59: chọn cách tính ngày ở ô \"Sinh 23:00–23:59 thì\"."
                            .to_owned(),
                    );
                }
            }
        } else {
            None
        };
        let nam_xem = match lay(bm, "qy") {
            "" => nam_nay,
            chu => chu
                .parse::<i32>()
                .ok()
                .filter(|n| (NAM_MIN..=NAM_MAX).contains(n))
                .ok_or_else(|| format!("Năm xem phải từ {NAM_MIN} đến {NAM_MAX}."))?,
        };
        let mui_gio = match lay(bm, "utc") {
            "" => 7.0,
            chu => chu
                .parse::<f64>()
                .ok()
                .filter(|x| (-12.0..=14.0).contains(x) && (x * 2.0).fract() == 0.0)
                .ok_or_else(|| "Múi giờ phải từ -12 đến +14 (Việt Nam là 7).".to_owned())?,
        };
        Ok(Self {
            am_lich,
            ngay,
            thang,
            nam,
            nhuan: am_lich && !lay(bm, "leap").is_empty(),
            gio: format!("{gio:02}:{phut:02}"),
            nu: lay(bm, "g") == "nữ",
            ty_muon,
            nam_xem,
            mui_gio,
        })
    }

    fn mui_gio_json(&self) -> Value {
        if self.mui_gio.fract() == 0.0 {
            // Bội nguyên trong -12…14: đổi kiểu không mất số.
            #[expect(clippy::cast_possible_truncation, reason = "đã kiểm trong -12…14")]
            let n = self.mui_gio as i64;
            json!(n)
        } else {
            json!(self.mui_gio)
        }
    }

    fn gioi(&self) -> &'static str {
        if self.nu { "nữ" } else { "nam" }
    }

    /// Ngày giờ sinh như người nhập (`YYYY-MM-DD HH:MM`, theo loại lịch đã chọn).
    pub fn ngay_gio(&self) -> String {
        format!(
            "{}-{:02}-{:02} {}",
            self.nam, self.thang, self.ngay, self.gio
        )
    }

    /// Dữ liệu cho `POST /api/tu-vi` (cũng là `input` của `POST /api/xuat-md`).
    pub fn tu_vi(&self) -> Value {
        let mut o = Map::new();
        o.insert("gender".into(), json!(self.gioi()));
        o.insert("query_year".into(), json!(self.nam_xem));
        o.insert("utc_offset".into(), self.mui_gio_json());
        if let Some(t) = self.ty_muon {
            o.insert("late_zi_rule".into(), json!(t.ma()));
        }
        o.insert(
            "calendar_type".into(),
            json!(if self.am_lich { "lunar" } else { "solar" }),
        );
        o.insert("birth_time".into(), json!(self.ngay_gio()));
        o.insert("is_leap_month".into(), json!(self.am_lich && self.nhuan));
        o.insert("secondary_aux_profiles".into(), json!(true));
        o.insert("vn_stars".into(), json!(true));
        Value::Object(o)
    }

    /// Dữ liệu cho `POST /api/bat-tu`: `ngay_duong` là ngày sinh thật theo dương lịch (`YYYY-MM-DD`,
    /// trước khi tính sang ngày hôm sau), cùng giờ sinh và cách tính giờ Tý muộn như người nhập; Bát Tự
    /// tự áp quy tắc giờ Tý muộn, như `/api/bat-tu` với cùng ngày giờ sinh.
    pub fn bat_tu(&self, ngay_duong: &str) -> Value {
        let mut o = Map::new();
        o.insert("sex".into(), json!(self.gioi()));
        o.insert("query_year".into(), json!(self.nam_xem));
        o.insert("utc_offset".into(), self.mui_gio_json());
        o.insert(
            "birth_time".into(),
            json!(format!("{ngay_duong} {}", self.gio)),
        );
        if let Some(t) = self.ty_muon {
            o.insert("late_zi_rule".into(), json!(t.ma()));
        }
        Value::Object(o)
    }

    /// Dữ liệu cho `POST /api/van-menh?format=md`.
    pub fn van_menh(&self) -> Value {
        let mut v = self.tu_vi();
        if let Value::Object(o) = &mut v {
            o.insert("label".into(), json!("Lá số"));
        }
        v
    }

    /// Dòng tóm tắt: `21/04/1990 âm, nhuận`, giờ, giới tính.
    pub fn tom_tat(&self) -> [String; 3] {
        let am = match (self.am_lich, self.nhuan) {
            (false, _) => "",
            (true, false) => " âm",
            (true, true) => " âm, nhuận",
        };
        [
            format!("{:02}/{:02}/{}{am}", self.ngay, self.thang, self.nam),
            self.gio.clone(),
            if self.nu { "Nữ" } else { "Nam" }.to_owned(),
        ]
    }

    /// (năm, tháng, ngày) như người nhập, theo loại lịch đã chọn.
    pub fn ngay_sinh(&self) -> (i32, u32, u32) {
        (self.nam, self.thang, self.ngay)
    }

    /// Các ô của biểu mẫu, dạng chữ, để lưu và mở lại; không có năm xem.
    pub fn luu(&self) -> Map<String, Value> {
        let mut o = Map::new();
        let mut dat = |k: &str, v: &str| {
            o.insert(k.to_owned(), json!(v));
        };
        dat("cal", if self.am_lich { "lunar" } else { "solar" });
        dat("d", &self.ngay.to_string());
        dat("m", &self.thang.to_string());
        dat("y", &self.nam.to_string());
        if self.nhuan {
            dat("leap", "1");
        }
        dat("t", &self.gio);
        dat("g", self.gioi());
        if let Some(t) = self.ty_muon {
            dat("late", t.ma());
        }
        dat("utc", &self.mui_gio_json().to_string());
        o
    }

    /// Các ô ẩn mang lại đúng dữ liệu này (biểu mẫu của Sổ vận mệnh).
    pub fn o_an(&self, h: &mut Html) {
        let mut o = |ten: &'static str, gt: &str| {
            h.the_rong("input", &[("type", "hidden"), ("name", ten), ("value", gt)]);
        };
        o("cal", if self.am_lich { "lunar" } else { "solar" });
        o("d", &self.ngay.to_string());
        o("m", &self.thang.to_string());
        o("y", &self.nam.to_string());
        if self.nhuan {
            o("leap", "1");
        }
        o("t", &self.gio);
        o("g", self.gioi());
        if let Some(t) = self.ty_muon {
            o("late", t.ma());
        }
        o("qy", &self.nam_xem.to_string());
        o("utc", &self.mui_gio_json().to_string());
    }
}

/// Dữ liệu đã kiểm khi người nhập chọn "Không rõ giờ sinh" (ô `kg`). Kiểu riêng để không thể đưa nhầm
/// vào Tử Vi, Sổ vận mệnh hay Thử mù, là những chỗ phải có giờ.
#[derive(Debug, Clone, PartialEq)]
pub struct NhapNgay(Nhap);

impl NhapNgay {
    /// Người nhập đã chọn "Không rõ giờ sinh".
    pub fn da_chon(bm: &[(String, String)]) -> bool {
        !lay(bm, "kg").is_empty()
    }

    /// Đọc biểu mẫu như [`Nhap::doc`], bỏ qua các ô giờ (`t`, `late`).
    ///
    /// # Errors
    ///
    /// Lời báo tiếng Việt cho người nhập khi một ô chưa đúng.
    pub fn doc(bm: &[(String, String)], nam_nay: i32) -> Result<Self, String> {
        let mut f: Vec<(String, String)> = bm
            .iter()
            .filter(|(k, _)| k != "t" && k != "late")
            .cloned()
            .collect();
        // Giờ này chỉ để qua bước kiểm; `bat_tu` luôn nhận giờ từ nơi gọi.
        f.push(("t".to_owned(), "00:00".to_owned()));
        Nhap::doc(&f, nam_nay).map(Self)
    }

    /// (năm, tháng, ngày) như người nhập.
    pub fn ngay(&self) -> (i32, u32, u32) {
        (self.0.nam, self.0.thang, self.0.ngay)
    }

    /// Ngày nhập theo âm lịch.
    pub fn am_lich(&self) -> bool {
        self.0.am_lich
    }

    /// Tháng nhuận (chỉ khi âm lịch).
    pub fn nhuan(&self) -> bool {
        self.0.nhuan
    }

    /// Dữ liệu cho `POST /api/bat-tu` với một giờ thử trong ngày; từ 23 giờ thì giữ ngày cũ.
    pub fn bat_tu(&self, ngay_duong: &str, gio: &str) -> Value {
        let mut n = self.0.clone();
        gio.clone_into(&mut n.gio);
        n.ty_muon = gio.starts_with("23").then_some(TyMuon::NgayCu);
        n.bat_tu(ngay_duong)
    }

    /// Như [`Nhap::luu`], với `kg` thay cho giờ sinh.
    pub fn luu(&self) -> Map<String, Value> {
        let mut o = self.0.luu();
        o.remove("t");
        o.insert("kg".to_owned(), json!("1"));
        o
    }

    /// Ngày sinh và giới tính để in.
    pub fn tom_tat(&self) -> [String; 2] {
        let [ngay, _, gioi] = self.0.tom_tat();
        [ngay, gioi]
    }
}

#[cfg(test)]
mod tests {
    use super::{Nhap, NhapNgay, TyMuon};

    fn bm(cap: &[(&str, &str)]) -> Vec<(String, String)> {
        cap.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn doc_va_dung_du_lieu() {
        let n = Nhap::doc(
            &bm(&[
                ("cal", "solar"),
                ("d", "21"),
                ("m", "4"),
                ("y", "1990"),
                ("t", "14:00"),
                ("g", "nam"),
                ("qy", ""),
                ("utc", "7"),
            ]),
            2026,
        )
        .expect("đúng");
        assert_eq!(n.nam_xem, 2026);
        assert_eq!(
            n.tu_vi().to_string(),
            r#"{"birth_time":"1990-04-21 14:00","calendar_type":"solar","gender":"nam","is_leap_month":false,"query_year":2026,"secondary_aux_profiles":true,"utc_offset":7,"vn_stars":true}"#
        );
        assert_eq!(
            n.bat_tu("1990-04-21").to_string(),
            r#"{"birth_time":"1990-04-21 14:00","query_year":2026,"sex":"nam","utc_offset":7}"#
        );
        assert_eq!(
            n.tom_tat(),
            [
                "21/04/1990".to_owned(),
                "14:00".to_owned(),
                "Nam".to_owned()
            ]
        );
        let mut h = crate::Html::new();
        n.o_an(&mut h);
        let lai = h.xong();
        assert!(
            lai.contains("name=\"d\" value=\"21\"") && lai.contains("name=\"utc\" value=\"7\"")
        );
    }

    #[test]
    fn am_lich_gio_ty_muon() {
        let f = bm(&[
            ("cal", "lunar"),
            ("d", "30"),
            ("m", "2"),
            ("y", "1990"),
            ("leap", "on"),
            ("t", "23:15"),
            ("g", "nữ"),
            ("late", "next_day"),
            ("qy", "2030"),
            ("utc", "5.5"),
        ]);
        let n = Nhap::doc(&f, 2026).expect("đúng");
        assert!(n.nhuan && n.nu && n.am_lich);
        assert_eq!(n.ty_muon, Some(TyMuon::NgaySau));
        let v = n.tu_vi();
        assert_eq!(v["late_zi_rule"], "next_day");
        assert_eq!(v["utc_offset"], 5.5);
        assert_eq!(v["is_leap_month"], true);
        assert_eq!(n.van_menh()["label"], "Lá số");
        assert_eq!(n.tom_tat()[0], "30/02/1990 âm, nhuận");
    }

    #[test]
    fn bao_loi_khi_sai() {
        let co = |cap: &[(&str, &str)]| {
            let mut f = bm(&[("d", "1"), ("m", "1"), ("y", "1990"), ("t", "08:00")]);
            for (k, v) in cap {
                f.retain(|(a, _)| a != k);
                f.push(((*k).to_owned(), (*v).to_owned()));
            }
            Nhap::doc(&f, 2026)
        };
        assert!(co(&[]).is_ok());
        assert!(co(&[("d", "")]).is_err());
        assert!(co(&[("d", "31"), ("m", "2")]).is_err());
        assert!(co(&[("d", "29"), ("m", "2"), ("y", "2000")]).is_ok());
        assert!(co(&[("d", "29"), ("m", "2"), ("y", "1900")]).is_err());
        assert!(co(&[("y", "1899")]).is_err());
        assert!(co(&[("t", "")]).is_err());
        assert!(co(&[("t", "24:00")]).is_err());
        assert!(co(&[("t", "23:00")]).is_err());
        assert!(co(&[("t", "23:00"), ("late", "same_day")]).is_ok());
        assert!(co(&[("qy", "3000")]).is_err());
        assert!(co(&[("utc", "15")]).is_err());
        assert!(co(&[("utc", "7.3")]).is_err());
        assert!(co(&[("utc", "-0")]).is_ok());
    }

    #[test]
    fn khong_ro_gio() {
        let f = bm(&[("d", "21"), ("m", "4"), ("y", "1990"), ("kg", "1")]);
        assert!(NhapNgay::da_chon(&f));
        assert!(Nhap::doc(&f, 2026).is_err());
        let n = NhapNgay::doc(&f, 2026).expect("đúng");
        assert_eq!(n.tom_tat(), ["21/04/1990".to_owned(), "Nam".to_owned()]);
        let v = n.bat_tu("1990-04-21", "23:59");
        assert_eq!(v["birth_time"], "1990-04-21 23:59");
        assert_eq!(v["late_zi_rule"], "same_day");
        assert!(n.bat_tu("1990-04-21", "02:00")["late_zi_rule"].is_null());
        assert!(NhapNgay::doc(&bm(&[("d", "31"), ("m", "2"), ("y", "1990")]), 2026).is_err());
    }
}
