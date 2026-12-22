//! Cửa, phòng chính, bếp theo 陽宅三要, bếp, giường, bàn thờ theo mệnh và các thế nhà nên tránh theo
//! 八宅明鏡. Chỉ kể lời sách, không chấm nhà. Không có trong `/api`.

use serde_json::{Value, json};

use super::{GUA8, arr, data, ring_sao, s, sao_du_nien, sao_json};
use crate::Loi;

/// Các chỗ của căn nhà, mỗi chỗ là một trong tám quẻ (chữ Hán), và mệnh người chủ nếu biết.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CuaBep<'a> {
    /// Phương của cửa chính.
    pub cua: &'a str,
    /// Phương của phòng chính.
    pub chu: &'a str,
    /// Phương của bếp.
    pub bep: Option<&'a str>,
    /// Cung mệnh của người chủ nhà.
    pub menh: Option<&'a str>,
}

fn kiem(g: &str) -> Result<usize, Loi> {
    GUA8.iter()
        .position(|x| *x == g)
        .ok_or_else(|| Loi::ma("CUNG_INVALID", format!("không có phương {g:?}")))
}

fn sao(goc: &str, phuong: &str) -> Value {
    sao_json(&ring_sao(goc, phuong), &[])
}

fn tay_tu(g: &str) -> bool {
    matches!(g, "乾" | "坤" | "艮" | "兌")
}

/// Phương tốt (`tot`) và phương xấu (`xau`) của một mệnh, theo thứ tự tám quẻ.
fn phuong_cua_menh(menh: &str) -> Value {
    let (tot, xau): (Vec<&str>, Vec<&str>) = GUA8
        .into_iter()
        .partition(|g| sao_du_nien(&ring_sao(menh, g)).5);
    json!({"que": menh, "tot": tot, "xau": xau})
}

/// Sách nói gì về ba chỗ, và phương nên đặt theo mệnh.
///
/// `sach_noi` là `che`, `lan` (khen chê lẫn nhau) hoặc `khen`; chỉ có khi biết bếp.
///
/// # Errors
///
/// `CUNG_INVALID` khi một chỗ không phải tên quẻ.
pub fn cua_bep(p: &CuaBep<'_>) -> Result<Value, Loi> {
    kiem(p.cua)?;
    kiem(p.chu)?;
    let d = data("cua_chu_bep");
    let cap = arr(&d["cap"])
        .iter()
        .find(|c| c["cua"] == p.cua && c["chu"] == p.chu)
        .unwrap_or(&Value::Null);
    let mut ra = json!({
        "cua": p.cua, "chu": p.chu, "sao_chu": sao(p.cua, p.chu),
        "cau": {"han": cap["han"], "dich": cap["dich"], "to": cap["to"]},
    });
    let mut cho = vec![p.cua, p.chu];
    if let Some(bep) = p.bep {
        let i = kiem(bep)?;
        cho.push(bep);
        ra["bep"] = json!(bep);
        ra["sao_bep"] = sao(p.cua, bep);
        ra["sach_noi"] = json!(match s(&cap["bep"]).as_bytes().get(i) {
            Some(b'2') => "khen",
            Some(b'1') => "lan",
            _ => "che",
        });
    }
    ra["cung_nhom"] = json!(cho.iter().all(|g| tay_tu(g) == tay_tu(p.cua)));
    if let Some(m) = p.menh {
        kiem(m)?;
        ra["menh"] = phuong_cua_menh(m);
        ra["bo_tri"] = data("bat_trach_minh_canh")["bo_tri"].clone();
    }
    Ok(ra)
}

/// Mười chín thế nhà nên tránh: `[{id, to, ten, han, viec, ghi?}]`.
pub fn the_nha_tranh() -> &'static Value {
    &data("bat_trach_minh_canh")["the_nha"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sao_khop_ca_64_cap_cua_sach() {
        let d = data("cua_chu_bep");
        let cap = arr(&d["cap"]);
        assert_eq!(cap.len(), 64);
        for c in cap {
            let (cua, chu) = (s(&c["cua"]), s(&c["chu"]));
            assert_eq!(sao(cua, chu)["han"], c["sao"], "{cua}{chu}");
            assert_eq!(s(&c["bep"]).len(), 8, "{cua}{chu}");
        }
        let thu_tu: Vec<&str> = arr(&d["thu_tu_bep"]).iter().map(s).collect();
        assert_eq!(thu_tu, GUA8);
        assert_eq!(arr(the_nha_tranh()).len(), 19);
    }

    #[test]
    fn cua_can_phong_khon_bep_can() {
        let r = cua_bep(&CuaBep {
            cua: "乾",
            chu: "坤",
            bep: Some("艮"),
            menh: Some("坎"),
        })
        .expect("đủ ba quẻ");
        assert_eq!(r["sao_chu"]["han"], "延年");
        assert_eq!(r["sao_bep"]["han"], "天乙");
        assert_eq!(r["cung_nhom"], true);
        assert_eq!(r["sach_noi"], "khen");
        assert_eq!(r["menh"]["xau"], json!(["乾", "艮", "坤", "兌"]));
        assert_eq!(r["menh"]["tot"], json!(["坎", "震", "巽", "離"]));
        let sai = CuaBep {
            cua: "x",
            chu: "坤",
            ..CuaBep::default()
        };
        assert!(cua_bep(&sai).is_err());
    }
}
