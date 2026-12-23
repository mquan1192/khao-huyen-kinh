//! Phong thủy: 24 sơn, Tam nguyên cửu vận, sao năm (Tử Bạch), Bát Trạch, phi tinh Huyền Không,
//! Thước Lỗ Ban. Khung tra cứu, không chấm nhà.
//!
//! Bản Rust của `phong_thuy.py`; dữ liệu là các tệp `du-lieu/tri-thuc/phong_thuy/*.yaml`
//! đã đổi sẵn sang JSON. Tên hàm giữ như bản Python để dễ đối chiếu.

mod cua_bep;
mod huyen_khong;
mod lo_ban;
mod xem_nha;

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

pub use cua_bep::{CuaBep, cua_bep, the_nha_tranh};
pub use huyen_khong::{phi_tinh, sao_thang};
pub use lo_ban::{thuoc_lo_ban, thuoc_lo_ban_bang};
pub use xem_nha::xem_nha;

use crate::Loi;
use crate::py::{py_floordiv, py_mod, round_n};

/// Mã schema của mọi kết quả phong thủy.
pub const SCHEMA: &str = "KHK_PHONG_THUY_V1";

const YUAN_EPOCH: i128 = 1504;
const YUAN: [(&str, &str); 3] = [
    ("上元", "Thượng nguyên"),
    ("中元", "Trung nguyên"),
    ("下元", "Hạ nguyên"),
];
const VAN_YEARS: i128 = 20;
const YUAN_NOTE: &str = "Tam nguyên 180 năm, mỗi nguyên 60 năm; Giáp Tý 1684 là Thượng nguyên (Hiệp Kỷ Biện Phương Thư quyển 8, Dương Trạch Thập Thư quyển 675), nên 1864 và 2044 cũng là Thượng nguyên.";
const VAN_NOTE: &str = "Mỗi nguyên chia 3 vận, mỗi vận 20 năm, cả vòng 9 vận ứng cửu tinh, theo Thẩm Thị Huyền Không Học (quyển 4: \"又分为三运，每运二十年…如同治三年甲子交上元\"). Một sách nói thẳng; các sách khác QMystic đã đọc chỉ nói tam nguyên 60 năm.";
const YEAR_NOTE: &str = "Năm phong thủy đổi ở Lập Xuân, không ở Tết: Hiệp Kỷ Biện Phương Thư và Ngọc Hạp Ký gọi Lập Xuân là lúc \"新舊歲官交承\". Sinh hay làm việc giữa Tết và Lập Xuân thì tính theo năm cũ. Hai sách cùng hiểu như vậy, nhưng không nói thẳng.";
const NIEN_NOTE: &str = "Sao năm vào trung cung rồi bay thuận theo Lạc thư: giữa, Càn, Đoài, Cấn, Ly, Khảm, Khôn, Chấn, Tốn (Hiệp Kỷ Biện Phương Thư quyển 8, Ngọc Hạp Ký). Giáp Tý Thượng nguyên Nhất Bạch, Trung nguyên Tứ Lục, Hạ nguyên Thất Xích; mỗi năm lùi một sao.";
/// Đường bay thuận của cửu tinh: giữa, Càn, Đoài, Cấn, Ly, Khảm, Khôn, Chấn, Tốn.
const LUO_PATH: [&str; 9] = ["中", "乾", "兌", "艮", "離", "坎", "坤", "震", "巽"];
const NIEN_EPOCH: i128 = 1684;
const NINE_STAR: [&str; 9] = [
    "Nhất Bạch",
    "Nhị Hắc",
    "Tam Bích",
    "Tứ Lục",
    "Ngũ Hoàng",
    "Lục Bạch",
    "Thất Xích",
    "Bát Bạch",
    "Cửu Tử",
];
const MIN_YEAR: i128 = 1504;
const MAX_YEAR: i128 = 2400;
/// Số Lạc thư → cung (chỉ số 0 không dùng).
const NUM_LUO: [&str; 10] = ["", "坎", "坤", "震", "巽", "中", "乾", "兌", "艮", "離"];
/// Tám quái theo vòng 乾坎艮震巽離坤兌 (bài 大遊年).
const GUA8: [&str; 8] = ["乾", "坎", "艮", "震", "巽", "離", "坤", "兌"];
/// Thứ tự in tám phương: 坎艮震巽離坤兌乾.
const THU_TU_PHUONG: [&str; 8] = ["坎", "艮", "震", "巽", "離", "坤", "兌", "乾"];
const LOAI_THE_DAT: [(&str, &str); 3] = [
    ("cat", "Sách nói tốt"),
    ("hung", "Sách nói kỵ"),
    ("ghi", "Sách nói tùy lúc"),
];

fn cung_vi(g: &str) -> &'static str {
    match g {
        "中" => "Trung cung",
        "乾" => "Càn",
        "兌" => "Đoài",
        "艮" => "Cấn",
        "離" => "Ly",
        "坎" => "Khảm",
        "坤" => "Khôn",
        "震" => "Chấn",
        _ => "Tốn",
    }
}

fn cung_phuong(g: &str) -> &'static str {
    match g {
        "中" => "Giữa",
        "乾" => "Tây Bắc",
        "兌" => "Tây",
        "艮" => "Đông Bắc",
        "離" => "Nam",
        "坎" => "Bắc",
        "坤" => "Tây Nam",
        "震" => "Đông",
        _ => "Đông Nam",
    }
}

fn luo_num(g: &str) -> usize {
    NUM_LUO.iter().position(|x| *x == g).unwrap_or(0)
}

fn sao(n: i128) -> &'static str {
    NINE_STAR[idx(n - 1, 9)]
}

/// `v % m` của Python với số dương `m`, làm chỉ số.
fn idx(v: i128, m: i128) -> usize {
    usize::try_from(v.rem_euclid(m)).expect("phần dư không âm, nhỏ hơn m")
}

pub(crate) fn data(ten: &str) -> &'static Value {
    &crate::du_lieu::phong_thuy()[ten]
}

fn arr(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

pub(crate) fn load_son() -> &'static [Value] {
    arr(&data("son24")["son"])
}

/// `load_nguon()`: sổ nguồn theo mã.
pub(crate) fn nguon(id: &str) -> &'static Value {
    arr(&data("nguon")["nguon"])
        .iter()
        .rfind(|n| n["id"] == id)
        .unwrap_or(&Value::Null)
}

fn loi_do(message: &str) -> Loi {
    Loi::ma("DEGREE_INVALID", message)
}

/// `_norm`: độ la bàn về [0, 360).
pub(crate) fn norm(deg: &Value) -> Result<f64, Loi> {
    let Value::Number(n) = deg else {
        return Err(loi_do("độ la bàn phải là số"));
    };
    let d = n.as_f64().ok_or_else(|| loi_do("độ la bàn phải là số"))?;
    if !d.is_finite() {
        return Err(loi_do("độ la bàn phải là số hữu hạn"));
    }
    Ok(py_mod(d, 360.0))
}

/// `son_at`: sơn chứa độ `d` (đã chuẩn hóa), độ lệch khỏi tâm sơn và sơn kề phía lệch.
fn son_at(d: f64) -> Result<Value, Loi> {
    let son = load_son();
    let k_f = py_floordiv(py_mod(d - 337.5, 360.0), 15.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "k trong 0..24 vì phần dư trong [0, 360)"
    )]
    let k = k_f as usize;
    let s0 = son
        .get(k)
        .ok_or_else(|| Loi::sap("IndexError: list index out of range"))?;
    let tam = s0["tam"].as_f64().unwrap_or_default();
    let off = py_mod(d - tam + 180.0, 360.0) - 180.0;
    let side = &son[(k + if off >= 0.0 { 1 } else { 23 }) % 24];
    let mut out = s0.as_object().cloned().unwrap_or_default();
    out.insert("do".into(), json!(round_n(d, 2)));
    out.insert("lech".into(), json!(round_n(off, 2)));
    out.insert("ke".into(), json!({"han": side["han"], "vi": side["vi"]}));
    Ok(Value::Object(out))
}

/// `toa_huong`: hướng là phía mặt nhà nhìn ra; tọa là phía sau lưng, đối 180 độ.
///
/// # Errors
/// `DEGREE_INVALID` khi độ không phải số hữu hạn.
pub fn toa_huong(huong_deg: &Value) -> Result<Value, Loi> {
    let d = norm(huong_deg)?;
    let h = son_at(d)?;
    let t = son_at(py_mod(d + 180.0, 360.0))?;
    Ok(json!({
        "ok": true, "schema": SCHEMA, "goi": format!("Tọa {} hướng {}", s(&t["vi"]), s(&h["vi"])),
        "huong": h, "toa": t,
        "ghi_chu": [
            "Mỗi quái quản 3 sơn, 24 sơn chia đều mỗi sơn 15 độ, Tý ở giữa chính Bắc (Hiệp Kỷ Biện Phương Thư quyển 33, quyển 12).",
            "Độ đo bằng la bàn theo Bắc từ, đọc ở vòng Chính châm (正針) như Hiệp Kỷ Biện Phương Thư dặn khi định hướng; QMystic không tự đổi sang Bắc thật.",
            "Khi độ nằm sát ranh hai sơn, đo lại ở vài chỗ trong nhà; trang chưa tính kiêm hướng (hướng nằm giữa hai sơn)."]
    }))
}

/// `van_of`: Tam nguyên, vận, sao năm, linh thần chính thần của năm `year`.
///
/// # Errors
/// `YEAR_INVALID` khi không phải số nguyên, `YEAR_OUT_OF_RANGE` ngoài 1504–2400.
pub fn van_of(year: &Value) -> Result<Value, Loi> {
    let y = nam_hop_le(year)?;
    let k = (y - YUAN_EPOCH).rem_euclid(180);
    let (yi, n) = (k / 60, k % 60);
    let van = yi * 3 + n / VAN_YEARS + 1;
    let start = y - k % VAN_YEARS;
    let yuan = YUAN[idx(yi, 3)];
    Ok(json!({
        "ok": true, "schema": SCHEMA, "nam": year,
        "nguyen": {"han": yuan.0, "vi": yuan.1, "tu": json_int(y - n), "den": json_int(y - n + 59)},
        "van": {"so": json_int(van), "sao": sao(van), "tu": json_int(start), "den": json_int(start + VAN_YEARS - 1)},
        "nien": nien_tinh(y), "linh_chinh": linh_chinh(van, y - start),
        "ghi_chu": [YUAN_NOTE, VAN_NOTE, YEAR_NOTE, NIEN_NOTE]
    }))
}

fn nam_hop_le(year: &Value) -> Result<i128, Loi> {
    let y = crate::py::int(year).ok_or_else(|| Loi::ma("YEAR_INVALID", "năm phải là số nguyên"))?;
    if !(MIN_YEAR..=MAX_YEAR).contains(&y) {
        return Err(Loi::ma(
            "YEAR_OUT_OF_RANGE",
            format!("năm phải trong {MIN_YEAR}–{MAX_YEAR}"),
        ));
    }
    Ok(y)
}

/// Số nguyên trong khoảng `i64` (mọi số ở đây đều nhỏ).
fn json_int(v: i128) -> Value {
    i64::try_from(v).map_or(Value::Null, Value::from)
}

fn o_cung(n: usize) -> Value {
    let g = NUM_LUO[n];
    json!({"so": n, "sao": NINE_STAR[n - 1], "cung": g, "vi": cung_vi(g), "phuong": cung_phuong(g)})
}

/// `linh_chinh`: chính thần, linh thần của một vận (tttkh quyển 1). `nam_thu` tính từ 0.
fn linh_chinh(van: i128, nam_thu: i128) -> Value {
    let chinh: usize = if van == 5 {
        if nam_thu < VAN_YEARS / 2 { 2 } else { 8 }
    } else {
        usize::try_from(van).unwrap_or(0)
    };
    let linh = 10 - chinh;
    let mut giai = format!(
        "Vận {van}: phương {} là phương chính thần, sách nói hợp đất cao, đất đặc; phương {} là phương linh thần, sách nói hợp chỗ thấp, có nước.",
        cung_phuong(NUM_LUO[chinh]),
        cung_phuong(NUM_LUO[linh])
    );
    if van == 5 {
        giai.push_str(" Vận 5 không có phương riêng nên gửi ở Khôn mười năm đầu, ở Cấn mười năm sau. Quyển 5 nói chi tiết hơn: linh thần là sơn Tuất, Sửu rồi Thìn, Mùi; QMystic tính theo quyển 1.");
    }
    json!({"van": json_int(van), "chinh": o_cung(chinh), "linh": o_cung(linh), "gui": van == 5, "giai": giai,
           "ghi": "Theo Thẩm Thị Huyền Không Học quyển 1, một sách. Câu về đất cao và nước là lời án của người soạn lại sách."})
}

fn chin_cung(so: i128) -> Vec<Value> {
    LUO_PATH
        .iter()
        .zip(0_i128..)
        .map(|(c, i)| {
            let n = (so - 1 + i).rem_euclid(9);
            json!({"cung": c, "vi": cung_vi(c), "phuong": cung_phuong(c), "so": json_int(n + 1), "sao": NINE_STAR[idx(n, 9)]})
        })
        .collect()
}

/// `nien_tinh`: sao năm (Tử Bạch) vào trung cung và cửu cung bay thuận.
fn nien_tinh(year: i128) -> Value {
    let mut so = (1 - (year - NIEN_EPOCH)).rem_euclid(9);
    if so == 0 {
        so = 9;
    }
    json!({"so": json_int(so), "sao": sao(so), "cung": chin_cung(so)})
}

/// `_ids`: danh sách mã mục người dùng chọn, kiểm có trong `ids`.
fn ids_chon<'a>(chon: Option<&'a Value>, ids: &[&str]) -> Result<Vec<&'a str>, Loi> {
    let Some(v) = chon.filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let ds: Option<Vec<&str>> = v
        .as_array()
        .and_then(|a| a.iter().map(Value::as_str).collect());
    let ds = ds.ok_or_else(|| Loi::ma("CHON_INVALID", "chon là danh sách mã mục"))?;
    let lost: BTreeSet<&str> = ds.iter().copied().filter(|x| !ids.contains(x)).collect();
    if !lost.is_empty() {
        return Err(Loi::ma(
            "CHON_UNKNOWN",
            format!(
                "mã mục không có: {}",
                lost.into_iter().collect::<Vec<_>>().join(", ")
            ),
        ));
    }
    Ok(ds)
}

fn muc_ids(d: &'static Value) -> Vec<&'static str> {
    arr(&d["muc"]).iter().map(|m| s(&m["id"])).collect()
}

fn chon_khop(d: &'static Value, chon: &[&str]) -> Vec<&'static Value> {
    arr(&d["muc"])
        .iter()
        .filter(|m| chon.contains(&s(&m["id"])))
        .collect()
}

fn loai_the_dat() -> Value {
    Value::Object(
        LOAI_THE_DAT
            .iter()
            .map(|(k, v)| ((*k).to_string(), json!(v)))
            .collect(),
    )
}

fn dem_loai(hit: &[&Value]) -> Value {
    Value::Object(
        LOAI_THE_DAT
            .iter()
            .map(|(k, _)| {
                (
                    (*k).to_string(),
                    json!(hit.iter().filter(|m| m["loai"] == *k).count()),
                )
            })
            .collect(),
    )
}

fn chon_ra(hit: &[&Value]) -> Value {
    Value::Array(hit.iter().map(|m| m["id"].clone()).collect())
}

fn nhom_ra(d: &Value) -> Value {
    Value::Array(
        arr(&d["nhom"])
            .iter()
            .map(|g| json!({"key": g["key"], "ten": g["ten"], "ghi": g.get("ghi").cloned().unwrap_or(Value::Null)}))
            .collect(),
    )
}

fn chep(m: &Value, keys: &[&str]) -> Map<String, Value> {
    keys.iter()
        .map(|k| ((*k).to_string(), m[*k].clone()))
        .collect()
}

fn nguon_sach(d: &Value) -> Value {
    json!({"id": d["nguon"], "quyen": d["quyen"], "muc": d["muc_sach"]})
}

const KHONG_CHAM: &str =
    "QMystic chỉ đếm số câu sách khớp, không cộng thành điểm và không kết luận nhà tốt hay xấu.";

/// `the_dat`: bảng kiểm thế đất (dttt, 論宅外形第一). Chỉ đếm, không chấm điểm.
///
/// # Errors
/// `CHON_INVALID`, `CHON_UNKNOWN`.
pub fn the_dat(chon: Option<&Value>) -> Result<Value, Loi> {
    let d = data("the_dat");
    let chon = ids_chon(chon, &muc_ids(d))?;
    let hit = chon_khop(d, &chon);
    let tu_linh: Vec<&str> = arr(&d["muc"])
        .iter()
        .filter(|m| m["nhom"] == "tu_linh")
        .map(|m| s(&m["id"]))
        .collect();
    Ok(json!({
        "ok": true, "schema": SCHEMA, "nguon": nguon_sach(d), "loai": loai_the_dat(), "nhom": nhom_ra(d),
        "muc": arr(&d["muc"]).iter().map(|m| Value::Object(chep(m, &["id", "nhom", "loai", "han", "viec", "dich"]))).collect::<Vec<_>>(),
        "chon": chon_ra(&hit), "dem": dem_loai(&hit),
        "du_tu_linh": !tu_linh.is_empty() && tu_linh.iter().all(|x| chon.contains(x)),
        "ghi_chu": ["Câu sách theo Dương Trạch Thập Thư quyển 675, mục 論宅外形第一; chỉ một sách, chưa đối chiếu sách thứ hai.",
                    "Trước, sau, trái, phải tính khi đứng trong nhà nhìn ra cửa chính. (Cách hiểu của trang: sách không nói đứng ở đâu.)",
                    KHONG_CHAM]
    }))
}

/// `the_nuoc`: bảng kiểm thế nước đồng bằng (Thủy Long Kinh). Chỉ đếm.
///
/// # Errors
/// `CHON_INVALID`, `CHON_UNKNOWN`.
pub fn the_nuoc(chon: Option<&Value>) -> Result<Value, Loi> {
    let d = data("the_nuoc");
    let chon = ids_chon(chon, &muc_ids(d))?;
    let hit = chon_khop(d, &chon);
    let muc: Vec<Value> = arr(&d["muc"])
        .iter()
        .map(|m| {
            let mut x = chep(
                m,
                &[
                    "id", "nhom", "loai", "han", "viec", "dich", "quyen", "muc_sach",
                ],
            );
            let ng = s(&m["nguon"]);
            x.insert("nguon".into(), json!({"id": ng, "vi": nguon(ng)["vi"]}));
            Value::Object(x)
        })
        .collect();
    Ok(json!({
        "ok": true, "schema": SCHEMA, "loai": loai_the_dat(), "nhom": nhom_ra(d), "muc": muc,
        "chon": chon_ra(&hit), "dem": dem_loai(&hit),
        "ghi_chu": ["Câu sách theo Thủy Long Kinh quyển 671 (bài 自然水法 và lời các hình), thêm Quản Thị Địa Lý Chỉ Mông quyển 663 và Táng Kinh Dực quyển 670; mỗi sách mới có một bản chép.",
                    "Thủy Long Kinh nói cho đất đồng bằng lấy nước làm mạch (平洋只以水為龍), chung cho nhà ở và mộ. QMystic chỉ dùng cho nhà ở và đã bỏ phần đoán về con trưởng, con út, đỗ đạt.",
                    KHONG_CHAM]
    }))
}

/// `noi_hinh`: bảng kiểm trong nhà (dttt thiên 8). Chỉ đếm câu khớp.
///
/// # Errors
/// `CHON_INVALID`, `CHON_UNKNOWN`.
pub fn noi_hinh(chon: Option<&Value>) -> Result<Value, Loi> {
    let d = data("noi_hinh");
    let chon = ids_chon(chon, &muc_ids(d))?;
    let hit = chon_khop(d, &chon);
    Ok(json!({
        "ok": true, "schema": SCHEMA, "nguon": nguon_sach(d), "loai": loai_the_dat(), "nhom": nhom_ra(d),
        "muc": arr(&d["muc"]).iter().map(|m| Value::Object(chep(m, &["id", "nhom", "loai", "han", "viec", "dich"]))).collect::<Vec<_>>(),
        "chon": chon_ra(&hit), "dem": dem_loai(&hit),
        "ghi_chu": ["Câu sách theo Dương Trạch Thập Thư quyển 677, thiên 論宅內形第八; chỉ một sách, chưa đối chiếu sách thứ hai.", KHONG_CHAM]
    }))
}

const BM_KEYS: [&str; 8] = ["id", "nhom", "ten", "han", "dich", "goc", "ban", "muc_sach"];

fn khi(m: &Value) -> &Value {
    match m.get("khi") {
        Some(v) if crate::py::truthy(Some(v)) => v,
        _ => &Value::Null,
    }
}

/// `(m.get("khi") or {}).get(src) or []` dưới dạng danh sách chuỗi.
fn khi_ds<'a>(k: &'a Value, src: &str) -> Vec<&'a str> {
    match k.get(src) {
        Some(v) if crate::py::truthy(Some(v)) => arr(v).iter().map(s).collect(),
        _ => Vec::new(),
    }
}

fn khi_list(k: &Value, src: &str) -> Value {
    match k.get(src) {
        Some(v) if crate::py::truthy(Some(v)) => Value::Array(arr(v).to_vec()),
        _ => json!([]),
    }
}

/// `_bm_item`: một câu sách bồi mạch.
fn bm_item(m: &Value) -> Map<String, Value> {
    let mut x = chep(m, &BM_KEYS);
    let ng = s(&m["nguon"]);
    x.insert(
        "nguon".into(),
        json!({"id": ng, "vi": nguon(ng)["vi"], "han": nguon(ng)["han"]}),
    );
    let k = khi(m);
    x.insert("the_dat".into(), khi_list(k, "the_dat"));
    x.insert("the_nuoc".into(), khi_list(k, "the_nuoc"));
    for key in ["quyen", "nay", "di_ban"] {
        if crate::py::truthy(m.get(key)) {
            x.insert(key.into(), m[key].clone());
        }
    }
    x
}

/// `boi_mach`: bồi bổ và giữ mạch. `chon` là các mục thế đất đã bấm, `nuoc` các mục thế nước.
///
/// # Errors
/// `CHON_INVALID`, `CHON_UNKNOWN`.
#[expect(
    clippy::many_single_char_names,
    reason = "giữ tên biến như bản Python để dễ đối chiếu"
)]
pub fn boi_mach(chon: Option<&Value>, nuoc: Option<&Value>) -> Result<Value, Loi> {
    let d = data("boi_mach");
    let chon: BTreeSet<&str> = ids_chon(chon, &muc_ids(data("the_dat")))?
        .into_iter()
        .collect();
    let nuoc: BTreeSet<&str> = ids_chon(nuoc, &muc_ids(data("the_nuoc")))?
        .into_iter()
        .collect();
    let mut muc = Vec::new();
    let mut dem = 0;
    for m in arr(&d["muc"]) {
        let mut x = bm_item(m);
        let k = khi(m);
        let a: BTreeSet<&str> = khi_ds(k, "the_dat").into_iter().collect();
        let b: BTreeSet<&str> = khi_ds(k, "the_nuoc").into_iter().collect();
        let lq: Vec<&str> = a
            .intersection(&chon)
            .chain(b.intersection(&nuoc))
            .copied()
            .collect();
        if !lq.is_empty() {
            dem += 1;
        }
        x.insert("lien_quan".into(), json!(lq));
        muc.push(Value::Object(x));
    }
    let tt = &d["truyen_thuyet"];
    Ok(json!({
        "ok": true, "schema": SCHEMA,
        "goc": {"duong": "Sách nói cho nhà ở", "am": "Sách nói cho mộ phần, QMystic chỉ lấy phần nguyên lý", "chung": "Sách nói chung cho thế đất"},
        "nhom": arr(&d["nhom"]).iter().map(|g| json!({"key": g.get("key"), "ten": g.get("ten"), "ghi": g.get("ghi")})).collect::<Vec<_>>(),
        "muc": muc, "dem_lien_quan": dem,
        "truyen_thuyet": {"nhan": tt["nhan"], "muc": arr(&tt["muc"]).iter().map(|v| Value::Object(chep(v, &["id", "ten", "han", "ke", "sach", "luu_y"]))).collect::<Vec<_>>()},
        "ghi_chu": ["Câu sách lấy từ chín bộ sách cổ, phần lớn mới có một bản chép trên Wikisource; mục nào đã so hai bản thì ghi rõ.",
                    "Nhiều câu gốc là sách nói về mộ phần. QMystic chỉ lấy phần nguyên lý dùng được cho đất ở, không chấm huyệt và không hướng dẫn đặt mộ.",
                    "Dòng \"Nhà ngày nay\" là cách hiểu của trang.",
                    "Trấn yểm, khai mở long mạch: sách đã đọc không dạy cách làm, nên QMystic chỉ ghi là truyền thuyết."]
    }))
}

/// `_cung`: một chữ trong 乾坎艮震巽離坤兌.
fn cung_hop_le<'a>(v: &'a Value, field: &str) -> Result<&'a str, Loi> {
    match v.as_str() {
        Some(c) if c.chars().count() == 1 && GUA8.contains(&c) => Ok(c),
        _ => Err(Loi::ma(
            "CUNG_INVALID",
            format!("{field} là một trong 乾 坎 艮 震 巽 離 坤 兌"),
        )),
    }
}

/// `bo_tri`: lời sách dặn bố trí nhà cho người có cung mệnh `cung`.
///
/// # Errors
/// `CUNG_INVALID`.
pub fn bo_tri(cung: &Value) -> Result<Value, Loi> {
    let cung = cung_hop_le(cung, "cung")?;
    let d = data("bo_tri");
    let c = &d["cung"][cung];
    let mut muc = Vec::new();
    for m in arr(&c["muc"]) {
        let viec = s(&m["viec"]);
        let mut row =
            json!({"viec": viec, "ten": d["viec"][viec], "han": m["han"], "dich": m["dich"]});
        if crate::py::truthy(m.get("phuong")) {
            let ph = phan_tu(&m["phuong"]);
            let sao: Vec<Value> = arr(&m["sao"]).to_vec();
            row["phuong"] = Value::Array(
                ph.iter()
                    .zip(sao)
                    .map(|(g, st)| json!({"cung": g, "vi": cung_vi(g), "phuong": cung_phuong(g), "sao": st}))
                    .collect(),
            );
        }
        if crate::py::truthy(m.get("ky")) {
            row["ky"] = Value::Array(
                phan_tu(&m["ky"])
                    .iter()
                    .map(|g| json!({"cung": g, "vi": cung_vi(g), "phuong": cung_phuong(g)}))
                    .collect(),
            );
        }
        if crate::py::truthy(m.get("ghi")) {
            row["ghi"] = m["ghi"].clone();
        }
        muc.push(row);
    }
    Ok(json!({
        "ok": true, "schema": SCHEMA, "cung": cung, "vi": cung_vi(cung), "nhom": c["nhom"], "quyet": c["quyet"],
        "nguon": nguon_sach(d), "muc": muc,
        "nguyen_tac": arr(&d["nguyen_tac"]).iter().map(|x| Value::Object(chep(x, &["id", "han", "dich"]))).collect::<Vec<_>>(),
        "vo_chong": d["vo_chong"],
        "ghi_chu": ["Lời sách theo Dương Trạch Thập Thư quyển 675, thiên 論福元第二; chỉ một sách, chưa đối chiếu sách thứ hai.",
                    "Sách viết cho nhà có sân, nhiều dãy: \"dãy phía nam\" là dãy nhà nằm ở phía nam của sân. (Cách hiểu của trang: sách không định nghĩa.)",
                    "Áp cho nhà ống, chung cư ngày nay là cách hiểu của người đọc; QMystic chỉ chép và dịch lời sách, không kết luận nhà tốt hay xấu."]
    }))
}

/// Duyệt một chuỗi (từng chữ) hoặc một danh sách chuỗi như vòng `for` của Python.
fn phan_tu(v: &Value) -> Vec<String> {
    match v {
        Value::String(x) => x.chars().map(String::from).collect(),
        Value::Array(a) => a.iter().map(|x| s(x).to_string()).collect(),
        _ => Vec::new(),
    }
}

/// Tám sao du niên: (khóa, Hán, Việt, cửu tinh, hành, tốt).
const SAO: [(&str, &str, &str, &str, &str, bool); 8] = [
    ("生", "生氣", "Sinh Khí", "Tham Lang", "木", true),
    ("天", "天乙", "Thiên Ất", "Cự Môn", "土", true),
    ("延", "延年", "Diên Niên", "Vũ Khúc", "金", true),
    ("伏", "伏位", "Phục Vị", "Phụ Bật", "木", true),
    ("禍", "禍害", "Họa Hại", "Lộc Tồn", "土", false),
    ("六", "六煞", "Lục Sát", "Văn Khúc", "水", false),
    ("五", "五鬼", "Ngũ Quỷ", "Liêm Trinh", "火", false),
    ("絕", "絕命", "Tuyệt Mệnh", "Phá Quân", "金", false),
];

fn sao_du_nien(
    k: &str,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    bool,
) {
    SAO.iter().copied().find(|x| x.0 == k).unwrap_or(SAO[3])
}

/// `SAO[k]` (không kèm khóa) dưới dạng JSON, có thêm `key` khi `voi_key`.
fn sao_json(k: &str, them: &[(&str, Value)]) -> Value {
    let (_, han, vi, cuu, hanh, tot) = sao_du_nien(k);
    let mut o = Map::new();
    for (a, b) in them {
        o.insert((*a).to_string(), b.clone());
    }
    o.insert("han".into(), json!(han));
    o.insert("vi".into(), json!(vi));
    o.insert("cuu".into(), json!(cuu));
    o.insert("hanh".into(), json!(hanh));
    o.insert("tot".into(), json!(tot));
    Value::Object(o)
}

fn hanh_vi(h: &str) -> &'static str {
    match h {
        "木" => "Mộc",
        "火" => "Hỏa",
        "土" => "Thổ",
        "金" => "Kim",
        _ => "Thủy",
    }
}

/// Hành sinh: 木→火→土→金→水→木 (thứ tự khóa như bảng `SINH` của Python).
const SINH: [(&str, &str); 5] = [
    ("木", "火"),
    ("火", "土"),
    ("土", "金"),
    ("金", "水"),
    ("水", "木"),
];

fn sinh(h: &str) -> &'static str {
    SINH.iter().find(|x| x.0 == h).map_or("", |x| x.1)
}

fn khac(h: &str) -> &'static str {
    match h {
        "木" => "土",
        "土" => "水",
        "水" => "火",
        "火" => "金",
        _ => "木",
    }
}

fn quan_he(sao_hanh: &str, cung_hanh: &str) -> &'static str {
    if sao_hanh == cung_hanh {
        "ty_hoa"
    } else if sinh(sao_hanh) == cung_hanh {
        "sao_sinh_cung"
    } else if sinh(cung_hanh) == sao_hanh {
        "cung_sinh_sao"
    } else if khac(sao_hanh) == cung_hanh {
        "sao_khac_cung"
    } else {
        "cung_khac_sao"
    }
}

/// `_ring`: sao du niên của tám phương cho người cung `cung`, theo câu quyết trong `bo_tri.yaml`.
fn ring(cung: &str) -> Vec<(&'static str, String)> {
    let q: Vec<char> = s(&data("bo_tri")["cung"][cung]["quyet"]).chars().collect();
    let i = GUA8.iter().position(|g| *g == cung).unwrap_or(0);
    let mut out = vec![(GUA8[i], "伏".to_string())];
    for k in 0..7 {
        out.push((
            GUA8[(i + k + 1) % 8],
            q.get(k + 1).map_or_default(char::to_string),
        ));
    }
    out
}

fn ring_sao(cung: &str, g: &str) -> String {
    ring(cung)
        .into_iter()
        .find(|x| x.0 == g)
        .map_or_default(|x| x.1)
}

/// Ca của bài 五行生剋訣 cho (hành sao, hành phương).
fn ca_ngu_hanh(sao_hanh: &str, cung_hanh: &str) -> &'static Value {
    arr(&data("ngu_hanh")["ca"])
        .iter()
        .rfind(|c| c["sao"] == sao_hanh && c["cung"] == cung_hanh)
        .unwrap_or(&Value::Null)
}

/// `c.get("theo_sao", {}).get(k, c["ket"])`.
fn ket_theo_sao(c: &Value, k: &str) -> Value {
    match c.get("theo_sao") {
        Some(Value::Object(m)) => m.get(k).cloned().unwrap_or_else(|| c["ket"].clone()),
        Some(_) => Value::Null,
        None => c["ket"].clone(),
    }
}

/// `ngu_hanh`: tám phương của người cung `cung`: sao gì, hành gì, sách 五行生剋訣 nói sao.
///
/// # Errors
/// `CUNG_INVALID`.
pub fn ngu_hanh(cung: &Value) -> Result<Value, Loi> {
    let cung = cung_hop_le(cung, "cung")?;
    let d = data("ngu_hanh");
    let mut r = ring(cung);
    r.sort_by_key(|x| THU_TU_PHUONG.iter().position(|g| *g == x.0));
    let mut rows = Vec::new();
    for (g, k) in &r {
        let st = sao_du_nien(k);
        let gh = s(&d["hanh_cung"][*g]);
        let qh = quan_he(st.4, gh);
        let mut row = json!({"cung": g, "vi": cung_vi(g), "phuong": cung_phuong(g), "hanh_cung": gh, "hanh_cung_vi": hanh_vi(gh),
            "sao": sao_json(k, &[("key", json!(k))]), "quan_he": qh, "quan_he_vi": d["quan_he"][qh]});
        row["sao"]["hanh_vi"] = json!(hanh_vi(st.4));
        let c = ca_ngu_hanh(st.4, gh);
        if k == "伏" {
            row["sach"] = Value::Null;
        } else {
            let mut sach = json!({"ket": ket_theo_sao(c, k), "han": c["han"], "dich": c["dich"]});
            if crate::py::truthy(c.get("han_them")) {
                sach["han_them"] = c["han_them"].clone();
            }
            row["sach"] = sach;
        }
        rows.push(row);
    }
    Ok(json!({
        "ok": true, "schema": SCHEMA, "cung": cung, "vi": cung_vi(cung), "hanh": d["hanh_cung"][cung],
        "nguon": nguon_sach(d), "tong": d["tong"], "phuong": rows,
        "ghi_chu": ["Lời sách theo bài 五行生剋訣, Dương Trạch Thập Thư quyển 676; chỉ một sách, chưa đối chiếu sách thứ hai.",
                    "Bài này không nói riêng cho Phục Vị; QMystic để trống, không tự suy ra."]
    }))
}

/// 24 sơn (để vẽ vòng la bàn): `han`, `vi`, `tam`, `que`, `que_vi`.
pub fn son() -> Value {
    Value::Array(
        load_son()
            .iter()
            .map(|x| Value::Object(chep(x, &["han", "vi", "tam", "que", "que_vi"])))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{toa_huong, van_of};

    #[test]
    fn toa_nham_huong_binh() {
        let r = toa_huong(&json!(172)).expect("độ hợp lệ");
        assert_eq!(r["goi"], "Tọa Nhâm hướng Bính");
        for (deg, son, ke) in [
            (json!(0), "子", "癸"),
            (json!(7.49), "子", "癸"),
            (json!(7.5), "癸", "子"),
            (json!(352.49), "壬", "子"),
            (json!(-10), "壬", "子"),
            (json!(720.0), "子", "癸"),
        ] {
            let r = toa_huong(&deg).expect("độ hợp lệ");
            assert_eq!(r["huong"]["han"], son);
            assert_eq!(r["huong"]["ke"]["han"], ke);
        }
    }

    #[test]
    fn van_theo_tam_nguyen() {
        for (y, han, van, tu, den) in [
            (1864, "上元", 1, 1864, 1883),
            (2004, "下元", 8, 2004, 2023),
            (2043, "下元", 9, 2024, 2043),
            (2044, "上元", 1, 2044, 2063),
        ] {
            let r = van_of(&json!(y)).expect("năm hợp lệ");
            assert_eq!(r["nguyen"]["han"], han);
            assert_eq!(r["van"]["so"], van);
            assert_eq!(
                (r["van"]["tu"].clone(), r["van"]["den"].clone()),
                (json!(tu), json!(den))
            );
        }
        assert!(van_of(&json!(true)).is_err());
        assert!(van_of(&json!(1503)).is_err());
    }
}
