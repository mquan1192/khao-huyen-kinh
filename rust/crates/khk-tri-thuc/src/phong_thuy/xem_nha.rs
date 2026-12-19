//! `xem_nha`: gộp các bước Bát Trạch cho một căn nhà (người ở, hướng, cửa, bếp, phòng, thế đất,
//! trong nhà, thế nước), kèm cách sửa có sách và tục lệ (nhãn chưa có sách).

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::{
    SCHEMA, arr, bm_item, chep, cung_hop_le, cung_phuong, cung_vi, data, hanh_vi, khi, khi_ds,
    noi_hinh, phan_tu, quan_he, ring_sao, s, sao_du_nien, sao_json, the_dat, the_nuoc, toa_huong,
};
use crate::Loi;
use crate::py::truthy;

const TRUONG: [&str; 10] = [
    "nguoi", "huong", "cua", "bep", "phong", "the_dat", "noi_hinh", "the_nuoc", "ban_cong", "lay",
];

/// Những điều của căn nhà làm cách sửa, tục lệ hiện ra.
struct Trig {
    sao_xau: BTreeSet<&'static str>,
    bep_tot: bool,
    khac_nhom: bool,
    the_dat: BTreeSet<String>,
    noi_hinh: BTreeSet<String>,
}

impl Trig {
    fn tap(&self, src: &str) -> BTreeSet<String> {
        match src {
            "sao_xau" => self.sao_xau.iter().map(|x| (*x).to_string()).collect(),
            "the_dat" => self.the_dat.clone(),
            _ => self.noi_hinh.clone(),
        }
    }

    /// `_why`.
    fn why(&self, k: &Value) -> Vec<&'static str> {
        let mut why = Vec::new();
        if giao(k, "sao_xau", &self.tap("sao_xau")) {
            why.push("sao_xau");
        }
        if truthy(k.get("bep_tot")) && self.bep_tot {
            why.push("bep_tot");
        }
        if truthy(k.get("khac_nhom")) && self.khac_nhom {
            why.push("khac_nhom");
        }
        for src in ["the_dat", "noi_hinh"] {
            if giao(k, src, &self.tap(src)) {
                why.push(src);
            }
        }
        why
    }

    /// `_khop`: điều nào của căn nhà làm cách sửa này hiện ra.
    fn khop(&self, k: &Value) -> Map<String, Value> {
        let mut out = Map::new();
        for src in ["sao_xau", "the_dat", "noi_hinh"] {
            let t = self.tap(src);
            let v: BTreeSet<&str> = khi_ds(k, src)
                .into_iter()
                .filter(|x| t.contains(*x))
                .collect();
            if !v.is_empty() {
                out.insert(src.into(), json!(v));
            }
        }
        out
    }
}

fn giao(k: &Value, src: &str, t: &BTreeSet<String>) -> bool {
    khi_ds(k, src).iter().any(|x| t.contains(*x))
}

fn co<'a>(p: &'a Map<String, Value>, k: &str) -> Option<&'a Value> {
    p.get(k).filter(|v| !v.is_null())
}

fn ngu_hanh_ca(sao_hanh: &str, cung_hanh: &str) -> &'static Value {
    arr(&data("ngu_hanh")["ca"])
        .iter()
        .rfind(|c| c["sao"] == sao_hanh && c["cung"] == cung_hanh)
        .unwrap_or(&Value::Null)
}

const GHI_CHU_DAU: [&str; 2] = [
    "Xét theo Bát Trạch của Dương Trạch Thập Thư (dttt). Phái Huyền Không xét khác: xem phi tinh ở bước 4 (Thẩm Thị Huyền Không Học).",
    "Cửa mặc định ở mặt tiền, tức cùng phương với hướng nhà; cửa ở chỗ khác thì chọn lại phương của cửa.",
];
const GHI_CHU_BAN_CONG: &str = "Đang tính theo ban công: coi ban công là chỗ đón nắng gió thay cho cửa. Sách không nói về chung cư; đây là cách hiểu cho nhà ngày nay. (Suy luận từ dữ liệu hiện có.)";
const GHI_CHU_CUOI: [&str; 2] = [
    "Phương của cửa, bếp, phòng tính từ giữa nhà nhìn ra. (Suy luận từ dữ liệu hiện có: sách nói \"宅東北\" mà không nói đứng ở đâu.)",
    "KHK chỉ liệt kê điều sách nói, không cộng điểm và không kết luận nhà tốt hay xấu. Không thay cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu.",
];

/// `xem_nha`: danh sách điều sách nói về một căn (hop, ky, ghi) và cách sửa có sách.
///
/// # Errors
/// `INPUT_INVALID`, `FIELD_UNKNOWN`, `NGUOI_INVALID`, `CUNG_INVALID`, `LAY_INVALID`,
/// `BAN_CONG_INVALID`, `DEGREE_INVALID`, `CHON_INVALID`, `CHON_UNKNOWN`.
#[expect(
    clippy::too_many_lines,
    reason = "giữ một hàm như bản Python để dễ đối chiếu"
)]
pub fn xem_nha(p: &Value) -> Result<Value, Loi> {
    let Value::Object(p) = p else {
        return Err(Loi::ma("INPUT_INVALID", "đầu vào là một object"));
    };
    let mut extra: Vec<&str> = p
        .keys()
        .map(String::as_str)
        .filter(|k| !TRUONG.contains(k))
        .collect();
    if !extra.is_empty() {
        extra.sort_unstable();
        return Err(Loi::ma(
            "FIELD_UNKNOWN",
            format!("trường không dùng: {}", extra.join(", ")),
        ));
    }
    let nguoi = match p.get("nguoi") {
        Some(Value::Array(a)) if (1..=2).contains(&a.len()) => a,
        _ => {
            return Err(Loi::ma(
                "NGUOI_INVALID",
                "nguoi là danh sách 1 hoặc 2 cung mệnh, người đầu là chủ nhà",
            ));
        }
    };
    let nguoi: Vec<&str> = nguoi
        .iter()
        .map(|x| cung_hop_le(x, "nguoi"))
        .collect::<Result<_, _>>()?;
    let lay_v = p.get("lay").cloned().unwrap_or_else(|| json!("cua"));
    let Some(lay @ ("cua" | "ban_cong")) = lay_v.as_str() else {
        return Err(Loi::ma(
            "LAY_INVALID",
            "lay là cua (theo cửa căn hộ) hoặc ban_cong",
        ));
    };
    let theo_ban_cong = lay == "ban_cong";
    if theo_ban_cong && co(p, "ban_cong").is_none() {
        return Err(Loi::ma(
            "BAN_CONG_INVALID",
            "lay ban_cong thì phải có độ ban_cong",
        ));
    }
    if theo_ban_cong && co(p, "cua").is_some() {
        return Err(Loi::ma(
            "FIELD_UNKNOWN",
            "lay ban_cong thì không chọn cua: ban công thay cho cửa",
        ));
    }
    let null = Value::Null;
    let th = if theo_ban_cong {
        toa_huong(&p["ban_cong"])?
    } else {
        toa_huong(p.get("huong").unwrap_or(&null))?
    };
    let alt = if theo_ban_cong {
        co(p, "huong")
    } else {
        co(p, "ban_cong")
    };
    let bc = alt.map(toa_huong).transpose()?;
    let huong_g = s(&th["huong"]["que"]).to_string();
    let toa_g = s(&th["toa"]["que"]).to_string();
    let cua = match co(p, "cua") {
        Some(v) => cung_hop_le(v, "cua")?.to_string(),
        None => huong_g.clone(),
    };
    let bep = co(p, "bep").map(|v| cung_hop_le(v, "bep")).transpose()?;
    let phong = co(p, "phong")
        .map(|v| cung_hop_le(v, "phong"))
        .transpose()?;
    let td = the_dat(p.get("the_dat"))?;
    let nh = noi_hinh(p.get("noi_hinh"))?;
    let tw = the_nuoc(p.get("the_nuoc"))?;
    let bt = data("bo_tri");
    let hanh_cung = &data("ngu_hanh")["hanh_cung"];
    let ds_chon = |r: &Value| -> BTreeSet<String> {
        arr(&r["chon"]).iter().map(|x| s(x).to_string()).collect()
    };
    let mut muc: Vec<Value> = Vec::new();
    let mut trig = Trig {
        sao_xau: BTreeSet::new(),
        bep_tot: false,
        khac_nhom: false,
        the_dat: ds_chon(&td),
        noi_hinh: ds_chon(&nh),
    };

    let at = |muc: &mut Vec<Value>, trig: &mut Trig, cung: &str, g: &str, vai: &str, cho: &str| {
        let k = ring_sao(cung, g);
        let st = sao_du_nien(&k);
        let gh = s(&hanh_cung[g]);
        let sach = ngu_hanh_ca(st.4, gh);
        let ket_nh = if k == "伏" {
            Value::Null
        } else {
            super::ket_theo_sao(sach, &k)
        };
        let good = if cho == "bep" { !st.5 } else { st.5 };
        let loai = if cho == "toa" {
            "ghi"
        } else if good {
            "hop"
        } else {
            "ky"
        };
        muc.push(
            json!({"loai": loai, "nhom": "sao", "cho": cho, "vai": vai, "cung": g,
            "phuong": cung_phuong(g), "sao": sao_json(&k, &[("key", json!(k))]),
            "ngu_hanh": {"quan_he": quan_he(st.4, gh), "ket": ket_nh}}),
        );
        if cho == "bep" && st.5 {
            trig.bep_tot = true;
        } else if cho != "bep" && !st.5 && vai == "chu" {
            trig.sao_xau.insert(match cho {
                "cua" => "cua",
                "phong" => "o",
                _ => "cao",
            });
        }
    };

    let chu = nguoi[0];
    at(&mut muc, &mut trig, chu, &cua, "chu", "cua");
    at(&mut muc, &mut trig, chu, &toa_g, "chu", "toa");
    if let Some(b) = bep {
        at(&mut muc, &mut trig, chu, b, "chu", "bep");
    }
    for (i, c) in nguoi.iter().enumerate() {
        if let Some(ph) = phong {
            at(
                &mut muc,
                &mut trig,
                c,
                ph,
                if i == 0 { "chu" } else { "nguoi_2" },
                "phong",
            );
        }
    }
    if nguoi.len() == 2 {
        let nhom: Vec<&Value> = nguoi.iter().map(|c| &bt["cung"][*c]["nhom"]).collect();
        if nhom[0] != nhom[1] {
            trig.khac_nhom = true;
            let vc = &bt["vo_chong"][s(nhom[0])];
            muc.push(json!({"loai": "ghi", "nhom": "vo_chong", "ten": vc["ten"], "han": vc["han"], "dich": vc["dich"]}));
        }
    }
    let tr = arr(&bt["cung"][chu]["muc"])
        .iter()
        .find(|m| m["viec"] == "trach")
        .unwrap_or(&Value::Null);
    let ky: Vec<String> = match tr.get("ky") {
        Some(v) if truthy(Some(v)) => phan_tu(v),
        _ => Vec::new(),
    };
    if ky.contains(&huong_g) {
        muc.push(json!({"loai": "ky", "nhom": "trach", "ten": format!("Nhà mặt {}", cung_phuong(&huong_g)),
            "han": tr["han"], "dich": tr["dich"]}));
        trig.sao_xau.insert("cua");
    }
    for (src, r0) in [("the_dat", &td), ("noi_hinh", &nh), ("the_nuoc", &tw)] {
        let chosen = ds_chon(r0);
        for m in arr(&r0["muc"]) {
            if chosen.contains(s(&m["id"])) {
                let loai = match s(&m["loai"]) {
                    "cat" => "hop",
                    "hung" => "ky",
                    _ => "ghi",
                };
                muc.push(json!({"loai": loai, "nhom": src, "id": m["id"], "ten": m["viec"], "han": m["han"], "dich": m["dich"]}));
            }
        }
    }
    let mut sua = Vec::new();
    for c in arr(&data("cai_tao")["muc"]) {
        let k = khi(c);
        let why = trig.why(k);
        if !why.is_empty() {
            let mut x = chep(c, &["id", "ten", "han", "dich", "quyen", "muc_sach"]);
            for key in ["nay", "loai"] {
                if truthy(c.get(key)) {
                    x.insert(key.into(), c[key].clone());
                }
            }
            x.insert("vi_sao".into(), json!(why));
            x.insert("khop".into(), Value::Object(trig.khop(k)));
            sua.push(Value::Object(x));
        }
    }
    let dem: Map<String, Value> = ["hop", "ky", "ghi"]
        .iter()
        .map(|k| {
            (
                (*k).to_string(),
                json!(muc.iter().filter(|m| m["loai"] == *k).count()),
            )
        })
        .collect();
    let tl = data("tuc_le");
    let mut tuc: Vec<(bool, Value)> = Vec::new();
    for v in arr(&tl["muc"]) {
        let mut x = chep(v, &["id", "ten", "han", "tuc", "sach", "luu_y"]);
        let why = trig.why(khi(v));
        let co_why = !why.is_empty();
        x.insert("vi_sao".into(), json!(why));
        if v["id"] == "mau_menh" {
            let h0 = s(&hanh_cung[chu]);
            let me = super::SINH.iter().find(|x| x.1 == h0).map_or("", |x| x.0);
            x.insert(
                "goi_y".into(),
                json!(format!(
                    "Cung {} hành {}: tục chọn {} (hành {}) và {} (hành {} sinh {}).",
                    cung_vi(chu),
                    hanh_vi(h0),
                    s(&tl["mau_hanh"][h0]),
                    hanh_vi(h0),
                    s(&tl["mau_hanh"][me]),
                    hanh_vi(me),
                    hanh_vi(h0)
                )),
            );
        }
        tuc.push((co_why, Value::Object(x)));
    }
    tuc.sort_by_key(|(co_why, _)| !*co_why);
    let tw_chon = ds_chon(&tw);
    let mut boi = Vec::new();
    for m in arr(&data("boi_mach")["muc"]) {
        let k = khi(m);
        let why: Vec<&str> = [("the_dat", &trig.the_dat), ("the_nuoc", &tw_chon)]
            .iter()
            .filter(|(x, got)| giao(k, x, got))
            .map(|(x, _)| *x)
            .collect();
        if !why.is_empty() {
            let mut x = bm_item(m);
            x.insert("vi_sao".into(), json!(why));
            boi.push(Value::Object(x));
        }
    }
    let doi_chieu = bc.map_or(Value::Null, |bc| {
        let g = s(&bc["huong"]["que"]).to_string();
        let k = ring_sao(chu, &g);
        json!({"la": if theo_ban_cong { "cua" } else { "ban_cong" }, "goi": bc["goi"], "huong": bc["huong"],
            "toa": bc["toa"], "cung": g, "phuong": cung_phuong(&g), "sao": sao_json(&k, &[("key", json!(k))]),
            "ghi": "Chỉ để đối chiếu, không tính vào số điều hợp, kỵ."})
    });
    let mut ghi_chu: Vec<&str> = GHI_CHU_DAU.to_vec();
    if theo_ban_cong {
        ghi_chu.push(GHI_CHU_BAN_CONG);
    }
    ghi_chu.extend(GHI_CHU_CUOI);
    Ok(json!({
        "ok": true, "schema": SCHEMA, "toa_huong": {"goi": th["goi"], "huong": th["huong"], "toa": th["toa"]},
        "nguoi": nguoi.iter().map(|c| json!({"cung": c, "vi": cung_vi(c), "nhom": bt["cung"][*c]["nhom"]})).collect::<Vec<_>>(),
        "cua": cua, "bep": bep, "phong": phong, "muc": muc, "dem": dem, "cai_tao": sua, "boi_mach": boi,
        "tuc_le": {"nhan": tl["nhan"], "muc": tuc.into_iter().map(|x| x.1).collect::<Vec<_>>()},
        "lay": lay, "doi_chieu": doi_chieu, "ghi_chu": ghi_chu
    }))
}
