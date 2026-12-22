//! Văn khấn KHK: điền sẵn bài khấn (ngày âm, can chi, Hành khiển) và liệt kê các lễ.
//!
//! Bản Rust của `knowledge/tools/van_khan.py`. Ngày âm lịch lấy từ [`khk_lich::am_lich`]
//! (bản Rust của `vn_lunar.py`, UTC+7); lễ theo tiết khí lấy từ bảng tiết khí của `khk-lich`.

use khk_lich::am_lich::{self, LunarDate};
use khk_lich::thoi_gian::{Ngay, US_PER_SEC, ngay_cua, so_ngay};
use serde_json::{Map, Value, json};

use crate::Loi;
use crate::py::repr_str;

/// Mã schema của bài đã điền.
pub const SCHEMA: &str = "KHK_VAN_KHAN_V1";
/// Các nhóm lễ, theo thứ tự hiện trên web.
pub const NHOM: [(&str, &str); 4] = [
    ("tet", "Tết, lễ trong năm"),
    ("vong_doi", "Giỗ, vòng đời"),
    ("thuong_ky", "Mùng 1, rằm"),
    ("nha_dat", "Nhà đất, làm ăn"),
];
/// Chỗ trống người dùng tự điền.
pub const FIELDS: [(&str, &str); 5] = [
    ("tin_chu", "tên người khấn"),
    ("dia_chi", "nơi ở"),
    ("ho", "họ của gia tiên"),
    ("nguoi_mat", "người được cúng"),
    ("ten_be", "tên bé"),
];
const BLANK: &str = "……";
const STEMS_VI: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];
const CHI_VI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];
const THANG_VI: [&str; 12] = [
    "Giêng",
    "Hai",
    "Ba",
    "Tư",
    "Năm",
    "Sáu",
    "Bảy",
    "Tám",
    "Chín",
    "Mười",
    "Mười một",
    "Chạp",
];
const MAX_FIELD: usize = 120;

/// Cách xử lý chỗ trống của người dùng (`{tin_chu}`, `{dia_chi}`…).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoTrong {
    /// Giữ nguyên `{tin_chu}` để trình duyệt tự điền (`keep_user=True`); tên không gửi lên máy chủ.
    GiuNguyen,
    /// Điền giá trị người dùng đưa, thiếu thì để `……` và ghi vào `con_trong`.
    Dien,
}

/// Có đọc câu "Nam mô…" (`[phat]`) hay không.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phat {
    /// Giữ các câu `[phat]`.
    Co,
    /// Bỏ các câu `[phat]`.
    Khong,
}

fn idx(v: i64, m: i64) -> usize {
    usize::try_from(v.rem_euclid(m)).expect("phần dư không âm")
}

fn du_lieu() -> &'static Value {
    crate::du_lieu::van_khan()
}

fn all_bai() -> &'static [Value] {
    du_lieu()["bai"].as_array().map_or(&[], Vec::as_slice)
}

/// `load_bai()[id]`: lễ cuối cùng có mã này (dict của Python ghi đè theo thứ tự tệp).
fn bai_theo_id(id: &str) -> Option<&'static Value> {
    all_bai().iter().rfind(|b| b["id"] == id)
}

fn nguon(id: &str) -> &'static Value {
    du_lieu()["nguon"]["nguon"]
        .as_array()
        .and_then(|a| a.iter().rfind(|n| n["id"] == id))
        .unwrap_or(&Value::Null)
}

/// Can chi năm âm lịch, chữ Việt (`Bính Ngọ`).
pub fn year_ganzhi(lunar_year: i64) -> String {
    format!(
        "{} {}",
        STEMS_VI[idx(lunar_year - 4, 10)],
        CHI_VI[idx(lunar_year - 4, 12)]
    )
}

/// Can chi ngày theo số ngày Julius: 1/1/2000 là ngày Mậu Ngọ.
pub fn day_ganzhi(d: Ngay) -> String {
    let jd = d.jdn();
    format!("{} {}", STEMS_VI[idx(jd + 9, 10)], CHI_VI[idx(jd + 1, 12)])
}

fn thang_vi(lt: LunarDate) -> String {
    let mut s = THANG_VI[idx(lt.month - 1, 12)].to_string();
    if lt.is_leap {
        s.push_str(" nhuận");
    }
    s
}

/// `lunar_of`: âm lịch của ngày dương `d`.
///
/// # Errors
/// `DATE_OUT_OF_RANGE` ngoài 1968–2100.
pub fn lunar_of(d: Ngay) -> Result<LunarDate, Loi> {
    am_lich::solar_to_lunar(i64::from(d.ngay), i64::from(d.thang), i64::from(d.nam))
        .map_err(|e| Loi::ma("DATE_OUT_OF_RANGE", e.to_string()))
}

/// `solar_of`: ngày dương của ngày âm; lỗi của `vn_lunar` không được bản Python bắt.
fn solar_of(year: i64, month: i64, day: i64) -> Result<Ngay, Loi> {
    let (dd, mm, yy) = am_lich::lunar_to_solar(LunarDate {
        year,
        month,
        day,
        is_leap: false,
    })
    .map_err(|e| Loi::sap(e.to_string()))?;
    let (Ok(nam), Ok(thang), Ok(ngay)) = (i32::try_from(yy), u32::try_from(mm), u32::try_from(dd))
    else {
        return Err(Loi::sap("ngày dương ngoài phạm vi"));
    };
    Ok(Ngay { nam, thang, ngay })
}

fn cong(d: Ngay, n: i64) -> Ngay {
    ngay_cua(so_ngay(d.nam, d.thang, d.ngay) + n)
}

fn last_day_of_lunar_year(lunar_year: i64) -> Result<Ngay, Loi> {
    Ok(cong(solar_of(lunar_year + 1, 1, 1)?, -1))
}

fn hanh_khien_of(lunar_year: i64) -> &'static Value {
    &du_lieu()["hanh_khien"]["nam"][CHI_VI[idx(lunar_year - 4, 12)]]
}

fn so(v: &Value) -> i64 {
    v.as_i64().unwrap_or_default()
}

/// `suggest_date`: ngày gợi ý gần nhất từ hôm nay (kể cả hôm nay) cho lễ có ngày cố định.
fn suggest_date(bai: &Value, today: Ngay) -> Result<Ngay, Loi> {
    let ngay = &bai["ngay"];
    let kind = ngay["kieu"].as_str().unwrap_or_default();
    let lt = lunar_of(today)?;
    if kind == "am_co_dinh" {
        let (m, dday) = (so(&ngay["thang"]), so(&ngay["ngay"]));
        for y in [lt.year, lt.year + 1] {
            let cand = if m == 12 && dday == 30 {
                last_day_of_lunar_year(y)?
            } else {
                solar_of(y, m, dday)?
            };
            if cand >= today {
                return Ok(cand);
            }
        }
    }
    if kind == "giao_thua" {
        for y in [lt.year, lt.year + 1] {
            let cand = last_day_of_lunar_year(y)?;
            if cand >= today {
                return Ok(cand);
            }
        }
    }
    if kind == "tiet_khi" {
        let lon = ngay["kinh_do"].as_i64();
        for y in [today.nam, today.nam + 1] {
            let terms =
                khk_lich::terms_in_year(i128::from(y)).map_err(|e| Loi::sap(e.to_string()))?;
            for t in terms {
                let cand = t.utc.cong_micro(7 * 3600 * US_PER_SEC).ngay();
                if lon == Some(i64::from(t.longitude)) && cand >= today {
                    return Ok(cand);
                }
            }
        }
    }
    if kind == "hang_thang" {
        let ds: Vec<i64> = ngay["ngay"]
            .as_array()
            .map_or_default(|a| a.iter().filter_map(Value::as_i64).collect());
        for n in 0..32 {
            let d = cong(today, n);
            if ds.contains(&lunar_of(d)?.day) {
                return Ok(d);
            }
        }
    }
    Ok(today)
}

/// `auto_fields`: chỗ trống máy tự điền (ngày âm, can chi; giao thừa thêm năm cũ, năm mới).
fn auto_fields(bai: &Value, d: Ngay) -> Result<Vec<(&'static str, String)>, Loi> {
    let lt = lunar_of(d)?;
    let mut out = vec![
        ("ngay_am", lt.day.to_string()),
        ("thang_am", thang_vi(lt)),
        ("nam_am", year_ganzhi(lt.year)),
        ("ngay_can_chi", day_ganzhi(d)),
    ];
    if bai["ngay"]["kieu"] == "giao_thua" {
        let old = if lt.month == 12 { lt.year } else { lt.year - 1 };
        let (cu, moi) = (hanh_khien_of(old), hanh_khien_of(old + 1));
        let t = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
        out.extend([
            ("nam_cu", year_ganzhi(old)),
            ("nam_moi", year_ganzhi(old + 1)),
            ("hk_cu", t(cu, "hanh_khien")),
            ("hb_cu", t(cu, "hanh_binh")),
            ("pq_cu", t(cu, "phan_quan")),
            ("hk_moi", t(moi, "hanh_khien")),
            ("hb_moi", t(moi, "hanh_binh")),
            ("pq_moi", t(moi, "phan_quan")),
        ]);
    }
    Ok(out)
}

/// `_clean`: chuẩn hóa một chỗ trống người dùng nhập.
fn clean(v: Option<&Value>, key: &str) -> Result<String, Loi> {
    let Some(v) = v.filter(|v| !v.is_null()) else {
        return Ok(String::new());
    };
    let s = v
        .as_str()
        .ok_or_else(|| Loi::ma("FIELD_INVALID", format!("{key} phải là chuỗi")))?;
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > MAX_FIELD {
        return Err(Loi::ma(
            "FIELD_TOO_LONG",
            format!("{key} dài quá {MAX_FIELD} ký tự"),
        ));
    }
    Ok(s)
}

/// Thay các `{tên}` (chữ thường và `_`) trong `raw` như `PLACEHOLDER.sub` của Python.
fn thay(raw: &str, mut rep: impl FnMut(&str, &str) -> String) -> String {
    let c: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] == '{' {
            let mut j = i + 1;
            while j < c.len() && (c[j].is_ascii_lowercase() || c[j] == '_') {
                j += 1;
            }
            if j > i + 1 && j < c.len() && c[j] == '}' {
                let k: String = c[i + 1..j].iter().collect();
                let all: String = c[i..=j].iter().collect();
                out.push_str(&rep(&k, &all));
                i = j + 1;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn field_vi(k: &str) -> &'static str {
    FIELDS.iter().find(|x| x.0 == k).map_or("", |x| x.1)
}

/// `fill`: điền bài khấn `bai_id` cho ngày `ngay` (không có thì ngày gợi ý gần nhất từ `today`).
///
/// # Errors
/// `BAI_UNKNOWN`, `FIELD_UNKNOWN`, `FIELD_INVALID`, `FIELD_TOO_LONG`, `DATE_OUT_OF_RANGE`; lỗi
/// đổi lịch mà bản Python không bắt là [`Loi::Sap`].
pub fn fill(
    bai_id: &str,
    ngay: Option<Ngay>,
    fields: &Map<String, Value>,
    phat: Phat,
    today: Ngay,
    cho_trong: ChoTrong,
) -> Result<Value, Loi> {
    let bai = bai_theo_id(bai_id)
        .ok_or_else(|| Loi::ma("BAI_UNKNOWN", format!("không có lễ {}", repr_str(bai_id))))?;
    let mut unknown: Vec<&str> = fields
        .keys()
        .map(String::as_str)
        .filter(|k| FIELDS.iter().all(|f| f.0 != *k))
        .collect();
    if !unknown.is_empty() {
        unknown.sort_unstable();
        return Err(Loi::ma(
            "FIELD_UNKNOWN",
            format!("trường không dùng: {}", unknown.join(", ")),
        ));
    }
    let user: Vec<(&str, String)> = FIELDS
        .iter()
        .map(|(k, _)| Ok((*k, clean(fields.get(*k), k)?)))
        .collect::<Result<_, Loi>>()?;
    let d = match ngay {
        Some(d) => d,
        None => suggest_date(bai, today)?,
    };
    let vals = auto_fields(bai, d)?;
    let mut missing: Vec<String> = Vec::new();
    let mut da_dung: Vec<String> = Vec::new();
    let mut sections = Vec::new();
    for bk in bai["bai_khan"].as_array().map_or(&[][..], Vec::as_slice) {
        let mut lines = Vec::new();
        let loi = bk["loi"].as_str().unwrap_or_default();
        for raw in loi.trim_end_matches('\n').split('\n') {
            let raw = if let Some(r) = raw.strip_prefix("[phat]") {
                if phat == Phat::Khong {
                    continue;
                }
                r
            } else {
                raw
            };
            lines.push(thay(raw, |k, all| {
                if let Some((_, v)) = vals.iter().find(|x| x.0 == k) {
                    return v.clone();
                }
                if !da_dung.iter().any(|x| x == k) {
                    da_dung.push(k.to_string());
                }
                if cho_trong == ChoTrong::GiuNguyen {
                    return all.to_string();
                }
                if let Some((_, v)) = user.iter().find(|x| x.0 == k).filter(|x| !x.1.is_empty()) {
                    return v.clone();
                }
                if !missing.iter().any(|x| x == k) {
                    missing.push(k.to_string());
                }
                BLANK.to_string()
            }));
        }
        sections.push(
            json!({"id": bk["id"], "ten": bk["ten"], "noi_khan": bk.get("noi_khan"), "loi": lines}),
        );
    }
    let lt = lunar_of(d)?;
    let can_chi = vals
        .iter()
        .find(|x| x.0 == "ngay_can_chi")
        .map(|x| x.1.clone());
    let hoac = |k: &str, mac_dinh: Value| bai.get(k).cloned().unwrap_or(mac_dinh);
    let nguon_ds: Vec<Value> = bai["nguon"]
        .as_array()
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .map(|n| {
            let x = nguon(n.as_str().unwrap_or_default());
            json!({"id": n, "ten": x["ten"], "url": x.get("url"), "loai": x["loai"]})
        })
        .collect();
    let ds = |v: &[String]| -> Vec<Value> {
        v.iter()
            .map(|k| json!({"key": k, "vi": field_vi(k)}))
            .collect()
    };
    Ok(json!({
        "ok": true, "schema": SCHEMA, "id": bai["id"], "ten": bai["ten"], "nhom": bai["nhom"],
        "ngay": {"duong": format!("{:04}-{:02}-{:02}", d.nam, d.thang, d.ngay),
                 "am": {"day": lt.day, "month": lt.month, "is_leap": lt.is_leap, "year": lt.year, "year_vi": year_ganzhi(lt.year)},
                 "can_chi_ngay": can_chi, "tu_chon": ngay.is_some()},
        "khi_cung": bai["khi_cung"], "y_nghia": bai.get("y_nghia"),
        "sam_le": bai["sam_le"], "trinh_tu": bai["trinh_tu"], "bai_khan": sections,
        "con_trong": ds(&missing), "truong": ds(&da_dung),
        "ghi_chu": hoac("ghi_chu", json!([])), "di_ban": hoac("di_ban", json!([])),
        "nguon": nguon_ds,
        "boundaries": {"rule_type": "FOLK_CUSTOM", "predictive_claim": false, "personal_data_stored": false,
                       "note": "Bản phổ thông đã đối chiếu, lấy lối miền Nam làm gốc. Nhà có lệ riêng thì theo lệ nhà."}
    }))
}

/// `listing`: các lễ theo thứ tự nhóm rồi `thu_tu`, kèm câu đầu của `khi_cung`.
pub fn listing() -> Vec<Value> {
    let mut rows: Vec<&Value> = Vec::new();
    // `load_bai()` là dict theo mã: mã trùng thì lễ sau thay lễ trước nhưng giữ chỗ cũ.
    for b in all_bai() {
        if let Some(i) = rows.iter().position(|x| x["id"] == b["id"]) {
            rows[i] = b;
        } else {
            rows.push(b);
        }
    }
    let khoa = |b: &Value| {
        (
            NHOM.iter()
                .position(|x| b["nhom"] == x.0)
                .unwrap_or(usize::MAX),
            b.get("thu_tu").map_or(99, |v| v.as_i64().unwrap_or(99)),
            b["id"].as_str().unwrap_or_default().to_string(),
        )
    };
    rows.sort_by_key(|b| khoa(b));
    rows.iter()
        .map(|b| {
            let kc = b["khi_cung"].as_str().unwrap_or_default();
            let dau = kc.split(". ").next().unwrap_or_default().trim_end_matches('.');
            let nhom = b["nhom"].as_str().unwrap_or_default();
            json!({"id": b["id"], "ten": b["ten"], "nhom": b["nhom"],
                   "nhom_vi": NHOM.iter().find(|x| x.0 == nhom).map(|x| x.1), "khi": format!("{dau}.")})
        })
        .collect()
}

/// Các kiểu ngày định sẵn của lễ.
const CO_NGAY: [&str; 4] = ["am_co_dinh", "giao_thua", "tiet_khi", "hang_thang"];

/// Các lễ có ngày định sẵn (âm lịch cố định, giao thừa, theo tiết khí, mùng 1 và rằm) rơi trong
/// `so_ngay` ngày kể từ `today` (kể cả hôm nay), xếp theo ngày rồi theo thứ tự của [`listing`].
/// Lễ tự chọn ngày (cưới, động thổ, giỗ...) không có ở đây. Dùng cho mục "Sắp tới" của giao diện.
///
/// Mỗi dòng: `{"id", "ten", "nhom", "duong": "YYYY-MM-DD", "am": {"day", "month", "is_leap",
/// "year", "year_vi"}}`.
///
/// # Errors
/// `DATE_OUT_OF_RANGE` khi `today` ngoài 1968–2100; lỗi đổi lịch như [`fill`].
pub fn sap_toi(today: Ngay, so_ngay: i64) -> Result<Vec<Value>, Loi> {
    let het = cong(today, so_ngay);
    let mut out: Vec<(Ngay, usize, Value)> = Vec::new();
    for (i, row) in listing().iter().enumerate() {
        let Some(bai) = row["id"].as_str().and_then(bai_theo_id) else {
            continue;
        };
        if !CO_NGAY.contains(&bai["ngay"]["kieu"].as_str().unwrap_or_default()) {
            continue;
        }
        // Lễ hằng tháng (mùng 1, rằm) có thể rơi nhiều lần trong khoảng: tìm tiếp từ hôm sau.
        let mut tu = today;
        while tu < het {
            let d = suggest_date(bai, tu)?;
            if d < tu || d >= het {
                break;
            }
            let lt = lunar_of(d)?;
            out.push((
                d,
                i,
                json!({"id": bai["id"], "ten": bai["ten"], "nhom": bai["nhom"],
                       "duong": format!("{:04}-{:02}-{:02}", d.nam, d.thang, d.ngay),
                       "am": {"day": lt.day, "month": lt.month, "is_leap": lt.is_leap, "year": lt.year,
                              "year_vi": year_ganzhi(lt.year)}}),
            ));
            if bai["ngay"]["kieu"] != "hang_thang" {
                break;
            }
            tu = cong(d, 1);
        }
    }
    out.sort_by_key(|(d, i, _)| (*d, *i));
    Ok(out.into_iter().map(|(_, _, v)| v).collect())
}

/// Mọi ngày của lễ `bai_id` trong `[tu, het)`; rỗng khi lễ không có ngày định sẵn (cưới, giỗ...).
///
/// # Errors
/// `BAI_UNKNOWN`; `DATE_OUT_OF_RANGE` khi khoảng vượt 1968–2100; lỗi đổi lịch như [`fill`].
pub(crate) fn cac_ngay(bai_id: &str, tu: Ngay, het: Ngay) -> Result<Vec<Ngay>, Loi> {
    let bai = bai_theo_id(bai_id)
        .ok_or_else(|| Loi::ma("BAI_UNKNOWN", format!("không có lễ {}", repr_str(bai_id))))?;
    let mut ra = Vec::new();
    if !CO_NGAY.contains(&bai["ngay"]["kieu"].as_str().unwrap_or_default()) {
        return Ok(ra);
    }
    let mut tu = tu;
    while tu < het {
        let d = suggest_date(bai, tu)?;
        if d < tu || d >= het {
            break;
        }
        ra.push(d);
        tu = cong(d, 1);
    }
    Ok(ra)
}

/// Tên của lễ (rỗng khi không có).
pub(crate) fn ten_bai(bai_id: &str) -> &'static str {
    bai_theo_id(bai_id)
        .and_then(|b| b["ten"].as_str())
        .unwrap_or_default()
}

/// `date.fromisoformat(s)` của Python 3.13 cho chuỗi 10 ký tự (`YYYY-MM-DD`, `YYYYMMDD…`,
/// `YYYY-Www-D`, `YYYYWwwD…`); `None` khi Python báo `ValueError`.
pub fn fromisoformat(s: &str) -> Option<Ngay> {
    let b = s.as_bytes();
    if b.len() != 10 {
        return None;
    }
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let digits = |p: &mut usize, n: usize| -> Option<u32> {
        let mut v = 0;
        for _ in 0..n {
            let c = at(*p);
            if !c.is_ascii_digit() {
                return None;
            }
            v = v * 10 + u32::from(c - b'0');
            *p += 1;
        }
        Some(v)
    };
    let mut p = 0;
    let year = digits(&mut p, 4)?;
    let sep = at(p) == b'-';
    if sep {
        p += 1;
    }
    if at(p) == b'W' {
        p += 1;
        let week = digits(&mut p, 2)?;
        let mut day = 1;
        if p < b.len() {
            if sep {
                if at(p) != b'-' {
                    return None;
                }
                p += 1;
            }
            day = digits(&mut p, 1)?;
        }
        return iso_to_ymd(year, week, day);
    }
    let month = digits(&mut p, 2)?;
    if sep {
        if at(p) != b'-' {
            return None;
        }
        p += 1;
    }
    let day = digits(&mut p, 2)?;
    let nam = i32::try_from(year).ok()?;
    let ok = (1..=9999).contains(&nam)
        && (1..=12).contains(&month)
        && day >= 1
        && day <= khk_lich::thoi_gian::so_ngay_trong_thang(nam, month);
    ok.then_some(Ngay {
        nam,
        thang: month,
        ngay: day,
    })
}

/// `iso_to_ymd` của `CPython` rồi kiểm năm 1..=9999 như `date(...)`.
fn iso_to_ymd(year: u32, week: u32, day: u32) -> Option<Ngay> {
    let nam = i32::try_from(year).ok()?;
    if !(1..=9999).contains(&nam) {
        return None;
    }
    let ord = |y: i32| so_ngay(y, 1, 1) + 719_163;
    if week == 0 || week >= 53 {
        let first_weekday = (ord(nam) + 6).rem_euclid(7);
        let nhuan = (nam % 4 == 0 && nam % 100 != 0) || nam % 400 == 0;
        if !(week == 53 && (first_weekday == 3 || (first_weekday == 2 && nhuan))) {
            return None;
        }
    }
    if !(1..=7).contains(&day) {
        return None;
    }
    let first_day = ord(nam);
    let first_weekday = (first_day + 6).rem_euclid(7);
    let mut monday = first_day - first_weekday;
    if first_weekday > 3 {
        monday += 7;
    }
    let d = ngay_cua(monday + (i64::from(week) - 1) * 7 + i64::from(day) - 1 - 719_163);
    (1..=9999).contains(&d.nam).then_some(d)
}

#[cfg(test)]
mod tests {
    use khk_lich::thoi_gian::Ngay;
    use serde_json::Map;

    use super::{ChoTrong, Phat, day_ganzhi, fill, fromisoformat, listing, sap_toi};

    fn ngay(nam: i32, thang: u32, ngay: u32) -> Ngay {
        Ngay { nam, thang, ngay }
    }

    #[test]
    fn le_sap_toi() {
        // 19/12/2026 là 11/11 âm: rằm tháng 11 ngày 23/12, mùng 1 tháng Chạp ngày 8/1/2027.
        let ds = sap_toi(ngay(2026, 12, 19), 60).unwrap();
        let cap: Vec<(&str, &str)> = ds
            .iter()
            .map(|v| (v["id"].as_str().unwrap(), v["duong"].as_str().unwrap()))
            .collect();
        assert_eq!(cap[0], ("mung_mot_ram", "2026-12-23"));
        assert_eq!(ds[0]["am"]["day"], 15);
        assert!(cap.contains(&("ong_tao", "2027-01-30")));
        assert!(cap.contains(&("mung_mot_ram", "2027-01-08")));
        assert!(cap.windows(2).all(|w| w[0].1 <= w[1].1));
        assert!(cap.iter().all(|(id, _)| *id != "cuoi_hoi"));
        assert_eq!(sap_toi(ngay(2026, 12, 19), 0).unwrap().len(), 0);
    }

    #[test]
    fn can_chi_ngay_moc() {
        assert_eq!(day_ganzhi(ngay(2000, 1, 1)), "Mậu Ngọ");
    }

    #[test]
    fn doc_ngay_iso() {
        assert_eq!(fromisoformat("2027-02-05"), Some(ngay(2027, 2, 5)));
        assert_eq!(fromisoformat("2027-W01-1"), Some(ngay(2027, 1, 4)));
        assert_eq!(fromisoformat("2026-W53-1"), Some(ngay(2026, 12, 28)));
        assert_eq!(fromisoformat("20270205xx"), Some(ngay(2027, 2, 5)));
        assert_eq!(fromisoformat("2027-W53-1"), None);
        assert_eq!(fromisoformat("2027-02-30"), None);
        assert_eq!(fromisoformat("9999-W52-7"), None);
    }

    #[test]
    fn giao_thua_dien_hanh_khien() {
        let r = fill(
            "giao_thua",
            Some(ngay(2027, 2, 5)),
            &Map::new(),
            Phat::Co,
            ngay(2026, 12, 19),
            ChoTrong::GiuNguyen,
        )
        .expect("lễ có sẵn");
        assert_eq!(r["ngay"]["duong"], "2027-02-05");
        assert!(r["truong"].as_array().is_some_and(|t| !t.is_empty()));
        assert_eq!(listing().len(), 20);
    }
}
