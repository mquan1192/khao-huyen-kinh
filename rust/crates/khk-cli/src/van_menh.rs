//! `khk van-menh`: cùng hợp đồng với `so_van_menh.py`.
//!
//! ```text
//! khk van-menh --input <tệp|-> [--format md|json] [--output <tệp>]   # mặc định Markdown, như bản Python
//! khk van-menh --jsonl      # mỗi dòng một hồ sơ, kết quả JSON (bộ ca mẫu)
//! khk van-menh-md --jsonl   # bộ ca mẫu của bản Markdown: {"text", "exit"} kèm lỗi có mã nếu có
//! ```
//!
//! Phần ghép ở crate `khk-van-menh`; lá Tử Vi và Bát Tự lấy từ `tu_vi.rs`, `bat_tu.rs` của lệnh
//! này (cùng bước đọc đầu vào như khi gọi `khk tu-vi`, `khk bat-tu`).

use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use khk_van_menh::{LoiSo, NguonLaSo, ket_qua, lap_so, markdown};
use serde_json::{Map, Value};

use crate::{bat_tu, tu_vi};

/// `TV.run` và `BT.run` của bản Python, chạy bằng hai môn đã chuyển.
struct HaiMon;

/// Ngoại lệ của Tử Vi là `ValueError` (Sổ bắt ở `main()`, báo `INVALID_INPUT`) hay loại khác.
///
/// Các chỗ `khk tu-vi` báo sập: `late_zi_rule` không băm được (`TypeError`), `int()` của
/// `birth_time_uncertainty_minutes` (chuỗi sai là `ValueError`, list hay dict là `TypeError`),
/// hai lỗi `ValueError` của engine (ngày dân sự không có thật, số phút âm).
fn la_value_error(loi: &str) -> bool {
    loi.starts_with("invalid literal for int()")
        || loi == "civil_datetime must be ISO-8601"
        || loi == "uncertainty_minutes must be >= 0"
}

impl NguonLaSo for HaiMon {
    fn tu_vi(&self, dau_vao: &Map<String, Value>) -> Result<Value, LoiSo> {
        tu_vi::run_dict(&Value::Object(dau_vao.clone())).map_err(|m| {
            if la_value_error(&m) {
                LoiSo::GiaTri(m)
            } else {
                LoiSo::Sap(m)
            }
        })
    }

    fn bat_tu(&self, dau_vao: &Map<String, Value>) -> Result<Value, LoiSo> {
        // Mọi chỗ sập của Bát Tự mà Sổ chạm tới đều không phải `ValueError` (`TypeError` khi
        // `strength_state` là list, `OverflowError` khi ngày ra ngoài năm 1-9999).
        bat_tu::run(dau_vao).map_err(|e| LoiSo::Sap(e.message))
    }
}

/// Kết quả JSON của một hồ sơ (chuỗi JSON thô, hoặc lỗi đọc tệp).
fn lap(dau_vao: Result<&str, String>) -> Value {
    let kq = dau_vao
        .map_err(LoiSo::GiaTri)
        .and_then(|s| serde_json::from_str::<Value>(s).map_err(|e| LoiSo::GiaTri(e.to_string())))
        .and_then(|p| lap_so(&p, &HaiMon));
    ket_qua(kq)
}

fn la_sap(r: &Value) -> bool {
    r["error"]["code"] == "INPUT_INVALID"
}

/// Sổ Markdown của một kết quả; chỗ bản Python sập khi in thì in lỗi `INPUT_INVALID`.
fn so_markdown(r: &Value) -> String {
    markdown(r).unwrap_or_else(|e| {
        let m = match e {
            LoiSo::Sap(m) | LoiSo::GiaTri(m) => m,
            LoiSo::CoMa { message, .. } => message,
        };
        markdown(&ket_qua(Err(LoiSo::Sap(m)))).unwrap_or_default()
    })
}

/// `khk van-menh --jsonl`: kết quả JSON.
pub(crate) fn run_tho(dau_vao: Result<&str, String>) -> Value {
    lap(dau_vao)
}

/// `khk van-menh-md --jsonl`: stdout của `--format md` (gồm dòng trống `print` thêm) và mã thoát,
/// kèm `error`, `schema`, `ask_user` khi lỗi để bộ ca mẫu so lỗi như bản JSON.
pub(crate) fn run_md_tho(dau_vao: Result<&str, String>) -> Value {
    let r = lap(dau_vao);
    if la_sap(&r) {
        return r;
    }
    let mut md = match markdown(&r) {
        Ok(md) => md,
        Err(e) => return ket_qua(Err(e)),
    };
    let ok = r["ok"] == true;
    let mut v = if ok {
        let mut m = Map::new();
        m.insert("ok".into(), Value::Bool(true));
        m
    } else {
        r.as_object().cloned().unwrap_or_default()
    };
    md.push('\n'); // `print()` thêm một dòng
    v.insert("text".into(), Value::String(md));
    v.insert("exit".into(), Value::from(if ok { 0 } else { 2 }));
    Value::Object(v)
}

/// Bản Markdown cho máy chủ web: chữ in ra (chưa có dòng trống `print` thêm), mã thoát, và kết quả
/// lỗi `INPUT_INVALID` khi bản Python sập lúc in Markdown (bản JSON của hồ sơ đó vẫn `ok`).
pub(crate) fn md_web(dau_vao: &str) -> (String, u8, Option<Value>) {
    let r = lap(Ok(dau_vao));
    if r["ok"] == true
        && let Err(e) = markdown(&r)
    {
        let loi = ket_qua(Err(e));
        return (so_markdown(&loi), 2, Some(loi));
    }
    (so_markdown(&r), if r["ok"] == true { 0 } else { 2 }, None)
}

/// Chữ in ra (chưa có dòng trống `print` thêm) và mã thoát của `--format md|json` cho một hồ sơ.
pub(crate) fn in_ra(dau_vao: Result<&str, String>, dang: &str) -> (String, u8) {
    let r = lap(dau_vao);
    let text = if dang == "json" {
        serde_json::to_string_pretty(&r).unwrap_or_default()
    } else {
        so_markdown(&r)
    };
    (text, if r["ok"] == true { 0 } else { 2 })
}

fn sai_lenh(loi: &str) -> ExitCode {
    let _ = writeln!(
        io::stderr().lock(),
        "cách dùng: khk van-menh --input <tệp|-> [--output <tệp>] [--format md|json]\nlỗi: {loi}"
    );
    ExitCode::from(2)
}

/// `khk van-menh --input ...`: như `main()` của bản Python (mặc định in Markdown).
pub(crate) fn lenh(args: &[String]) -> ExitCode {
    let (mut nguon, mut dich, mut dang) = (None, None, "md");
    let mut i = 0;
    while i < args.len() {
        let Some(gt) = args.get(i + 1) else {
            return sai_lenh(&format!("{} cần một giá trị", args[i]));
        };
        match args[i].as_str() {
            "--input" => nguon = Some(gt.as_str()),
            "--output" => dich = Some(gt.as_str()),
            "--format" if gt == "md" || gt == "json" => dang = gt.as_str(),
            k => return sai_lenh(&format!("không nhận {k} {gt}")),
        }
        i += 2;
    }
    let Some(nguon) = nguon else {
        return sai_lenh("thiếu --input");
    };
    let dau_vao = if nguon == "-" {
        let mut s = String::new();
        io::stdin().read_to_string(&mut s).map(|_| s)
    } else {
        std::fs::read_to_string(nguon)
    };
    let (mut text, ma) = in_ra(dau_vao.as_deref().map_err(ToString::to_string), dang);
    let ghi = match dich {
        Some(dich) => {
            let p = Path::new(dich);
            let tao = p
                .parent()
                .filter(|d| !d.as_os_str().is_empty())
                .map_or(Ok(()), std::fs::create_dir_all);
            if !text.ends_with('\n') {
                text.push('\n');
            }
            tao.and_then(|()| std::fs::write(p, &text))
        }
        None => writeln!(io::stdout().lock(), "{text}"),
    };
    if ghi.is_err() {
        return ExitCode::from(1);
    }
    ExitCode::from(ma)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{lap, run_md_tho};

    #[test]
    fn so_mau() {
        let r = lap(Ok(
            r#"{"label": "Mẫu", "calendar_type": "solar", "birth_time": "1990-05-15 14:30",
            "gender": "nam", "utc_offset": 7, "query_year": 2026,
            "journal": [{"date": "2020-01-01", "text": "b"}, {"date": "2010-01-01", "text": "a"}]}"#,
        ));
        assert_eq!(r["ok"], true);
        assert_eq!(r["label"], "Mẫu");
        assert_eq!(r["journal"][0]["text"], "a");
        assert_eq!(r["bat_tu"]["liunian"]["ganzhi"], "丙午");
        assert_eq!(r["input"]["query_year"], 2026);
        let ids: Vec<&str> = r["cards"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c["id"].as_str())
            .collect();
        assert!(ids.contains(&"tv_tu_vi") && ids.contains(&"bt_that_sat"));
    }

    #[test]
    fn so_tre_nho() {
        // Trẻ chưa tới tuổi khởi đại hạn: sổ vẫn in được, ghi rõ chưa vào vận.
        let md = run_md_tho(Ok(
            r#"{"calendar_type": "solar", "birth_time": "2025-06-15 08:00", "gender": "nữ",
                "utc_offset": 7, "query_year": 2026,
                "journal": [{"date": "2026-03-01", "text": "Đi nhà trẻ"}]}"#,
        ));
        assert_eq!(md["exit"], 0, "{md}");
        let chu = md["text"].as_str().unwrap_or_default();
        assert!(
            chu.contains("chưa tới tuổi khởi hạn nên chưa có vận 10 năm (đại hạn) và vận năm (tiểu hạn), Thái Tuế"),
            "{chu}"
        );
        assert!(chu.contains("| chưa tới tuổi khởi hạn |"), "{chu}");
    }

    #[test]
    fn so_nguoi_cao_tuoi() {
        // Sinh 1901 xem năm 2026: đã hết 12 đại hạn, sổ vẫn in được. Sự kiện năm 2020 đứng cạnh đại vận
        // thứ 11 dù hồ sơ không ghi năm xem.
        let ho_so = |them: &str| {
            format!(
                r#"{{"calendar_type": "solar", "birth_time": "1901-06-15 08:00", "gender": "nữ",
                    "utc_offset": 8{them}, "journal": [{{"date": "2020-03-01", "text": "Mừng thọ"}}]}}"#
            )
        };
        let md = run_md_tho(Ok(&ho_so(r#", "query_year": 2026"#)));
        assert_eq!(md["exit"], 0, "{md}");
        let chu = md["text"].as_str().unwrap_or_default();
        assert!(
            chu.contains("đã đi hết 12 vận 10 năm (đại hạn), vận năm (tiểu hạn) ở ô "),
            "{chu}"
        );
        let r = lap(Ok(&ho_so("")));
        let tuoi = r["timeline"]["bat_tu_dai_van"][0]["start_age_years"]
            .as_f64()
            .expect("có tuổi khởi vận");
        assert!(tuoi < 8.0, "{tuoi}");
        assert_eq!(
            r["timeline"]["bat_tu_dai_van"].as_array().map(Vec::len),
            Some(8)
        );
        assert!(r["journal"][0]["bat_tu"]["dayun"].is_string());
        let tam = r["timeline"]["bat_tu_dai_van"][7]["vi"]
            .as_str()
            .expect("vận tám");
        let ghi = r["journal"][0]["bat_tu"]["dayun"]
            .as_str()
            .unwrap_or_default();
        assert!(!ghi.starts_with(tam), "{ghi}");
    }

    #[test]
    fn so_sinh_truoc_1968() {
        // Cùng một người: nhập ngày âm hay ngày dương ra cùng Bát Tự.
        let so = |lich: &str, ngay: &str| {
            let r = lap(Ok(&format!(
                r#"{{"calendar_type": "{lich}", "birth_time": "{ngay} 08:00", "gender": "nam",
                    "utc_offset": 8, "query_year": 2026,
                    "journal": [{{"date": "1967-03-01", "text": "a"}}]}}"#
            )));
            assert_eq!(r["ok"], true, "{r}");
            r
        };
        let (duong, am) = (so("solar", "1965-06-14"), so("lunar", "1965-05-15"));
        assert_eq!(duong["bat_tu"]["pillars"], am["bat_tu"]["pillars"]);
        assert_eq!(duong["bat_tu"]["pillars"]["year"]["ganzhi"], "乙巳");
        assert_eq!(duong["journal"][0]["tu_vi"]["tuoi_mu"], 3);
    }

    #[test]
    fn loi_co_ma_va_markdown() {
        let r = lap(Ok(r#"{"birth_time": "1990-05-15 14:30"}"#));
        assert_eq!(r["error"]["code"], "MISSING_GENDER");
        assert_eq!(r["schema"], "KHK_SO_VAN_MENH_V1");
        let r = lap(Ok(
            r#"{"calendar_type": "solar", "birth_time": "1970-05-15 10:00", "gender": "nam"}"#,
        ));
        assert_eq!(r["error"]["code"], "UTC_OFFSET_REQUIRED");
        let md = run_md_tho(Ok("{"));
        assert_eq!(md["error"]["code"], "INVALID_INPUT");
        assert_eq!(md["exit"], 2);
        let md = run_md_tho(Ok(
            r#"{"calendar_type": "solar", "birth_time": "1990-05-15 14:30", "gender": "nữ"}"#,
        ));
        assert_eq!(md["exit"], 0);
        assert!(
            md["text"]
                .as_str()
                .is_some_and(|t| t.starts_with("# Sổ vận mệnh\n"))
        );
        assert_eq!(json!(md["ok"]), json!(true));
    }
}
