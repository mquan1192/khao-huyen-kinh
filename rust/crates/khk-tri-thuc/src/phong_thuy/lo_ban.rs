//! Thước Lỗ Ban theo Lỗ Ban Kinh, Sự Lâm Quảng Ký, Dương Trạch Thập Thư.

use serde_json::{Map, Value, json};

use super::{SCHEMA, arr, chep, data, nguon, s};
use crate::Loi;
use crate::py::{float, py_mod, round_n};

const TLB_NOTE: &str = "Phép chia theo Lỗ Ban Kinh quyển 1: thước dài 1 thước 4 tấc 4 phân thước thợ, 8 cung, mỗi cung 1 tấc 8 phân; bảy ví dụ của sách khớp cả bảy. Tên cung theo đa số sách (Sự Lâm Quảng Ký, Dương Trạch Thập Thư, Lỗ Ban Kinh).";
const TLB_CM_NOTE: &str = "Đổi cm ra tấc theo độ dài thước thợ người dùng nhập. Sách không ghi thước thợ dài bao nhiêu cm. (Suy luận từ dữ liệu hiện có.)";
/// 1 tấc 8 phân, đơn vị 1/100 tấc.
const STEP: i64 = 180;

#[expect(
    clippy::cast_precision_loss,
    reason = "số đo nhỏ hơn 2^53, chia như int / int của Python"
)]
fn chia_tram(k: i64) -> f64 {
    k as f64 / 100.0
}

fn ten_nguon(k: &str) -> Value {
    let n = nguon(k);
    if n.is_null() {
        json!(k)
    } else {
        n["vi"].clone()
    }
}

/// `thuoc_lo_ban_bang`: bảng tra Thước Lỗ Ban (không cần số đo).
pub fn thuoc_lo_ban_bang() -> Value {
    let d = data("thuoc_lo_ban");
    let dd = &d["do_dai"][0];
    json!({
        "ok": true, "schema": SCHEMA,
        "do_dai": {"tong_tac": dd["tong_tac"], "cung_tac": dd["cung_tac"], "han": dd["han"], "dich": dd["dich"], "nguon": ten_nguon("lbk")},
        "cung": arr(&d["cung"]).iter().map(|c| Value::Object(chep(c, &["so", "han", "vi", "tot", "nghia", "lbk", "slqj"]))).collect::<Vec<_>>(),
        "mat_sau": arr(&d["mat_sau"]["cung"]).iter().map(|c| Value::Object(chep(c, &["so", "han", "vi"]))).collect::<Vec<_>>(),
        "doi_chieu": d["doi_chieu"],
        "thuoc_nay": {"nhan": d["nhan_tuc_le"], "muc": d["thuoc_nay"]},
        "sach": [ten_nguon("slqj"), ten_nguon("lbk"), ten_nguon("dttt")],
        "ghi_chu": [TLB_NOTE, "Ba sách không ghi một thước thợ dài bao nhiêu cm; muốn nhập cm thì cần độ dài thước thợ đang dùng. (Suy luận từ dữ liệu hiện có.)"]
    })
}

fn loi_input() -> Loi {
    Loi::ma("TLB_INPUT", "Số đo không hợp lệ.")
}

/// `_tlb_khoang`: khoảng (đơn vị 1/100 tấc) của cung chứa x, và cung tốt gần nhất hai phía.
fn khoang(x: i64, i: usize, ten: &[Value], tot: &[bool]) -> Map<String, Value> {
    let lo = x.div_euclid(STEP) * STEP;
    let cung_so = |k: i64| usize::try_from(k.div_euclid(STEP).rem_euclid(8)).unwrap_or(0);
    let tim = |start: i64, d: i64| -> Value {
        let mut k = start;
        for _ in 0..9 {
            if k < 0 {
                return Value::Null;
            }
            if tot[cung_so(k)] {
                return json!({"tu": chia_tram(k), "den": chia_tram(k + STEP), "cung": ten[cung_so(k)]});
            }
            k += d * STEP;
        }
        Value::Null
    };
    let mut out = Map::new();
    out.insert(
        "hien_tai".into(),
        json!({"tu": chia_tram(lo), "den": chia_tram(lo + STEP), "cung": ten[i]}),
    );
    let (tot_duoi, tot_tren) = if tot[i] {
        (Value::Null, Value::Null)
    } else {
        (tim(lo - STEP, -1), tim(lo + STEP, 1))
    };
    out.insert("tot_duoi".into(), tot_duoi);
    out.insert("tot_tren".into(), tot_tren);
    out
}

/// `thuoc_lo_ban`: số đo theo tấc thước thợ (`{"tac": 28}`, hoặc một số) hoặc theo cm
/// (`{"cm": 87.5, "thuoc_tho_cm": 31.2}`) rơi vào cung nào; áp bạch; cung tốt gần nhất.
///
/// # Errors
/// `TLB_INPUT`, `TLB_THUOC_THO`, `TLB_RANGE`.
#[expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "giữ tên biến và một hàm như bản Python để dễ đối chiếu"
)]
pub fn thuoc_lo_ban(p: &Value) -> Result<Value, Loi> {
    let d = data("thuoc_lo_ban");
    let bo;
    let p = if p.is_number() {
        bo = json!({"tac": p});
        &bo
    } else {
        p
    };
    let Value::Object(p) = p else {
        return Err(Loi::ma(
            "TLB_INPUT",
            "Cần số tấc thước thợ, hoặc {\"cm\": …, \"thuoc_tho_cm\": …}.",
        ));
    };
    let co = |k: &str| p.get(k).filter(|v| !v.is_null());
    let (cm, tho, tac) = if let Some(cm_v) = co("cm") {
        let cm = float(cm_v).ok_or_else(loi_input)?;
        let tho_v = co("thuoc_tho_cm").ok_or_else(|| {
            Loi::ma(
                "TLB_THUOC_THO",
                "Nhập cm thì cần độ dài một thước thợ (thuoc_tho_cm), vì sách không ghi.",
            )
        })?;
        let tho = float(tho_v).ok_or_else(loi_input)?;
        if !(20.0..=40.0).contains(&tho) {
            return Err(Loi::ma(
                "TLB_THUOC_THO",
                "Độ dài thước thợ phải trong khoảng 20–40 cm.",
            ));
        }
        (Some(cm), tho, cm / tho * 10.0)
    } else {
        let tac = float(p.get("tac").unwrap_or(&Value::Null)).ok_or_else(loi_input)?;
        (None, 0.0, tac)
    };
    let tac_ok = tac > 0.0 && tac <= 1000.0;
    let cm_ok = cm.is_none_or(|c| c > 0.0 && c <= 5000.0);
    if !tac_ok || !cm_ok {
        return Err(Loi::ma(
            "TLB_RANGE",
            "Số đo phải lớn hơn 0 và không quá 100 thước thợ (5.000 cm).",
        ));
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "0 < tac <= 1000 nên tac * 100 nằm gọn trong i64"
    )]
    let x = (tac * 100.0).round_ties_even() as i64;
    let i = usize::try_from(x.div_euclid(STEP).rem_euclid(8)).unwrap_or(0);
    let cung = &d["cung"][i];
    let sau = &d["mat_sau"]["cung"][i];
    let n_tac = -((-x).div_euclid(100));
    let sao = &d["ap_bach"]["sao_tac"][usize::try_from((n_tac - 1).rem_euclid(10)).unwrap_or(0)];
    let ten: Vec<Value> = arr(&d["cung"]).iter().map(|c| c["vi"].clone()).collect();
    let tot: Vec<bool> = arr(&d["cung"])
        .iter()
        .map(|c| c["tot"].as_bool().unwrap_or(false))
        .collect();
    let mut kh = khoang(x, i, &ten, &tot);
    if cm.is_some() {
        for v in kh.values_mut() {
            if v.is_object() {
                let tu = v["tu"].as_f64().unwrap_or_default();
                let den = v["den"].as_f64().unwrap_or_default();
                v["tu_cm"] = json!(round_n(tu * tho / 10.0, 1));
                v["den_cm"] = json!(round_n(den * tho / 10.0, 1));
            }
        }
    }
    #[expect(clippy::cast_precision_loss, reason = "phần dư nhỏ hơn 180")]
    let vi_tri = round_n(x.rem_euclid(STEP) as f64 / 10.0, 1);
    let mut out = json!({
        "ok": true, "schema": SCHEMA, "tac": round_n(tac, 2),
        "cung": {"so": cung["so"], "han": cung["han"], "vi": cung["vi"], "tot": cung["tot"], "nghia": cung["nghia"],
                 "vi_tri_phan": vi_tri},
        "mat_sau": {"han": sau["han"], "vi": sau["vi"], "nguon": "dttt"},
        "ap_bach": {"tac_thu": n_tac, "sao": sao, "bach": s(sao).contains("Bạch")},
        "khoang": kh,
        "ghi_chu": [TLB_NOTE,
                    "Mặt sau theo Dương Trạch Thập Thư quyển 676: cùng độ dài, tốt xấu như mặt trước.",
                    "Áp bạch: tấc thứ 1, 6, 8 (tính trong mỗi thước) là sao Bạch, tốt (Sự Lâm Quảng Ký mục 飛白尺法, Lỗ Ban Kinh bài 曲尺詩)."]
    });
    if let Some(cm) = cm {
        out["cm"] = json!(cm);
        out["thuoc_tho_cm"] = json!(tho);
        if let Some(g) = out["ghi_chu"].as_array_mut() {
            g.push(json!(TLB_CM_NOTE));
        }
        let nay: Vec<Value> = arr(&d["thuoc_nay"])
            .iter()
            .map(|t| {
                let cung_t = arr(&t["cung"]);
                let n = cung_t.len();
                let t_cm = t["cm"].as_f64().unwrap_or(1.0);
                let r = py_mod(cm, t_cm);
                #[expect(clippy::cast_precision_loss, reason = "số cung nhỏ")]
                let q = r / (t_cm / n as f64);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "int() của Python cắt về 0; r >= 0"
                )]
                let k = (q.trunc() as usize).min(n.saturating_sub(1));
                json!({"id": t["id"], "cm": t["cm"], "dung": t["dung"], "cung": cung_t.get(k).cloned().unwrap_or(Value::Null)})
            })
            .collect();
        out["thuoc_nay"] = json!({"nhan": d["nhan_tuc_le"], "muc": nay});
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{data, thuoc_lo_ban};

    #[test]
    fn bay_vi_du_lo_ban_kinh() {
        for ex in data("thuoc_lo_ban")["vi_du"]["lbk"]["muc"]
            .as_array()
            .expect("có ví dụ")
        {
            let r = thuoc_lo_ban(&ex["tac"]).expect("số đo hợp lệ");
            assert_eq!(r["cung"]["so"], ex["cung"]);
        }
        assert!(thuoc_lo_ban(&json!({"cm": 87.5})).is_err());
    }
}
