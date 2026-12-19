//! `khk trach-nhat`: cùng hợp đồng với `skills/khk-trach-nhat/scripts/trach_nhat_cli.py`.
//!
//! Bản Python tự gói mọi lỗi (kể cả JSON hỏng, gốc không phải object) thành
//! `{"ok": false, "schema", "error", "ask_user"}`; `ValueError` thoát khỏi `build()` thành `INVALID_INPUT`.
//! Ngoài `--input`, lệnh nhận `--format text` (bản chữ, giống từng byte bản Python) và `--list-actions`.

use std::collections::{BTreeSet, HashSet};
use std::fmt::Write as _;
use std::io;
use std::path::Path;

use khk_lich::am_lich;
use khk_lich::thoi_gian::{Ngay, so_ngay};
use khk_trach_nhat::chon_ngay::TIET_THANG;
use khk_trach_nhat::than_sat::{CAN, CHI};
use khk_trach_nhat::{
    ENGINE_PROFILE, Gio, KetQuaTim, LoiChonNgay, LoiMuiGio, MuiGio, NgayXet, QuanHeNguoi,
    TrangThai, YeuCau, tim,
};
use serde_json::{Map, Value, json};

use crate::dich_chung::{LoiDich, chay_tho, dung, int_py, str_py, strip_py};

const SCHEMA: &str = "KHK_TRACH_NHAT_CLI_V1";

/// Danh sách việc của 協紀辨方書 卷11 用事 và tên tiếng Việt, theo đúng thứ tự `ACTION_VI` của
/// `trach_nhat_cli.py` (`--list-actions` in theo thứ tự này).
const ACTION_VI: [(&str, &str); 93] = [
    ("祭祀", "Cúng tế"),
    ("祈福", "Cầu phúc"),
    ("求嗣", "Cầu con"),
    ("上冊進表章", "Dâng sách, tấu biểu"),
    ("上冊受封", "Nhận sắc phong"),
    ("上表章", "Dâng biểu"),
    ("頒詔", "Ban chiếu"),
    ("覃恩", "Ban ân"),
    ("肆赦", "Đại xá"),
    ("施恩封拜", "Ban ân phong chức"),
    ("襲爵受封", "Tập tước, nhận phong"),
    ("詔命公卿", "Hạ chiếu cho công khanh"),
    ("招賢", "Chiêu hiền"),
    ("舉正直", "Cử người chính trực"),
    ("施恩惠", "Ban ơn huệ"),
    ("恤孤惸", "Cứu giúp cô quả"),
    ("宣政事", "Tuyên chính sự"),
    ("布政事", "Ban bố chính sự"),
    ("行惠愛", "Làm việc thiện"),
    ("雪寃枉", "Giải oan"),
    ("緩刑獄", "Hoãn hình ngục"),
    ("慶賜", "Ban thưởng mừng"),
    ("賞賀", "Thưởng, chúc mừng"),
    ("宴會", "Yến tiệc"),
    ("會親友", "Gặp họ hàng bạn bè"),
    ("入學", "Nhập học"),
    ("冠帶", "Lễ đội mũ (trưởng thành)"),
    ("行幸", "Vua đi tuần"),
    ("遣使", "Sai sứ"),
    ("出行", "Xuất hành"),
    ("安撫邊境", "Vỗ yên biên giới"),
    ("選將訓兵", "Chọn tướng luyện binh"),
    ("出師", "Xuất quân"),
    ("上官赴任", "Nhậm chức, đi nhận việc"),
    ("上官", "Nhậm chức"),
    ("臨政親民", "Lâm chính, gần dân"),
    ("結婚姻", "Kết hôn nhân (định ước)"),
    ("納采問名", "Nạp thái, vấn danh (dạm hỏi)"),
    ("嫁娶", "Cưới gả"),
    ("進人口", "Nhận người vào nhà"),
    ("般移", "Dọn chuyển"),
    ("移徙", "Chuyển nhà"),
    ("遠迴", "Đi xa trở về"),
    ("安牀", "Kê giường"),
    ("解除", "Giải trừ, tẩy uế"),
    ("沐浴", "Tắm gội"),
    ("整容剃頭", "Sửa dung nhan, cạo đầu"),
    ("剃頭", "Cạo đầu, cắt tóc"),
    ("整手足甲", "Cắt móng tay chân"),
    ("求醫療病", "Tìm thầy chữa bệnh"),
    ("療病", "Chữa bệnh"),
    ("療目", "Chữa mắt"),
    ("針刺", "Châm cứu"),
    ("裁製", "Cắt may"),
    ("裁衣", "Cắt áo"),
    ("營建宮室", "Xây cung thất"),
    ("修宮室", "Sửa cung thất"),
    ("繕城郭", "Sửa thành quách"),
    ("築隄防", "Đắp đê"),
    ("興造動土", "Khởi công, động thổ"),
    ("修造動土", "Sửa chữa, động thổ"),
    ("豎柱上梁", "Dựng cột, gác đòn dông"),
    ("修倉庫", "Sửa kho"),
    ("鼓鑄", "Đúc kim loại"),
    ("苫蓋", "Lợp mái"),
    ("經絡", "Dệt, se tơ"),
    ("醞釀", "Ủ rượu, lên men"),
    ("開市", "Khai trương"),
    ("立券", "Lập khế ước"),
    ("交易", "Giao dịch, mua bán"),
    ("納財", "Thu tiền, nhập của"),
    ("開倉庫", "Mở kho"),
    ("出貨財", "Xuất hàng, xuất của"),
    ("修置産室", "Sửa phòng sinh"),
    ("開渠穿井", "Đào mương, đào giếng"),
    ("安碓磑", "Đặt cối giã, cối xay"),
    ("補垣", "Vá tường"),
    ("補垣塞穴", "Vá tường, lấp hang"),
    ("掃舍宇", "Quét dọn nhà cửa"),
    ("修飾垣墻", "Sửa sang tường rào"),
    ("平治道塗", "Sửa đường"),
    ("破屋壊垣", "Phá nhà, dỡ tường"),
    ("伐木", "Chặt cây"),
    ("捕捉", "Bắt bớ"),
    ("畋獵", "Săn bắn"),
    ("取魚", "Đánh cá"),
    ("乘船渡水", "Đi thuyền qua sông"),
    ("栽種", "Trồng trọt"),
    ("牧養", "Chăn nuôi"),
    ("納畜", "Mua gia súc"),
    ("破土", "Phá thổ (đào huyệt)"),
    ("安葬", "An táng"),
    ("啓攢", "Cải táng, bốc mộ"),
];

const WINDOWS: [&str; 12] = [
    "23:00-00:59",
    "01:00-02:59",
    "03:00-04:59",
    "05:00-06:59",
    "07:00-08:59",
    "09:00-10:59",
    "11:00-12:59",
    "13:00-14:59",
    "15:00-16:59",
    "17:00-18:59",
    "19:00-20:59",
    "21:00-22:59",
];

const HOI_VIEC: &[&str] = &[
    "Anh/chị cần chọn ngày cho việc gì? (vd cưới gả, chuyển nhà, khai trương, động thổ, an táng, xuất hành)",
];
const HOI_NGAY: &[&str] = &["Anh/chị muốn chọn ngày trong khoảng nào (từ ngày … đến ngày …)?"];
const HOI_NGUOI: &[&str] = &[
    "Người này sinh năm can chi nào (vd Canh Ngọ 庚午)? Nếu chỉ biết ngày sinh, em lập Bát Tự để lấy.",
];

fn decision_vi(d: &str) -> &'static str {
    match d {
        "STRICT_DATE_HOUR" => "đủ điều kiện (cả ngày lẫn giờ)",
        "STRICT_DATE" => "ngày đủ điều kiện, giờ cần xem lại",
        "REVIEW" => "cần xem lại",
        _ => "kỵ",
    }
}

fn reason_vi(r: &str) -> &str {
    match r {
        "GENERIC_DATE_NOT_STRICT" => "ngày chưa đủ điều kiện theo sách",
        "PERSON_SITE_REVIEW_OR_CONFLICT" => {
            "ngày xung với tuổi người làm việc, hoặc chưa khai hướng lưng nhà"
        }
        "USER_FORBIDDEN_DATE" => "anh/chị đã loại ngày này",
        "WEEKDAY_NOT_ALLOWED" => "không phải thứ trong tuần anh/chị chọn",
        "VERIFIED_HOUR_TABLE_REQUIRED" => "ngày này chưa có bảng giờ (quyển 32) đã kiểm",
        x => x,
    }
}

fn sap(m: &str) -> LoiDich {
    LoiDich::Sap(m.into())
}

/// `_resolve_action`: tên chữ Hán, hoặc tên tiếng Việt không phân biệt hoa thường.
fn viec(raw: &Map<String, Value>) -> Result<&'static str, LoiDich> {
    let v = raw.get("action");
    let s = if dung(v) {
        str_py(v.unwrap_or(&Value::Null))
    } else {
        String::new()
    };
    let a = strip_py(&s);
    if let Some((k, _)) = ACTION_VI.iter().find(|(k, _)| *k == a) {
        return Ok(k);
    }
    let thuong = a.to_lowercase();
    let trung: Vec<&'static str> = ACTION_VI
        .iter()
        .filter(|(_, vi)| !a.is_empty() && vi.to_lowercase() == thuong)
        .map(|(k, _)| *k)
        .collect();
    if let [k] = trung.as_slice() {
        return Ok(k);
    }
    Err(LoiDich::dich(
        if a.is_empty() {
            "ACTION_REQUIRED"
        } else {
            "ACTION_UNKNOWN"
        },
        "action phải là một mục trong 協紀辨方書 卷11 用事 (xem --list-actions)",
        HOI_VIEC,
    ))
}

/// `parse_digits`: `so_chu_so` chữ số ASCII bắt đầu ở `tu`.
fn so2(bytes: &[u8], tu: usize, so_chu_so: usize) -> Option<i32> {
    let mut gia_tri = 0;
    for vi_tri in tu..tu + so_chu_so {
        let c = *bytes.get(vi_tri)?;
        if !c.is_ascii_digit() {
            return None;
        }
        gia_tri = gia_tri * 10 + i32::from(c - b'0');
    }
    Some(gia_tri)
}

/// `date.fromisoformat` của Python 3.13 (`parse_isoformat_date` bản C): `YYYY-MM-DD`, `YYYYMMDD`,
/// tuần ISO `YYYY-Www[-D]`, `YYYYWww[D]`; độ dài UTF-8 phải là 7, 8 hoặc 10.
fn fromisoformat(s: &str) -> Option<Ngay> {
    let b = s.as_bytes();
    if !matches!(b.len(), 7 | 8 | 10) {
        return None;
    }
    let nam = so2(b, 0, 4)?;
    let mut p = 4;
    let gach = b.get(p) == Some(&b'-');
    if gach {
        p += 1;
    }
    if b.get(p) == Some(&b'W') {
        p += 1;
        let tuan = so2(b, p, 2)?;
        p += 2;
        let thu = if p < b.len() {
            if gach {
                if b.get(p) != Some(&b'-') {
                    return None;
                }
                p += 1;
            }
            so2(b, p, 1)?
        } else {
            1
        };
        return tuan_iso(nam, tuan, thu);
    }
    let thang = so2(b, p, 2)?;
    p += 2;
    if gach {
        if b.get(p) != Some(&b'-') {
            return None;
        }
        p += 1;
    }
    let ngay = so2(b, p, 2)?;
    let thang = u32::try_from(thang).ok()?;
    let ngay = u32::try_from(ngay).ok()?;
    if nam < 1
        || !(1..=12).contains(&thang)
        || ngay < 1
        || ngay > khk_lich::thoi_gian::so_ngay_trong_thang(nam, thang)
    {
        return None;
    }
    Some(Ngay { nam, thang, ngay })
}

/// `iso_to_ymd` của `CPython`.
fn tuan_iso(nam: i32, tuan: i32, thu: i32) -> Option<Ngay> {
    if !(1..=9999).contains(&nam) {
        return None;
    }
    let mot_thang_mot = so_ngay(nam, 1, 1);
    // Thứ của 1/1: 0 = Thứ Hai (`(ordinal + 6) % 7`).
    let thu_dau = (mot_thang_mot + 3).rem_euclid(7);
    if !(1..53).contains(&tuan) {
        let nhuan = (nam % 4 == 0 && nam % 100 != 0) || nam % 400 == 0;
        if !(tuan == 53 && (thu_dau == 3 || (thu_dau == 2 && nhuan))) {
            return None;
        }
    }
    if !(1..8).contains(&thu) {
        return None;
    }
    // Thứ Hai của tuần 1: tuần chứa ngày Thứ Năm đầu tiên.
    let mut thu_hai = mot_thang_mot - thu_dau;
    if thu_dau > 3 {
        thu_hai += 7;
    }
    let so = thu_hai + i64::from((tuan - 1) * 7 + thu - 1);
    let n = khk_lich::thoi_gian::ngay_cua(so);
    (1..=9999).contains(&n.nam).then_some(n)
}

fn iso(n: Ngay) -> String {
    format!("{:04}-{:02}-{:02}", n.nam, n.thang, n.ngay)
}

/// Ngày lấy từ `str(raw.get(k))`.
fn ngay(raw: &Map<String, Value>, k: &str) -> Option<Ngay> {
    fromisoformat(&str_py(raw.get(k).unwrap_or(&Value::Null)))
}

/// Một người: (tên trả lại, can chi năm sinh đã `strip()`).
struct Nguoi {
    ten: Value,
    can_chi: String,
}

fn nguoi(raw: &Map<String, Value>) -> Result<Vec<Nguoi>, LoiDich> {
    let v = raw.get("people");
    if !dung(v) {
        return Ok(Vec::new());
    }
    // Chuỗi, object (lặp qua khóa), số: phần tử không có `.get` hoặc không lặp được, Python sập.
    let Some(Value::Array(ds)) = v else {
        return Err(sap("people phải là danh sách object"));
    };
    let mut out = Vec::with_capacity(ds.len());
    for (i, p) in ds.iter().enumerate() {
        let Value::Object(p) = p else {
            return Err(sap("phần tử people không phải object"));
        };
        let gz = p
            .get("year_ganzhi")
            .or_else(|| p.get("benming_ganzhi"))
            .map_or_else(String::new, str_py);
        let gz = strip_py(&gz);
        if gz.chars().count() != 2 {
            return Err(LoiDich::dich(
                "PERSON_INVALID",
                format!("people[{i}] cần year_ganzhi (can chi năm sinh, vd 庚午)"),
                HOI_NGUOI,
            ));
        }
        let ten = match p.get("name") {
            Some(t) if dung(Some(t)) => t.clone(),
            _ => Value::String(format!("person_{}", i + 1)),
        };
        out.push(Nguoi {
            ten,
            can_chi: gz.to_string(),
        });
    }
    Ok(out)
}

/// `site` sau khi CLI gộp `orientation_provenance`: `None` là không khai (hoặc giá trị rỗng).
fn toa(raw: &Map<String, Value>) -> Result<Option<Map<String, Value>>, LoiDich> {
    let v = raw.get("site");
    if !dung(v) {
        return Ok(None);
    }
    let Some(Value::Object(o)) = v else {
        return Err(sap("site phải là object"));
    };
    let mut o = o.clone();
    o.entry("orientation_provenance")
        .or_insert_with(|| Value::String("USER_SUPPLIED_EXPLICIT".into()));
    Ok(Some(o))
}

fn la_chi(v: &Value) -> Result<bool, LoiDich> {
    match v {
        Value::Array(_) | Value::Object(_) => Err(sap("unhashable type")),
        Value::String(s) => Ok(CHI.contains(&s.as_str())),
        _ => Ok(false),
    }
}

/// `context_validator_j2.validate_site`: `READY` hay không; sập khi chi tọa / hướng không băm được.
fn toa_hop_le(toa: Option<&Map<String, Value>>) -> Result<bool, LoiDich> {
    let Some(o) = toa else { return Ok(false) };
    if !la_chi(o.get("sitting_branch").unwrap_or(&Value::Null))? {
        return Ok(false);
    }
    if let Some(f) = o.get("facing_branch").filter(|f| !f.is_null())
        && !la_chi(f)?
    {
        return Ok(false);
    }
    Ok(dung(o.get("orientation_provenance")))
}

/// `[int(w) - 1 for w in allowed_weekdays]`.
fn thu_cho_phep(v: &Value) -> Result<HashSet<i128>, LoiDich> {
    let mot = |w: &Value| -> Result<i128, LoiDich> {
        int_py(w).map(|n| n - 1).map_err(|gia_tri| {
            if gia_tri {
                LoiDich::GiaTri(format!(
                    "invalid literal for int() with base 10: {}",
                    crate::dich_chung::repr_py(w)
                ))
            } else {
                sap("int() không nhận kiểu này")
            }
        })
    };
    match v {
        Value::Array(a) => a.iter().map(mot).collect(),
        Value::String(s) => s
            .chars()
            .map(|c| mot(&Value::String(c.to_string())))
            .collect(),
        Value::Object(o) => o.keys().map(|k| mot(&Value::String(k.clone()))).collect(),
        _ => Err(sap("allowed_weekdays không lặp được")),
    }
}

/// `set(forbidden_dates)`: chỉ giữ các chuỗi (chỉ chuỗi mới bằng ngày ISO); sập khi không lặp được.
fn ngay_cam(v: &Value) -> Result<HashSet<String>, LoiDich> {
    match v {
        Value::Array(a) => {
            let mut s = HashSet::new();
            for x in a {
                match x {
                    Value::Array(_) | Value::Object(_) => return Err(sap("unhashable type")),
                    Value::String(t) => {
                        s.insert(t.clone());
                    }
                    _ => {}
                }
            }
            Ok(s)
        }
        // Tập các ký tự: không ký tự nào bằng một ngày ISO.
        Value::String(_) => Ok(HashSet::new()),
        Value::Object(o) => Ok(o.keys().cloned().collect()),
        _ => Err(sap("forbidden_dates không lặp được")),
    }
}

fn mui_gio(raw: &Map<String, Value>) -> Result<MuiGio, LoiDich> {
    match raw.get("timezone") {
        None => Ok(MuiGio::ho_chi_minh()),
        Some(Value::String(s)) => MuiGio::tim(s).map_err(|e| match e {
            LoiMuiGio::KhoaSai(m) => LoiDich::GiaTri(m),
            LoiMuiGio::KhongCo(m) => LoiDich::Sap(m),
        }),
        Some(_) => Err(sap("ZoneInfo cần chuỗi")),
    }
}

fn quan_he_json(ds: &[QuanHeNguoi], nguoi: &[Nguoi], gz: &str) -> Value {
    Value::Array(
        ds.iter()
            .map(|q| {
                json!({"person": nguoi[q.nguoi].ten, "level": "day", "pillar_ganzhi": gz,
                       "relation": q.quan_he})
            })
            .collect(),
    )
}

/// `_row`: một ngày đã xét, dạng JSON của CLI.
fn dong(x: &NgayXet, nguoi: &[Nguoi]) -> Value {
    let n = x.ngay;
    let gz = format!("{}{}", CAN[x.can_chi % 10], CHI[x.can_chi % 12]);
    let lunar = am_lich::solar_to_lunar(i64::from(n.ngay), i64::from(n.thang), i64::from(n.nam))
        .map_or(
            Value::Null,
            |lu| json!({"day": lu.day, "month": lu.month, "is_leap": lu.is_leap, "year": lu.year}),
        );
    let decision = if x.dat_ngay_gio {
        "STRICT_DATE_HOUR"
    } else if x.dat_ngay {
        "STRICT_DATE"
    } else if x.trang_thai == TrangThai::Ji {
        "REJECT"
    } else {
        "REVIEW"
    };
    let (hours, hour_source, hour_source_vi) = match &x.gio {
        Gio::BangQ32(cells) => (
            CHI.iter()
                .zip(WINDOWS)
                .map(|(b, w)| {
                    let ts = cells
                        .iter()
                        .find(|(c, _)| c == b)
                        .map_or_else(Vec::new, |(_, v)| v.clone());
                    json!({"branch": b, "window": w, "shensha": ts})
                })
                .collect::<Vec<_>>(),
            "SOURCE_TABLE_READY",
            "theo bảng giờ quyển 32 (đã kiểm)",
        ),
        Gio::QuanHe(v) => (
            v.iter()
                .map(|(h, r)| json!({"branch": CHI[*h], "window": WINDOWS[*h], "relation": r}))
                .collect(),
            "BOUNDED_RELATION_FALLBACK",
            "theo quan hệ giữa chi ngày và chi giờ (quyển 34), đã bỏ giờ phá, giờ hình",
        ),
    };
    let so = so_ngay(n.nam, n.thang, n.ngay);
    json!({
        "date": iso(n), "weekday": (so + 3).rem_euclid(7) + 1, "day_ganzhi": gz, "lunar": lunar,
        "solar_month": {"index": x.thang, "jie": TIET_THANG[usize::from(x.thang) - 1],
                        "branch": CHI[(usize::from(x.thang) + 1) % 12]},
        "decision": decision, "decision_vi": decision_vi(decision),
        "action_state": x.trang_thai.ten(),
        "yi_matched": x.nghi, "ji_matched": x.ky,
        "active_factors": x.than_sat,
        "publication": x.trang_thai.cong_bo(),
        "unresolved_conditions": x.chua_giai,
        "review_reasons": x.ly_do,
        "review_reasons_vi": x.ly_do.iter().map(|r| reason_vi(r)).collect::<Vec<_>>(),
        "person_conflicts": quan_he_json(&x.xung, nguoi, &gz),
        "person_supports": quan_he_json(&x.hop, nguoi, &gz),
        "hours": hours,
        "hour_source": hour_source,
        "hour_source_vi": hour_source_vi,
    })
}

/// `build()` của CLI Python.
fn build(raw: &Map<String, Value>) -> Result<Value, LoiDich> {
    let action = viec(raw)?;
    let (Some(s), Some(e)) = (ngay(raw, "start_date"), ngay(raw, "end_date")) else {
        return Err(LoiDich::dich(
            "DATE_RANGE_REQUIRED",
            "start_date, end_date dạng YYYY-MM-DD",
            HOI_NGAY,
        ));
    };
    let (sd, ed) = (
        so_ngay(s.nam, s.thang, s.ngay),
        so_ngay(e.nam, e.thang, e.ngay),
    );
    if ed < sd || ed - sd > 400 {
        return Err(LoiDich::dich(
            "DATE_RANGE_INVALID",
            "end_date phải sau start_date và khoảng tối đa 400 ngày",
            &[],
        ));
    }
    if s.nam < 1901 || e.nam > 2100 {
        return Err(LoiDich::dich(
            "DATE_RANGE_INVALID",
            "chỉ hỗ trợ 1901–2100 (bảng tiết khí JPL)",
            &[],
        ));
    }
    let people = nguoi(raw)?;
    let site = toa(raw)?;
    let thu = raw.get("allowed_weekdays").map(thu_cho_phep).transpose()?;
    let top_n = match raw.get("top_n") {
        None => 5,
        Some(v) => int_py(v).map_err(|gia_tri| {
            if gia_tri {
                LoiDich::GiaTri(format!(
                    "invalid literal for int() with base 10: {}",
                    crate::dich_chung::repr_py(v)
                ))
            } else {
                sap("int() không nhận kiểu này")
            }
        })?,
    };
    // Từ đây là engine: múi giờ, rồi các kiểm tra của từng ngày.
    let tz = mui_gio(raw)?;
    let hop_le = toa_hop_le(site.as_ref())?;
    let cam = raw
        .get("forbidden_dates")
        .map(ngay_cam)
        .transpose()?
        .unwrap_or_default();
    let menh: Vec<Vec<char>> = people.iter().map(|p| p.can_chi.chars().collect()).collect();
    let yc = YeuCau {
        bat_dau: s,
        ket_thuc: e,
        viec: action,
        mui_gio: &tz,
        nguoi: &menh,
        toa_hop_le: hop_le,
        ngay_cam: &cam,
        thu_cho_phep: thu.as_ref(),
        can_bang_gio: dung(raw.get("require_verified_hour_table")),
        top_n,
    };
    let kq = tim(&yc).map_err(|e| match e {
        LoiChonNgay::GiaTri(m) => LoiDich::GiaTri(m),
        LoiChonNgay::Sap(m) => LoiDich::Sap(m),
    })?;
    Ok(ket_qua(raw, action, s, e, &people, &kq))
}

fn ket_qua(
    raw: &Map<String, Value>,
    action: &str,
    s: Ngay,
    e: Ngay,
    people: &[Nguoi],
    kq: &KetQuaTim,
) -> Value {
    let rows =
        |ids: &[usize]| -> Vec<Value> { ids.iter().map(|&i| dong(&kq.ngay[i], people)).collect() };
    let rejected_dates: BTreeSet<String> = kq.loai.iter().map(|&i| iso(kq.ngay[i].ngay)).collect();
    let mut warnings = vec![
        "CALENDAR_SHIM: lịch dùng để chọn ngày tính theo bảng tiết khí của KHK (số liệu thiên văn JPL)",
        "HOUR_TABLE_PARTIAL: bảng giờ ở quyển 32 mới kiểm được một phần; với ngày chưa kiểm, giờ xét theo quan hệ giữa chi ngày và chi giờ (quyển 34)",
        "RANKING_FORMAL: thứ tự xếp hạng chỉ là cách sắp theo quy tắc của sách, không phải xác suất",
    ];
    if ["嫁娶", "結婚姻", "納采問名"].contains(&action) {
        warnings.push("NO_PARTNER_AGE_MATCHING: KHK không xem hợp tuổi vợ chồng; chỉ xét từng người xung hay hợp với ngày");
    }
    if raw.get("site").is_none_or(Value::is_null)
        && ["修造動土", "興造動土", "安牀", "移徙"].contains(&action)
    {
        warnings.push("SITE_CONTEXT_MISSING: việc này cần biết hướng lưng nhà (tọa) để xét ngày có xung với hướng ấy không; chưa khai nên các ngày mới ở mức cần xem lại");
    }
    let vi = ACTION_VI
        .iter()
        .find(|(k, _)| *k == action)
        .map_or("", |(_, v)| *v);
    let mut out = json!({
        "ok": true, "schema": SCHEMA, "action": action, "action_vi": vi,
        "range": [iso(s), iso(e)], "evaluated": kq.ngay.len(),
        "status": if kq.co_ngay_dat { "OK" } else { "NO_STRICT_CANDIDATE" },
        "strict_candidates": rows(&kq.dat), "review_required": rows(&kq.xem_lai),
        "rejected_dates": rejected_dates,
        "people": people.iter().map(|p| json!({"name": p.ten, "year_ganzhi": p.can_chi})).collect::<Vec<_>>(),
        "ruleset": {"source_id": "xieji_bianfang", "actions": "卷11 用事", "engine_profile": ENGINE_PROFILE,
                    "calendar": "KHK_LICH_JPL_DE440S_SHIM_V1"},
        "boundaries": {"rule_type": "TRADITIONAL_RULE + FORMAL_RANKING", "predictive_claim": false,
                       "empirical_claim": false, "ranking_claim": "FORMAL_MODEL_NOT_PROBABILITY",
                       "historical_calendar_used": false},
        "warnings": warnings,
    });
    if dung(raw.get("include_rejected_rows"))
        && let Value::Object(o) = &mut out
    {
        // Mỗi ngày chỉ xét một lần, nên các dòng kỵ đã theo thứ tự ngày và không trùng.
        o.insert("rejected_rows".into(), Value::Array(rows(&kq.loai)));
    }
    out
}

/// Chạy một yêu cầu từ nguyên văn JSON (hoặc lỗi đọc tệp), trả JSON như bản Python.
pub(crate) fn chay(dau_vao: Result<&str, String>) -> Value {
    chay_tho(SCHEMA, dau_vao, build)
}

const THU: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

/// `render_text`: bản chữ của kết quả.
fn ban_chu(r: &Value) -> String {
    let s = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let ds = |v: &Value| -> Vec<String> {
        v.as_array()
            .map_or_else(Vec::new, |a| a.iter().map(s).collect())
    };
    if r.get("ok") != Some(&Value::Bool(true)) {
        let mut out = format!(
            "Lỗi {}: {}\n",
            s(&r["error"]["code"]),
            s(&r["error"]["message"])
        );
        for q in ds(&r["ask_user"]) {
            let _ = writeln!(out, "- {q}");
        }
        return out;
    }
    let mut out = vec![format!(
        "Việc: {} ({}), {} → {}, xét {} ngày",
        s(&r["action"]),
        s(&r["action_vi"]),
        s(&r["range"][0]),
        s(&r["range"][1]),
        r["evaluated"]
    )];
    let trong = Vec::new();
    let dat = r["strict_candidates"].as_array().unwrap_or(&trong);
    let xem = r["review_required"].as_array().unwrap_or(&trong);
    for (tieu_de, rows) in [
        ("Đủ điều kiện", &dat[..]),
        ("Cần xem lại", &xem[..xem.len().min(10)]),
    ] {
        out.push(format!("{tieu_de}: {}", rows.len()));
        for x in rows {
            let lu = if x["lunar"].is_object() {
                format!(
                    "{}/{}{} âm",
                    x["lunar"]["day"],
                    x["lunar"]["month"],
                    if x["lunar"]["is_leap"] == Value::Bool(true) {
                        "n"
                    } else {
                        ""
                    }
                )
            } else {
                String::new()
            };
            let gio = x["hours"].as_array().unwrap_or(&trong);
            let hrs = if x["hour_source"] == "SOURCE_TABLE_READY" {
                let o: Vec<String> = gio
                    .iter()
                    .map(|h| format!("{}[{}]", s(&h["branch"]), ds(&h["shensha"]).join(",")))
                    .collect();
                format!("bảng Q32: {}", o.join(" "))
            } else {
                gio.iter()
                    .map(|h| s(&h["branch"]))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let hoac = |v: Vec<String>| {
                if v.is_empty() {
                    "-".to_string()
                } else {
                    v.join(",")
                }
            };
            let wd = x["weekday"]
                .as_u64()
                .and_then(|w| usize::try_from(w).ok())
                .unwrap_or(1);
            let mut dong = format!(
                "  {} {} {} ({lu}) nghi: {} kỵ: {} | giờ: {hrs}",
                s(&x["date"]),
                THU[(wd + 6) % 7],
                s(&x["day_ganzhi"]),
                hoac(ds(&x["yi_matched"])),
                hoac(ds(&x["ji_matched"])),
            );
            let ly_do = ds(&x["review_reasons_vi"]);
            if !ly_do.is_empty() {
                let _ = write!(dong, " | {}", ly_do.join("; "));
            }
            out.push(dong);
        }
    }
    out.push(format!(
        "Ngày kỵ: {}",
        r["rejected_dates"].as_array().map_or(0, Vec::len)
    ));
    for w in ds(&r["warnings"]) {
        out.push(format!("Ghi chú: {}", bo_ma(&w)));
    }
    let mut kq = out.join("\n");
    kq.push('\n');
    kq
}

/// Bỏ mã ở đầu ghi chú (`^[A-Z][A-Z0-9_]{2,}: `).
fn bo_ma(w: &str) -> &str {
    let b = w.as_bytes();
    let n = b
        .iter()
        .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || **c == b'_')
        .count();
    if n >= 3 && b[0].is_ascii_uppercase() && w[n..].starts_with(": ") {
        &w[n + 2..]
    } else {
        w
    }
}

/// `json.dumps(ACTION_VI, ensure_ascii=False, indent=1)`: giữ thứ tự khóa của bản Python.
fn danh_sach_viec() -> String {
    let dong: Vec<String> = ACTION_VI
        .iter()
        .map(|(k, v)| format!(" {}: {}", Value::from(*k), Value::from(*v)))
        .collect();
    format!("{{\n{}\n}}", dong.join(",\n"))
}

/// Tham số dòng lệnh của `trach_nhat_cli.py` (argparse).
#[derive(Default)]
struct ThamSo {
    input: Option<String>,
    output: Option<String>,
    chu: bool,
    list_actions: bool,
}

fn doc_tham_so(args: &[String]) -> Option<ThamSo> {
    let mut ts = ThamSo::default();
    let mut vi_tri = 0;
    while vi_tri < args.len() {
        let co = args[vi_tri].as_str();
        let (ten, gia_tri) = match co.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())),
            _ => (co, None),
        };
        let mut lay = || -> Option<String> {
            if let Some(v) = gia_tri.clone() {
                return Some(v);
            }
            vi_tri += 1;
            args.get(vi_tri).cloned()
        };
        match ten {
            "--list-actions" if gia_tri.is_none() => ts.list_actions = true,
            "--input" => ts.input = Some(lay()?),
            "--output" => ts.output = Some(lay()?),
            "--engine-dir" => {
                lay()?;
            }
            "--format" => match lay()?.as_str() {
                "json" => ts.chu = false,
                "text" => ts.chu = true,
                _ => return None,
            },
            _ => return None,
        }
        vi_tri += 1;
    }
    Some(ts)
}

/// Chạy như `main()` của bản Python với `args` (không gồm tên môn): (stdout, mã thoát).
/// Tham số sai thì stdout rỗng, mã 2 (argparse in cách dùng ra stderr).
pub(crate) fn lenh(
    args: &[String],
    doc_stdin: impl FnOnce() -> io::Result<String>,
) -> (String, u8) {
    let Some(t) = doc_tham_so(args) else {
        return (String::new(), 2);
    };
    if t.list_actions {
        let mut ds = danh_sach_viec();
        ds.push('\n');
        return (ds, 0);
    }
    let Some(input) = t.input else {
        return (String::new(), 2);
    };
    let text = if input == "-" {
        doc_stdin()
    } else {
        std::fs::read_to_string(&input)
    };
    let kq = chay(text.as_deref().map_err(ToString::to_string));
    let ma = if kq.get("ok") == Some(&Value::Bool(true)) {
        0
    } else {
        2
    };
    let mut out = if t.chu {
        ban_chu(&kq)
    } else {
        serde_json::to_string_pretty(&kq).unwrap_or_default()
    };
    out.push('\n');
    if let Some(p) = t.output {
        let p = Path::new(&p);
        if let Some(cha) = p.parent()
            && !cha.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(cha);
        }
        if std::fs::write(p, out).is_err() {
            return (String::new(), 1);
        }
        return (String::new(), ma);
    }
    (out, ma)
}

/// Lệnh có cờ riêng của Trạch Nhật (`--list-actions`, `--format`, `--output`): `main.rs` chuyển sang `lenh`.
pub(crate) fn can_lenh_rieng(args: &[String]) -> bool {
    args.iter().any(|a| {
        ["--list-actions", "--format", "--output", "--engine-dir"]
            .iter()
            .any(|c| a == c || a.starts_with(&format!("{c}=")))
    })
}

/// Dò bản chữ cho bộ ca mẫu (`khk trach-nhat-text --jsonl`): mỗi dòng là
/// `{"argv": [...], "stdin": "..."}`, trả `{"stdout": "...", "exit": n}`.
pub(crate) fn do_ban_chu(dau_vao: Result<&str, String>) -> Value {
    let v: Value = match dau_vao.map(serde_json::from_str) {
        Ok(Ok(v)) => v,
        _ => return json!({"stdout": "", "exit": 2}),
    };
    let args: Vec<String> = v["argv"].as_array().map_or_else(Vec::new, |a| {
        a.iter()
            .map(|x| x.as_str().unwrap_or_default().to_string())
            .collect()
    });
    let stdin = v["stdin"].as_str().unwrap_or_default().to_string();
    let (out, ma) = lenh(&args, || Ok(stdin));
    json!({"stdout": out, "exit": ma})
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{bo_ma, chay, fromisoformat, iso};

    #[test]
    fn doc_ngay_nhu_python() {
        let f = |s: &str| fromisoformat(s).map(iso);
        assert_eq!(f("2026-12-01").as_deref(), Some("2026-12-01"));
        assert_eq!(f("20261201").as_deref(), Some("2026-12-01"));
        assert_eq!(f("2026120199").as_deref(), Some("2026-12-01"));
        assert_eq!(f("20261201.0").as_deref(), Some("2026-12-01"));
        assert_eq!(f("2026W01").as_deref(), Some("2025-12-29"));
        assert_eq!(f("2026-W01-1").as_deref(), Some("2025-12-29"));
        assert_eq!(f("2026-W53").as_deref(), Some("2026-12-28"));
        assert_eq!(f("2020-W53-7").as_deref(), Some("2021-01-03"));
        assert!(f("2026-W011").is_none());
        assert!(f("2026-1201").is_none());
        assert!(f("0000-01-01").is_none());
        assert!(f("2026-02-29").is_none());
        assert!(f("2026-W00").is_none());
        assert!(f("2026-12-01 ").is_none());
    }

    #[test]
    fn bo_ma_ghi_chu() {
        assert_eq!(bo_ma("CALENDAR_SHIM: lịch"), "lịch");
        assert_eq!(bo_ma("AB: x"), "AB: x");
    }

    #[test]
    fn mot_thang_cuoi_ga() {
        let r = chay(Ok(
            r#"{"action":"Cưới gả","start_date":"2026-12-01","end_date":"2026-12-31","top_n":100}"#,
        ));
        assert_eq!(r["ok"], Value::Bool(true));
        assert_eq!(r["action"], json!("嫁娶"));
        assert_eq!(r["evaluated"], json!(31));
        let bad = chay(Ok(
            r#"{"action":"đi chơi","start_date":"2026-12-01","end_date":"2026-12-31"}"#,
        ));
        assert_eq!(bad["error"]["code"], json!("ACTION_UNKNOWN"));
    }
}
