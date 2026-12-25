//! Sổ vận mệnh cá nhân KHK: bản Rust của `so_van_menh.py`.
//!
//! Sổ chỉ ghép, không an sao, không tính thêm quy tắc: lá Tử Vi và lá Bát Tự lấy nguyên từ hai môn
//! đã có (người gọi đưa vào qua [`NguonLaSo`], như bản Python gọi `TV.run` và `BT.run`), lời sách
//! lấy nguyên văn từ `du-lieu/tri-thuc/cards.yaml` (bảng sinh sẵn ở `the_sach.rs`), nhật ký chỉ được đặt
//! cạnh vận hạn đang chạy lúc đó. Kết quả là JSON giống hệt bản Python ([`lap_so`], [`ket_qua`]);
//! bản đọc cho người là Markdown ([`markdown`]).

mod markdown;
mod nhat_ky;
mod py;
mod the;
mod the_sach;

use std::collections::HashMap;

use khk_lich::am_lich::{AmLichError, LunarDate, PRE1968_PROFILE_ID, lunar_to_solar_1900};
use serde_json::{Map, Value, json};

pub use markdown::markdown;

/// Mã schema đầu ra.
pub const SCHEMA: &str = "KHK_SO_VAN_MENH_V1";

/// Lời nhắc đầu sổ (`DISCLAIMER`).
pub const DISCLAIMER: &str = "Sổ này ghép các quy tắc truyền thống để tham khảo và tự quan sát. Sổ cho \
    thấy cấu trúc và khuynh hướng theo sách, không phải điều đã định sẵn. Sổ không dự đoán sự kiện và \
    chưa được kiểm chứng thực nghiệm. Quyết định quan trọng nên dựa trên điều kiện thực tế.";

/// Các khóa của hồ sơ chuyển sang Tử Vi (`CHART_KEYS`).
const CHART_KEYS: [&str; 7] = [
    "calendar_type",
    "birth_time",
    "gender",
    "is_leap_month",
    "late_zi_rule",
    "utc_offset",
    "birth_time_uncertainty_minutes",
];

/// Lỗi của Bát Tự làm dừng cả sổ (các lỗi khác chỉ ghi thành lưu ý).
const LOI_BAT_TU_DUNG: [&str; 3] = [
    "UTC_OFFSET_REQUIRED",
    "MISSING_REQUIRED_INPUT",
    "LATE_ZI_RULE_REQUIRED",
];

/// Lỗi khi lập sổ, theo đúng cách bản Python báo.
#[derive(Debug, Clone, PartialEq)]
pub enum LoiSo {
    /// `ProfileError(code, message, ask_user)`.
    CoMa {
        /// Mã lỗi.
        code: String,
        /// Lời báo.
        message: String,
        /// Câu hỏi lại người dùng.
        ask_user: Vec<Value>,
    },
    /// `ValueError` thoát khỏi `build()`: `main()` báo `INVALID_INPUT` kèm lời của Python.
    GiaTri(String),
    /// Ngoại lệ Python không ai bắt (`TypeError`, `KeyError`, ...): bản Rust báo `INPUT_INVALID`.
    Sap(String),
}

impl LoiSo {
    fn co_ma(code: &str, message: impl Into<String>, ask_user: &[&str]) -> Self {
        Self::CoMa {
            code: code.to_owned(),
            message: message.into(),
            ask_user: ask_user.iter().map(|s| Value::from(*s)).collect(),
        }
    }
}

/// Nguồn lá số: `TV.run(dict)` và `BT.run(dict)` của bản Python.
///
/// Mỗi hàm trả nguyên JSON của môn đó, kể cả lỗi có mã (`{"ok": false, ...}`). `Err` chỉ dùng cho
/// ngoại lệ mà `run()` của môn đó không bắt: [`LoiSo::GiaTri`] cho `ValueError`, [`LoiSo::Sap`]
/// cho các loại khác.
pub trait NguonLaSo {
    /// Lá Tử Vi.
    ///
    /// # Errors
    /// Ngoại lệ không bắt của bản Python.
    fn tu_vi(&self, dau_vao: &Map<String, Value>) -> Result<Value, LoiSo>;

    /// Lá Bát Tự.
    ///
    /// # Errors
    /// Ngoại lệ không bắt của bản Python.
    fn bat_tu(&self, dau_vao: &Map<String, Value>) -> Result<Value, LoiSo>;
}

/// Chuỗi trong JSON, rỗng nếu không phải chuỗi.
pub(crate) fn chuoi(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

/// Tên Việt của thập thần viết chữ Hán (`TEN_GOD_VI`).
pub(crate) fn ten_than_vi(han: &str) -> Option<&'static str> {
    // Can ngày 甲 so với mười can cho đủ mười thập thần.
    (0..10)
        .map(|k| khk_bat_tu::engine::ten_god(0, k))
        .find(|t| t.han() == han)
        .map(khk_bat_tu::engine::ThapThan::vi)
}

fn la_ok(v: &Value) -> bool {
    v.get("ok") == Some(&Value::Bool(true))
}

/// Lỗi có mã của Tử Vi hoặc Bát Tự, chuyển thành lỗi của sổ (thêm tên môn vào lời báo).
fn loi_mon(tien_to: &str, r: &Value) -> LoiSo {
    LoiSo::CoMa {
        code: chuoi(&r["error"]["code"]).to_owned(),
        message: format!("{tien_to}{}", chuoi(&r["error"]["message"])),
        ask_user: r["ask_user"].as_array().cloned().unwrap_or_default(),
    }
}

/// `int(x)` của Python với chuỗi chữ số (có thể kèm khoảng trắng hai đầu).
fn int_chuoi(x: &str) -> Result<i64, String> {
    let t = py::strip(x);
    let so = t.strip_prefix(['+', '-']).unwrap_or(t);
    if !so.is_empty()
        && so.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = t.parse()
    {
        return Ok(n);
    }
    Err(format!(
        "invalid literal for int() with base 10: {}",
        py::repr_chuoi(x)
    ))
}

const HOI_NGAY_AM: &str = "Ngày âm lịch này không tồn tại (hoặc năm đó không có tháng nhuận đó). \
    Kiểm tra lại giúp em?";

/// `a, b = s.split(sep)` của Python với số phần `can` phần.
fn tach(s: &str, sep: char, can: usize) -> Result<Vec<&str>, String> {
    let p: Vec<&str> = s.split(sep).collect();
    match p.len().cmp(&can) {
        std::cmp::Ordering::Equal => Ok(p),
        std::cmp::Ordering::Less => Err(format!(
            "not enough values to unpack (expected {can}, got {})",
            p.len()
        )),
        std::cmp::Ordering::Greater => Err(format!("too many values to unpack (expected {can})")),
    }
}

/// Giờ sinh dương lịch cho Bát Tự (`_solar_birth`): âm lịch đổi theo lịch Việt (UTC+7).
fn gio_sinh_duong(p: &Map<String, Value>) -> Result<String, LoiSo> {
    let bt = py::str_opt(p.get("birth_time"));
    if p.get("calendar_type").and_then(Value::as_str) != Some("lunar") {
        return Ok(bt);
    }
    let sai_ngay = |m: String| LoiSo::co_ma("INVALID_LUNAR_DATE", m, &[HOI_NGAY_AM]);
    let phan = tach(&bt, ' ', 2).map_err(sai_ngay)?;
    let (d, hm) = (phan[0], phan[1]);
    let so = tach(d, '-', 3).map_err(sai_ngay)?;
    let (y, mo, dd) = (
        int_chuoi(so[0]).map_err(sai_ngay)?,
        int_chuoi(so[1]).map_err(sai_ngay)?,
        int_chuoi(so[2]).map_err(sai_ngay)?,
    );
    let am = LunarDate {
        year: y,
        month: mo,
        day: dd,
        is_leap: py::dung(p.get("is_leap_month")),
    };
    match lunar_to_solar_1900(am) {
        Ok((sd, sm, sy)) => Ok(format!("{sy:04}-{sm:02}-{sd:02} {hm}")),
        Err(AmLichError::NgoaiPhamVi(m)) => Err(LoiSo::co_ma(
            "BAT_TU_SOLAR_UNAVAILABLE",
            format!("không đổi được ngày âm sang dương: {m}"),
            &["Anh/chị có ngày dương lịch của ngày sinh không?"],
        )),
        Err(AmLichError::KhongTonTai(m)) => Err(sai_ngay(m)),
    }
}

/// Dòng thời gian đại hạn Tử Vi, xếp theo tuổi bắt đầu.
fn dai_han_tu_vi(tuvi: &Value) -> Vec<Value> {
    let nam_am = tuvi["calendar"]["lunar"]["year"].as_i64().unwrap_or(0);
    let mut v: Vec<(i64, Value)> = tuvi["chart"]["palaces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|pl| py::dung(pl.get("dai_han")))
        .map(|pl| {
            let dh = &pl["dai_han"];
            let (a, b) = (
                dh["age_start"].as_i64().unwrap_or(0),
                dh["age_end"].as_i64().unwrap_or(0),
            );
            let sao: Vec<Value> = pl["main_stars"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|s| s["vi"].clone())
                .collect();
            (
                a,
                json!({"palace_vi": pl["name_vi"], "can_chi_vi": pl["can_chi_vi"],
                       "age_start": dh["age_start"], "age_end": dh["age_end"],
                       "lunar_years": [nam_am + a - 1, nam_am + b - 1], "main_stars_vi": sao}),
            )
        })
        .collect();
    v.sort_by_key(|(a, _)| *a);
    v.into_iter().map(|(_, x)| x).collect()
}

/// Đại vận Bát Tự cho dòng thời gian.
fn dai_van_bat_tu(bazi: Option<&Value>) -> Vec<Value> {
    bazi.and_then(|b| b["dayun"]["pillars"].as_array())
        .into_iter()
        .flatten()
        .map(|x| {
            json!({"vi": x["vi"], "han": x["ganzhi"], "ten_god_vi": x["stem_ten_god"]["vi"],
                   "start_age_years": x["start_age_years"],
                   "approx_start_local": x["approx_start_local"]})
        })
        .collect()
}

/// Lập sổ (`build()` của bản Python), đúng thứ tự kiểm và thứ tự gọi hai môn.
///
/// # Errors
/// Lỗi có mã (thiếu dữ kiện, ngày sai, nhật ký sai) và các ngoại lệ mà bản Python không bắt.
#[expect(
    clippy::too_many_lines,
    reason = "giữ một mạch như build() của bản Python để dễ đối chiếu thứ tự kiểm"
)]
pub fn lap_so(p: &Value, nguon: &impl NguonLaSo) -> Result<Value, LoiSo> {
    let Value::Object(p) = p else {
        return Err(LoiSo::co_ma(
            "INVALID_INPUT",
            "hồ sơ phải là JSON object",
            &[],
        ));
    };
    let chart_in: Map<String, Value> = CHART_KEYS
        .iter()
        .filter_map(|k| p.get(*k).map(|v| ((*k).to_owned(), v.clone())))
        .collect();
    let qy = p.get("query_year").filter(|v| !v.is_null());
    let them_nam = |m: &Map<String, Value>| {
        let mut m = m.clone();
        if let Some(q) = qy {
            m.insert("query_year".into(), q.clone());
        }
        m
    };
    let tuvi = nguon.tu_vi(&them_nam(&chart_in))?;
    if !la_ok(&tuvi) {
        return Err(loi_mon("Tử Vi: ", &tuvi));
    }

    let mut bazi_in = Map::new();
    bazi_in.insert("birth_time".into(), Value::String(gio_sinh_duong(p)?));
    bazi_in.insert(
        "gender".into(),
        p.get("gender").cloned().unwrap_or(Value::Null),
    );
    for k in ["utc_offset", "late_zi_rule", "strength_state", "natal_xiji"] {
        if let Some(v) = p.get(k) {
            bazi_in.insert(k.into(), v.clone());
        }
    }
    let bt = nguon.bat_tu(&them_nam(&bazi_in))?;
    let (bazi, bazi_err) = if la_ok(&bt) {
        (Some(bt), None)
    } else if LOI_BAT_TU_DUNG.contains(&chuoi(&bt["error"]["code"])) {
        return Err(loi_mon("Bát Tự: ", &bt));
    } else {
        (None, Some(bt["error"].clone()))
    };

    let tv_timeline = dai_han_tu_vi(&tuvi);
    let muc = nhat_ky::doc(p)?;
    let mut bo_nho = HashMap::new();
    let ngu_canh = nhat_ky::NguCanh {
        chart_in: &chart_in,
        bazi: bazi.as_ref(),
        bazi_in: &bazi_in,
    };
    let journal = muc
        .iter()
        .map(|e| nhat_ky::dat_canh(e, &ngu_canh, &mut bo_nho, nguon))
        .collect::<Result<Vec<_>, _>>()?;

    let mut warnings: Vec<Value> = tuvi["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|w| Value::String(format!("[Tử Vi] {}", py::str_py(w))))
        .collect();
    if let Some(b) = &bazi {
        warnings.extend(
            b["warnings"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|w| Value::String(format!("[Bát Tự] {}", py::str_py(w)))),
        );
    }
    if let Some(e) = &bazi_err {
        warnings.push(Value::String(format!(
            "[Bát Tự] không lập được: {}: {}",
            py::str_py(&e["code"]),
            py::str_py(&e["message"])
        )));
    }
    if p.get("calendar_type").and_then(Value::as_str) == Some("lunar") {
        let mui = if tuvi["ruleset"]["calendar"] == PRE1968_PROFILE_ID {
            8
        } else {
            7
        };
        warnings.push(Value::String(format!(
            "[Sổ] ngày sinh âm lịch được đổi sang dương lịch theo lịch Việt (UTC+{mui}) để lập Bát Tự"
        )));
    }

    let label = if py::dung(p.get("label")) {
        let s = py::str_opt(p.get("label"));
        let s = py::strip(&s);
        if s.is_empty() {
            Value::Null
        } else {
            Value::from(s)
        }
    } else {
        Value::Null
    };
    let cards = the::chon_the(&tuvi, bazi.as_ref());
    let bat_tu_dai_van = dai_van_bat_tu(bazi.as_ref());
    Ok(json!({
        "ok": true, "schema": SCHEMA,
        "label": label,
        "input": Value::Object(them_nam(&chart_in)),
        "tu_vi": tuvi, "bat_tu": bazi,
        "timeline": {"tu_vi_dai_han": tv_timeline, "bat_tu_dai_van": bat_tu_dai_van},
        "cards": cards,
        "journal": journal,
        "warnings": warnings,
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "predictive_claim": false,
                       "empirical_claim": false,
                       "journal_alignment": "CO_OCCURRENCE_ONLY_NO_SCORING_NO_CAUSATION",
                       "translation_reviewed": false},
        "disclaimer": DISCLAIMER,
    }))
}

/// JSON trả cho người gọi (`run()` và `main()` của bản Python): lỗi có mã kèm `schema`, `ask_user`;
/// `ValueError` thành `INVALID_INPUT`; ngoại lệ không bắt thành `INPUT_INVALID`.
pub fn ket_qua(kq: Result<Value, LoiSo>) -> Value {
    let loi = |code: &str, message: &str, ask_user: &[Value]| {
        json!({"ok": false, "schema": SCHEMA, "error": {"code": code, "message": message},
               "ask_user": ask_user})
    };
    match kq {
        Ok(v) => v,
        Err(LoiSo::CoMa {
            code,
            message,
            ask_user,
        }) => loi(&code, &message, &ask_user),
        Err(LoiSo::GiaTri(m)) => loi("INVALID_INPUT", &m, &[]),
        Err(LoiSo::Sap(m)) => {
            json!({"ok": false, "error": {"code": "INPUT_INVALID", "message": m}})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LoiSo, tach, ten_than_vi};

    #[test]
    fn tach_nhu_python() {
        assert_eq!(tach("a b", ' ', 2), Ok(vec!["a", "b"]));
        assert_eq!(
            tach("a", ' ', 2),
            Err("not enough values to unpack (expected 2, got 1)".into())
        );
        assert_eq!(
            tach(" a b", ' ', 2),
            Err("too many values to unpack (expected 2)".into())
        );
    }

    #[test]
    fn ten_thap_than() {
        assert_eq!(ten_than_vi("七殺"), Some("Thất Sát"));
        assert_eq!(ten_than_vi("比肩"), Some("Tỷ Kiên"));
        assert_eq!(ten_than_vi("x"), None);
    }

    #[test]
    fn loi_co_ma() {
        let LoiSo::CoMa { ask_user, .. } = LoiSo::co_ma("X", "y", &["z"]) else {
            panic!("lỗi có mã");
        };
        assert_eq!(ask_user, vec![serde_json::Value::from("z")]);
    }
}
