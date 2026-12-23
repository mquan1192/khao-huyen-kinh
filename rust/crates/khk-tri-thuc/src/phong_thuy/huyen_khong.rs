//! Huyền Không phi tinh theo Thẩm Thị Huyền Không Học (tttkh), dữ liệu ở `huyen_khong.yaml`;
//! sao tháng (月紫白). Bản Rust của phần `phi_tinh` trong `phong_thuy.py`.

use std::collections::HashMap;
use std::sync::OnceLock;

use khk_lich::thoi_gian::US_PER_SEC;
use serde_json::{Map, Value, json};

use super::{
    LUO_PATH, NUM_LUO, SCHEMA, VAN_YEARS, arr, chin_cung, cung_phuong, cung_vi, data, idx,
    json_int, linh_chinh, load_son, luo_num, nguon, s, sao,
};
use crate::Loi;
use crate::py::repr_float;

/// Bảng dựng từ 24 sơn: ba sơn của mỗi cung, vị trí của mỗi sơn, các sơn dương, sao thế.
struct Bang {
    /// `pal[n]`: ba sơn (theo thứ tự địa, thiên, nhân nguyên) của cung số `n`.
    pal: [[char; 3]; 10],
    /// Sơn → (số cung, vị trí 0..3).
    loc: HashMap<char, (usize, usize)>,
    duong: Vec<char>,
    the_sao: HashMap<char, i128>,
    vi: HashMap<char, String>,
}

fn hk() -> &'static Value {
    data("huyen_khong")
}

fn bang() -> &'static Bang {
    static B: OnceLock<Bang> = OnceLock::new();
    B.get_or_init(|| {
        let son = load_son();
        let mut pal = [[' '; 3]; 10];
        for i in (0..24).step_by(3) {
            let n = luo_num(s(&son[i]["que"]));
            for k in 0..3 {
                pal[n][k] = s(&son[i + k]["han"]).chars().next().unwrap_or(' ');
            }
        }
        let mut loc = HashMap::new();
        for (n, chars) in pal.iter().enumerate() {
            if n == 0 || n == 5 {
                continue;
            }
            for (k, c) in chars.iter().enumerate() {
                loc.insert(*c, (n, k));
            }
        }
        let nl = &hk()["nguyen_long"];
        let duong = ["thien", "nhan", "dia"]
            .iter()
            .flat_map(|x| s(&nl[*x]["duong"]).chars())
            .collect();
        let the_sao = hk()["the_quai_sao"]["sao"].as_object().map_or_default(|m| {
            m.iter()
                .filter_map(|(k, v)| Some((k.chars().next()?, i128::from(v.as_i64()?))))
                .collect()
        });
        let vi = son
            .iter()
            .filter_map(|x| Some((s(&x["han"]).chars().next()?, s(&x["vi"]).to_string())))
            .collect();
        Bang {
            pal,
            loc,
            duong,
            the_sao,
            vi,
        }
    })
}

/// Chiều bay của cửu tinh.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Chieu {
    /// Giữa, Càn, Đoài, Cấn, Ly, Khảm, Khôn, Chấn, Tốn.
    Thuan,
    /// Ngược lại.
    Nghich,
}

/// Có dùng sao thế (thế quái) khi lập bàn hay không.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SaoThe {
    Dung,
    Khong,
}

/// `_bay`: số ở ô giữa rồi bay thuận hoặc nghịch: cung số n nhận số nào (chỉ số 1..=9).
fn bay(center: i128, chieu: Chieu) -> [i128; 10] {
    let mut out = [0; 10];
    for (n, o) in (1_i128..=9).zip(out.iter_mut().skip(1)) {
        let buoc = if chieu == Chieu::Thuan { n - 5 } else { 5 - n };
        *o = (center - 1 + buoc).rem_euclid(9) + 1;
    }
    out
}

#[derive(Clone)]
struct Tinh {
    den: i128,
    vao: i128,
    chieu: Chieu,
    theo: char,
    ban: [i128; 10],
}

impl Tinh {
    fn di(&self) -> &'static str {
        if self.chieu == Chieu::Thuan {
            "thuan"
        } else {
            "nghich"
        }
    }

    /// `{den, vao, di, theo}`.
    fn json(&self) -> Value {
        json!({"den": json_int(self.den), "vao": json_int(self.vao), "di": self.di(), "theo": self.theo.to_string()})
    }

    /// `{den, vao, di, theo, doi}` (phần thế quái).
    fn json_the(&self) -> Value {
        let mut o = self.json();
        o["doi"] = json!(self.vao != self.den);
        o
    }
}

#[derive(Clone)]
struct Ban {
    son: char,
    huong: char,
    cung_son: usize,
    cung_huong: usize,
    #[expect(
        clippy::struct_field_names,
        reason = "tên trường như khóa `van_ban` của bản Python"
    )]
    van_ban: [i128; 10],
    son_tinh: Tinh,
    huong_tinh: Tinh,
    pham: Option<&'static str>,
    phuc_ngam: Vec<&'static str>,
    phan_ngam: bool,
    /// (số vào giữa của bàn hướng, số năm sau đầu vận xây).
    nhap_tu: Option<(i128, i128)>,
}

/// `_ban`: vận bàn và hai bàn sao cho nhà tọa `son`, xây ở vận `van`; `the`: dùng sao thế.
fn ban(van: i128, son: char, the: SaoThe) -> Ban {
    let b = bang();
    let (n, k) = b.loc.get(&son).copied().unwrap_or((1, 0));
    let hn = 10 - n;
    let huong = b.pal[hn][k];
    let van_ban = bay(van, Chieu::Thuan);
    let tinh = |pn: usize, ch: char| {
        let den = van_ban[pn];
        let r = if den == 5 {
            ch
        } else {
            b.pal[usize::try_from(den).unwrap_or(0)][k]
        };
        let vao = if the == SaoThe::Dung && den != 5 {
            b.the_sao.get(&r).copied().unwrap_or(den)
        } else {
            den
        };
        let chieu = if b.duong.contains(&r) {
            Chieu::Thuan
        } else {
            Chieu::Nghich
        };
        Tinh {
            den,
            vao,
            chieu,
            theo: r,
            ban: bay(vao, chieu),
        }
    };
    let son_tinh = tinh(n, son);
    let huong_tinh = tinh(hn, huong);
    let (st, ht) = (&son_tinh.ban, &huong_tinh.ban);
    let up = ht[n] == van;
    let down = st[hn] == van;
    let pham = if st[n] == van && ht[hn] == van {
        Some("dao_son_dao_huong")
    } else if up && down {
        Some("thuong_son_ha_thuy")
    } else if up {
        Some("thuong_son")
    } else if down {
        Some("ha_thuy")
    } else {
        None
    };
    let phuc_ngam = [("son_tinh", &son_tinh), ("huong_tinh", &huong_tinh)]
        .iter()
        .filter(|(_, t)| t.vao == 5 && t.chieu == Chieu::Thuan)
        .map(|(x, _)| *x)
        .collect();
    let phan_ngam = van == 5
        && arr(&hk()["phan_ngam_van5"])
            .iter()
            .any(|x| *x == son.to_string().as_str());
    let hv = huong_tinh.vao;
    let nhap_tu = (hv != 5).then(|| (hv, (hv - van).rem_euclid(9) * VAN_YEARS));
    Ban {
        son,
        huong,
        cung_son: n,
        cung_huong: hn,
        van_ban,
        son_tinh,
        huong_tinh,
        pham,
        phuc_ngam,
        phan_ngam,
        nhap_tu,
    }
}

/// `_kiem`: tọa lệch sang sơn kề cùng quái cùng âm dương thì kiêm được; khác âm dương là sai;
/// sang quái khác là ra khỏi quái.
fn kiem(toa: &Value) -> Value {
    let b = bang();
    let ke = s(&toa["ke"]["han"]).chars().next().unwrap_or(' ');
    let han = s(&toa["han"]).chars().next().unwrap_or(' ');
    let cung = |c: char| b.loc.get(&c).map(|x| x.0);
    let loai = if cung(ke) != cung(han) {
        "xuat_quai"
    } else if b.duong.contains(&ke) != b.duong.contains(&han) {
        "sai_am_duong"
    } else {
        "kiem_duoc"
    };
    json!({"lech": toa["lech"].as_f64().unwrap_or_default().abs(), "ke": toa["ke"], "loai": loai})
}

const RING8: [usize; 8] = [1, 8, 3, 4, 9, 2, 7, 6];
const HA_DO: [[usize; 2]; 4] = [[1, 6], [2, 7], [3, 8], [4, 9]];
const CHI12: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
const CHI_VI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];
/// Cung của Thái Tuế theo chi năm: 坎艮艮震巽巽離坤坤兌乾乾.
const THAI_TUE_CUNG: [&str; 12] = [
    "坎", "艮", "艮", "震", "巽", "巽", "離", "坤", "坤", "兌", "乾", "乾",
];

fn vi_son(c: char) -> String {
    bang().vi.get(&c).cloned().unwrap_or_default()
}

/// `_thanh_mon`: hai thành môn của nhà (tttkh quyển 1, 论城门).
#[expect(
    clippy::many_single_char_names,
    reason = "giữ tên biến như bản Python để dễ đối chiếu"
)]
fn thanh_mon(b: &Ban) -> Vec<Value> {
    let bg = bang();
    let hn = b.cung_huong;
    let k = bg.loc.get(&b.huong).map_or(0, |x| x.1);
    let i = RING8.iter().position(|x| *x == hn).unwrap_or(0);
    let mut out = Vec::new();
    for pn in [RING8[(i + 7) % 8], RING8[(i + 1) % 8]] {
        let son = bg.pal[pn][k];
        let sao_v = b.van_ban[pn];
        let r = if sao_v == 5 {
            son
        } else {
            bg.pal[usize::try_from(sao_v).unwrap_or(0)][k]
        };
        let g = NUM_LUO[pn];
        let chinh = HA_DO
            .iter()
            .any(|p| (p[0] == pn && p[1] == hn) || (p[0] == hn && p[1] == pn));
        let am = !bg.duong.contains(&r);
        let chinh_theo = if chinh {
            json!(if [1, 3, 7, 9].contains(&hn) {
                "sach"
            } else {
                "suy_luan"
            })
        } else {
            Value::Null
        };
        out.push(
            json!({"cung": g, "vi": cung_vi(g), "phuong": cung_phuong(g),
            "son": {"han": son.to_string(), "vi": vi_son(son)}, "van_sao": json_int(sao_v),
            "theo": {"han": r.to_string(), "vi": vi_son(r), "am": am}, "dung_duoc": am,
            "chinh": chinh, "chinh_theo": chinh_theo}),
        );
    }
    out
}

/// Cung có số `so` trong bàn `by` (theo thứ tự `LUO_PATH`).
fn o_cung(n: usize) -> Value {
    let g = NUM_LUO[n];
    json!({"cung": g, "vi": cung_vi(g), "phuong": cung_phuong(g)})
}

/// `_luu_nien`: sao năm chồng lên nhà: Ngũ Hoàng năm tới cung nào, phương Thái Tuế.
fn luu_nien(b: &Ban, nam: i128) -> Value {
    let mut so_nam = (1 - (nam - super::NIEN_EPOCH)).rem_euclid(9);
    if so_nam == 0 {
        so_nam = 9;
    }
    let mut by = [0_i128; 10];
    for (c, i) in LUO_PATH.iter().zip(0_i128..) {
        by[luo_num(c)] = (so_nam - 1 + i).rem_euclid(9) + 1;
    }
    let nh = LUO_PATH
        .iter()
        .map(|c| luo_num(c))
        .find(|n| by[*n] == 5)
        .unwrap_or(5);
    let ci = idx(nam - 4, 12);
    let tn = luo_num(THAI_TUE_CUNG[ci]);
    let cung: Map<String, Value> = LUO_PATH
        .iter()
        .map(|c| (luo_num(c).to_string(), json_int(by[luo_num(c)])))
        .collect();
    let mut ngu_hoang = o_cung(nh);
    ngu_hoang["toi_toa"] = json!(nh == b.cung_son);
    ngu_hoang["toi_huong"] = json!(nh == b.cung_huong);
    let mut thai_tue = o_cung(tn);
    thai_tue["chi"] = json!(CHI12[ci]);
    thai_tue["chi_vi"] = json!(CHI_VI[ci]);
    thai_tue["sao_nam"] = json_int(by[tn]);
    thai_tue["o_toa"] = json!(tn == b.cung_son);
    thai_tue["o_huong"] = json!(tn == b.cung_huong);
    json!({"nam": json_int(nam), "sao": sao(so_nam), "so": json_int(so_nam), "cung": cung,
           "ngu_hoang": ngu_hoang, "thai_tue": thai_tue})
}

/// `_hk_rule`: quy tắc `rid` của `huyen_khong.yaml` kèm tên nguồn.
fn hk_rule(rid: &str) -> Map<String, Value> {
    let r = arr(&hk()["quy_tac"])
        .iter()
        .find(|x| x["id"] == rid)
        .unwrap_or(&Value::Null);
    let ng = r.get("nguon").unwrap_or(&hk()["nguon"]);
    let mut o: Map<String, Value> = ["id", "ten", "han", "dich", "quyen", "muc"]
        .iter()
        .map(|k| ((*k).to_string(), r[*k].clone()))
        .collect();
    o.insert("nguon".into(), ng.clone());
    o.insert("nguon_vi".into(), nguon(s(ng))["vi"].clone());
    o
}

const PHU_MAU: [[i128; 3]; 3] = [[1, 4, 7], [2, 5, 8], [3, 6, 9]];

/// `_cuc`: toàn cục hợp thập, hợp tam ban, thất tinh đả kiếp.
fn cuc(b: &Ban, van: i128) -> Value {
    let (vb, st, ht) = (&b.van_ban, &b.son_tinh.ban, &b.huong_tinh.ban);
    let tam = [1, 2, 3, 4, 6, 7, 8, 9];
    let hop: Vec<&str> = [("son", st), ("huong", ht)]
        .iter()
        .filter(|(_, ban)| tam.iter().all(|n| vb[*n] + ban[*n] == 10))
        .map(|(x, _)| *x)
        .collect();
    let tam_ban = (1..=9).all(|n| {
        let mut bo = vec![vb[n], st[n], ht[n]];
        bo.sort_unstable();
        bo.dedup();
        PHU_MAU.iter().any(|p| bo == p)
    });
    let hn = b.cung_huong;
    let mut kiep = Value::Null;
    if st[hn] == van && ht[hn] == van {
        let nhom: [(&str, [usize; 3]); 2] = [("that", [9, 6, 3]), ("gia", [1, 4, 7])];
        if let Some((loai, ps)) = nhom.iter().find(|(_, ps)| ps.contains(&hn)) {
            let son = b.son.to_string();
            let khop = |x: &&Value| {
                x["van"].as_i64().map(i128::from) == Some(van) && x["son"] == son.as_str()
            };
            let trong = arr(&hk()["da_kiep_nen_trong"])
                .iter()
                .find(khop)
                .map_or(Value::Null, |x| x["cung"].clone());
            kiep = json!({"loai": loai, "cung": ps.iter().map(|n| NUM_LUO[*n]).collect::<Vec<_>>(),
                "xem": if *loai == "that" { "乾" } else { "巽" },
                "khong_dung": arr(&hk()["da_kiep_khong_dung"]).iter().any(|x| khop(&x)),
                "nen_trong": trong});
        }
    }
    json!({"hop_thap": hop, "tam_ban": tam_ban, "da_kiep": kiep})
}

/// `_thuy_phap`: nước ở đâu, đất cao ở đâu theo vận đang xét `vx`.
fn thuy_phap(b: &Ban, vx: i128, nam_thu: i128) -> Value {
    let (st, ht) = (&b.son_tinh.ban, &b.huong_tinh.ban);
    let nuoc = (1..=9).find(|n| ht[*n] == vx).unwrap_or(5);
    let cao = (1..=9).find(|n| st[*n] == vx).unwrap_or(5);
    let nguyen = (vx - 1).div_euclid(3);
    let sau: Vec<i128> = (vx + 1..nguyen * 3 + 4).collect();
    let cung_nguyen: Vec<Value> = (1..=9)
        .filter(|n| sau.contains(&ht[*n]) && *n != 5)
        .map(|n| {
            let mut o = o_cung(n);
            o["sao"] = json_int(ht[n]);
            o
        })
        .collect();
    let lc = linh_chinh(vx, nam_thu);
    let mut o_nuoc = o_cung(nuoc);
    o_nuoc["giua"] = json!(nuoc == 5);
    let mut o_cao = o_cung(cao);
    o_cao["giua"] = json!(cao == 5);
    json!({"van": json_int(vx), "sao": sao(vx), "nuoc": o_nuoc, "cao": o_cao, "cung_nguyen": cung_nguyen,
        "linh": lc["linh"], "chinh": lc["chinh"], "gui": lc["gui"],
        "nuoc_tuong_dac": nuoc != 5 && lc["linh"]["cung"] == NUM_LUO[nuoc],
        "cao_tuong_dac": cao != 5 && lc["chinh"]["cung"] == NUM_LUO[cao]})
}

const THANG_TIET: [(&str, &str); 12] = [
    ("立春", "Lập Xuân"),
    ("驚蟄", "Kinh Trập"),
    ("清明", "Thanh Minh"),
    ("立夏", "Lập Hạ"),
    ("芒種", "Mang Chủng"),
    ("小暑", "Tiểu Thử"),
    ("立秋", "Lập Thu"),
    ("白露", "Bạch Lộ"),
    ("寒露", "Hàn Lộ"),
    ("立冬", "Lập Đông"),
    ("大雪", "Đại Tuyết"),
    ("小寒", "Tiểu Hàn"),
];

/// `_tiet_ngay`: ngày giờ (UTC+7) bắt đầu tháng tiết `thang` của năm phong thủy `nam`.
fn tiet_ngay(nam: i128, thang: i128) -> Option<String> {
    let y = if thang == 12 { nam + 1 } else { nam };
    let lon = (315 + 30 * (thang - 1)).rem_euclid(360);
    let t = khk_lich::terms_in_year(y)
        .ok()?
        .into_iter()
        .find(|x| i128::from(x.longitude) == lon)?;
    Some(t.utc.cong_micro(7 * 3600 * US_PER_SEC).ngay_gio_phut())
}

/// `sao_thang`: sao tháng (月紫白) cho tháng tiết 1–12 của năm phong thủy `nam`.
///
/// # Errors
/// `THANG_INVALID` khi `thang` không phải số nguyên 1–12.
pub fn sao_thang(nam: i128, thang: &Value) -> Result<Value, Loi> {
    let thang = crate::py::int(thang)
        .filter(|t| (1..=12).contains(t))
        .ok_or_else(|| {
            Loi::ma(
                "THANG_INVALID",
                "thang_xem là số nguyên 1–12 (tháng theo tiết, tháng 1 bắt đầu từ Lập Xuân)",
            )
        })?;
    let ci = idx(nam - 4, 12);
    let dau = match ci % 3 {
        0 => 8,
        1 => 5,
        _ => 2,
    };
    let so = (dau - (thang - 1) - 1).rem_euclid(9) + 1;
    let cung = chin_cung(so);
    let nh = cung
        .iter()
        .find(|c| c["so"] == 5)
        .map_or(Value::Null, |c| c["cung"].clone());
    let tt = THANG_TIET[idx(thang - 1, 12)];
    let den = if thang < 12 {
        tiet_ngay(nam, thang + 1)
    } else {
        tiet_ngay(nam + 1, 1)
    };
    Ok(json!({"nam": json_int(nam), "thang": json_int(thang),
        "tiet": {"han": tt.0, "vi": tt.1, "tu": tiet_ngay(nam, thang), "den": den},
        "so": json_int(so), "sao": sao(so), "cung": cung, "ngu_hoang": nh}))
}

const GHI_CHU: [&str; 7] = [
    "Theo Thẩm Thị Huyền Không Học (沈氏玄空學), một sách, một phái. Các sách trước không nói rõ cách lập bàn, nên QMystic không đếm được đa số sách. Phép tính khớp bảng lập sẵn 216 dòng của chính sách.",
    "Vận lấy theo năm xây xong hoặc năm sửa lớn của căn nhà: sách ghi mỗi căn theo vận lúc xây, sửa (修造). Chung cư lấy năm tòa nhà xây xong. (Cách hiểu của trang: sách không nói về chung cư, cũng không nói về năm dọn vào.)",
    "Hướng đo như ở bước 2. Lệch khỏi giữa sơn từ 3 độ thì dùng sao thế (phần phụ của 申聽禪 trong sách; Thẩm thị nói lệch ba bốn phân).",
    "Thành môn tính theo vận lúc xây và sơn cùng nguyên với hướng nhà. Thành môn chính: sách nêu ví dụ cho bốn hướng chính; bốn hướng góc QMystic xét theo cùng phép hợp số Hà Đồ. (Cách hiểu của trang.)",
    "Thành môn, linh thần chỉ có nghĩa khi phương đó thật sự có nước hoặc chỗ trống; QMystic không nhìn được quanh nhà, người xem tự đối chiếu.",
    "Đáo sơn đáo hướng chỉ đúng khi sau lưng thật có chỗ cao, trước mặt thật có nước hoặc chỗ trống. Nước ở phía khác thì xem số bàn hướng của phía đó trong bảng: sách nói sao vượng bàn hướng phải tới chỗ có nước (quyển 3, 水里排龙要当元得令之星，排到三叉水口).",
    "QMystic chỉ kể điều sách nói, không cộng điểm và không kết luận nhà tốt hay xấu.",
];

/// Danh sách "cách" sách nói về căn nhà, giữ thứ tự thêm vào.
struct Cach(Vec<Value>);

impl Cach {
    fn add(&mut self, rid: &str, loai: &str, giai: impl Into<String>) {
        let mut o = hk_rule(rid);
        o.insert("loai".into(), json!(loai));
        o.insert("giai".into(), Value::String(giai.into()));
        self.0.push(Value::Object(o));
    }
}

const TRUONG_PHI_TINH: [&str; 6] = ["huong", "nam", "van", "the", "nam_xem", "thang_xem"];

fn co(p: &Map<String, Value>, k: &str) -> bool {
    p.get(k).is_some_and(|v| !v.is_null())
}

/// `phi_tinh`: phi tinh Huyền Không cho một căn (vận bàn, sơn tinh, hướng tinh, cách phạm).
///
/// `p`: `{"huong", "nam"}` hoặc `{"huong", "van": 1–9}`; `"the"`: `tu_dong` | `co` | `khong`;
/// `"nam_xem"`, `"thang_xem"`.
///
/// # Errors
/// `INPUT_INVALID`, `FIELD_UNKNOWN`, `DEGREE_INVALID`, `VAN_INVALID`, `YEAR_INVALID`,
/// `YEAR_OUT_OF_RANGE`, `THANG_INVALID`, `THE_INVALID`.
#[expect(
    clippy::too_many_lines,
    reason = "giữ một hàm như bản Python để dễ đối chiếu"
)]
pub fn phi_tinh(p: &Value) -> Result<Value, Loi> {
    let Value::Object(p) = p else {
        return Err(Loi::ma("INPUT_INVALID", "đầu vào là một object"));
    };
    let mut extra: Vec<&str> = p
        .keys()
        .map(String::as_str)
        .filter(|k| !TRUONG_PHI_TINH.contains(k))
        .collect();
    if !extra.is_empty() {
        extra.sort_unstable();
        return Err(Loi::ma(
            "FIELD_UNKNOWN",
            format!("trường không dùng: {}", extra.join(", ")),
        ));
    }
    let nguong = hk()["nguong_the_do"].as_f64().unwrap_or(3.0);
    let th = super::toa_huong(p.get("huong").unwrap_or(&Value::Null))?;
    if co(p, "nam") == co(p, "van") {
        return Err(Loi::ma(
            "VAN_INVALID",
            "cho một trong hai: nam (năm xây xong hoặc sửa lớn) hoặc van (1–9)",
        ));
    }
    let (van, van_info) = if co(p, "nam") {
        let vo = super::van_of(&p["nam"])?;
        let van = i128::from(vo["van"]["so"].as_i64().unwrap_or(1));
        (
            van,
            json!({"so": json_int(van), "sao": sao(van), "tu": vo["van"]["tu"], "den": vo["van"]["den"], "nam": p["nam"]}),
        )
    } else {
        let van = crate::py::int(&p["van"])
            .filter(|v| (1..=9).contains(v))
            .ok_or_else(|| Loi::ma("VAN_INVALID", "van là số nguyên 1–9"))?;
        (van, json!({"so": json_int(van), "sao": sao(van)}))
    };
    if co(p, "thang_xem") && !co(p, "nam_xem") {
        return Err(Loi::ma("THANG_INVALID", "thang_xem cần đi cùng nam_xem"));
    }
    let the = p.get("the").cloned().unwrap_or_else(|| json!("tu_dong"));
    if !(the == "tu_dong" || the == "co" || the == "khong") {
        return Err(Loi::ma("THE_INVALID", "the là tu_dong, co hoặc khong"));
    }
    let toa = &th["toa"];
    let kiem = kiem(toa);
    let lech = kiem["lech"].as_f64().unwrap_or_default();
    let dung_the = the == "co" || (the == "tu_dong" && lech >= nguong);
    let son = s(&toa["han"]).chars().next().unwrap_or(' ');
    let ha = ban(van, son, SaoThe::Khong);
    let b = if dung_the {
        ban(van, son, SaoThe::Dung)
    } else {
        ha.clone()
    };
    let (sn, hn) = (b.cung_son, b.cung_huong);
    let cung: Vec<Value> = LUO_PATH
        .iter()
        .map(|g| {
            let n = luo_num(g);
            let la = if n == sn {
                json!("son")
            } else if n == hn {
                json!("huong")
            } else {
                Value::Null
            };
            json!({"cung": g, "vi": cung_vi(g), "phuong": cung_phuong(g), "so": n, "van": json_int(b.van_ban[n]),
                   "son": json_int(b.son_tinh.ban[n]), "huong": json_int(b.huong_tinh.ban[n]), "la": la})
        })
        .collect();
    let mut cach = Cach(Vec::new());
    let vs = sao(van);
    match b.pham {
        Some("dao_son_dao_huong") => cach.add("dao_son_dao_huong", "tot", format!("Sao {vs} (sao mạnh của vận {van}) của bàn sơn nằm sau lưng nhà, của bàn hướng nằm trước mặt nhà, đúng chỗ. Sách gọi là đáo sơn đáo hướng, cách đặt hướng tốt.")),
        Some("thuong_son_ha_thuy") => cach.add("ky_thuong_son", "ky", format!("Sao {vs} của bàn sơn chạy ra trước mặt nhà, của bàn hướng chạy ra sau lưng: đổi chỗ cho nhau. Sách gọi là thượng sơn hạ thủy, cách đặt hướng kỵ nhất.")),
        Some("ha_thuy") => cach.add("dao_son_dao_huong", "ky", format!("Cả hai sao {vs} đều nằm trước mặt nhà; sao của bàn sơn lẽ ra ở sau lưng. Sách ghi là phạm hạ thủy (犯下水).")),
        Some("thuong_son") => cach.add("dao_son_dao_huong", "ky", format!("Cả hai sao {vs} đều nằm sau lưng nhà; sao của bàn hướng lẽ ra ở trước mặt. Sách ghi là phạm thượng sơn (犯上山).")),
        _ => {}
    }
    for x in &b.phuc_ngam {
        let ban_ten = if *x == "son_tinh" { "sơn" } else { "hướng" };
        cach.add("phuc_ngam", "ky", format!("Bàn {ban_ten} có số 5 vào giữa và đi thuận, nên ô nào cũng gặp lại đúng số của mình. Sách gọi là phục ngâm, họa nặng hơn thượng sơn hạ thủy."));
    }
    if b.phan_ngam {
        cach.add("phan_ngam_5", "ky", "Vận 5 và nhà nằm trên trục Đông Bắc, Tây Nam: sách ghi phạm phản ngâm, kèm thượng sơn hạ thủy.");
    }
    let nt = if let Some((nv, sau)) = b.nhap_tu {
        let nam_tu = van_info
            .get("tu")
            .and_then(Value::as_i64)
            .map(|tu| i128::from(tu) + sau);
        let when = nam_tu.map_or(String::new(), |n| format!(", tức khoảng năm {n}"));
        let luc = if sau == 0 {
            format!("ngay trong vận {van} lúc xây")
        } else {
            format!("tới vận {nv}{when} (sau {sau} năm tính từ đầu vận xây)")
        };
        cach.add("nhap_tu", "ghi", format!("Bàn hướng có số {nv} ở giữa, nên {luc}, sách nói nhà nhập tù, khí suy. Có cửa hoặc nước ở phương đối diện thì sách nói có thể không tù."));
        json!({"van": json_int(nv), "sau": json_int(sau), "nam": nam_tu.map_or(Value::Null, json_int)})
    } else {
        cach.add(
            "nhap_tu",
            "ghi",
            "Bàn hướng có số 5 ở giữa; sách nói số 5 vào giữa thì không nhập tù.",
        );
        Value::Null
    };
    let lech_s = repr_float(lech);
    if dung_the {
        let doi: Vec<&str> = [("sơn", &b.son_tinh), ("hướng", &b.huong_tinh)]
            .iter()
            .filter(|(_, t)| t.vao != t.den)
            .map(|(x, _)| *x)
            .collect();
        let giai = if doi.is_empty() {
            format!(
                "Hướng lệch {lech_s}° khỏi giữa sơn, nên xét sao thế; ở nhà này sao thế trùng số cũ, bàn không đổi."
            )
        } else {
            format!(
                "Hướng lệch {lech_s}° khỏi giữa sơn, nên dùng sao thế. Bàn {} đổi số vào giữa.",
                doi.join(" và ")
            )
        };
        cach.add("the_quai", "ghi", giai);
    }
    let loai_kiem = s(&kiem["loai"]);
    if lech >= nguong && loai_kiem != "kiem_duoc" {
        let xuat = loai_kiem == "xuat_quai";
        cach.add(
            "kiem_sai",
            "ky",
            format!(
                "Hướng lệch sang sơn {}{}. Sách gọi là {} và dặn nên tránh.",
                s(&kiem["ke"]["vi"]),
                if xuat {
                    " khác quái"
                } else {
                    " khác âm dương"
                },
                if xuat {
                    "ra khỏi quái (出卦)"
                } else {
                    "sai âm dương (差錯)"
                }
            ),
        );
    }
    let tm = thanh_mon(&b);
    for x in &tm {
        let ten = format!(
            "{} (sơn {}){}",
            s(&x["phuong"]),
            s(&x["son"]["vi"]),
            if x["chinh"] == true {
                ", thành môn chính"
            } else {
                ""
            }
        );
        let vsao = &x["van_sao"];
        let theo_vi = s(&x["theo"]["vi"]);
        if x["dung_duoc"] == true {
            cach.add("thanh_mon_quyet", "ghi", format!("Thành môn ở phương {ten}: vận {van} dùng được. Vận bàn ở cung đó là số {vsao}, ứng sơn {theo_vi} thuộc âm, đặt vào giữa đi nghịch thì sao {vs} tới đúng phương này. Sách nói phương này có nước sáng hoặc chỗ trống đón khí thì mới tính, và chỉ tốt trong vận xây."));
        } else {
            cach.add("thanh_mon_quyet", "ghi", format!("Thành môn ở phương {ten}: vận {van} không dùng được, vì số {vsao} của vận bàn ứng sơn {theo_vi} thuộc dương."));
        }
    }
    let cuc_v = cuc(&b, van);
    let hop = arr(&cuc_v["hop_thap"]);
    if !hop.is_empty() {
        let ds: Vec<&str> = hop
            .iter()
            .map(|x| if x == "son" { "sơn" } else { "hướng" })
            .collect();
        cach.add("hop_thap", "tot", format!("Ở cả tám phương, số vận bàn cộng số bàn {} đều bằng 10. Sách gọi là toàn cục hợp thập, vận nào cũng tốt.", ds.join(" và bàn ")));
    }
    if cuc_v["tam_ban"] == true {
        let them = if !b.phuc_ngam.is_empty() || b.phan_ngam {
            " Cục này cũng phạm phản ngâm, phục ngâm như sách ghi."
        } else {
            ""
        };
        cach.add("tam_ban", "tot", format!("Ở cả chín ô, ba số hợp thành bộ 1-4-7, 2-5-8 hoặc 3-6-9. Sách gọi là toàn cục hợp tam ban, ngang với hợp thập.{them}"));
    }
    let dk = &cuc_v["da_kiep"];
    if dk.is_object() {
        let nhom: Vec<&str> = arr(&dk["cung"]).iter().map(|g| cung_phuong(s(g))).collect();
        let nhom = nhom.join(", ");
        if dk["khong_dung"] == true {
            cach.add("da_kiep_tru", "ghi", format!("Hai sao {vs} cùng tới trước mặt, nhóm {nhom} hợp thành bộ ba, nhưng cục này phạm phản ngâm, phục ngâm nên sách không dùng đả kiếp."));
        } else {
            let xem = cung_phuong(s(&dk["xem"]));
            let that = dk["loai"] == "that";
            let trong = if dk["nen_trong"].is_string() && !s(&dk["nen_trong"]).is_empty() {
                format!(
                    " Sách dặn cục này phải để trống phía {}.",
                    cung_phuong(s(&dk["nen_trong"]))
                )
            } else {
                String::new()
            };
            cach.add("da_kiep", if that { "tot" } else { "ghi" }, format!("Hai sao {vs} cùng tới trước mặt, nhóm {nhom} hợp thành bộ ba: sách gọi là đả kiếp {}, tốt hay không còn tùy thế đất phía {xem}.{trong}", if that { "thật" } else { "giả" }));
            cach.add("da_kiep_suc", "ghi", "Sách nói đả kiếp chỉ là cách dùng khi khó tìm đất, sức kém cách đáo sơn đáo hướng.");
        }
    }
    let nam_xem = p.get("nam_xem").filter(|v| !v.is_null());
    let vx_info = nam_xem.map(super::van_of).transpose()?;
    let nam_xem_i = nam_xem.and_then(crate::py::int);
    let vx = vx_info
        .as_ref()
        .map_or(van, |v| i128::from(v["van"]["so"].as_i64().unwrap_or(1)));
    let nam_thu = match (&vx_info, nam_xem_i) {
        (Some(v), Some(n)) => n - i128::from(v["van"]["tu"].as_i64().unwrap_or_default()),
        _ => 0,
    };
    let mut tp = thuy_phap(&b, vx, nam_thu);
    tp["theo"] = json!(if vx_info.is_some() {
        "nam_xem"
    } else {
        "van_xay"
    });
    let sx = sao(vx);
    if tp["nuoc"]["giua"] == true {
        cach.add(
            "thuy_phap",
            "ghi",
            format!("Vận {vx}: sao {sx} của bàn hướng nằm ở ô giữa, không có phương để đón nước."),
        );
    } else {
        let cao = if tp["cao"]["giua"] == true {
            String::new()
        } else {
            format!(
                " Sao {sx} của bàn sơn ở phía {}, phía này hợp đất cao, nhà đặc.",
                s(&tp["cao"]["phuong"])
            )
        };
        cach.add("thuy_phap", "ghi", format!("Vận {vx}: sao {sx} của bàn hướng ở phía {}, phía này hợp chỗ thấp, có nước; có nhà cao, đất cao chắn thì sách nói không tốt.{cao}", s(&tp["nuoc"]["phuong"])));
    }
    if tp["nuoc_tuong_dac"] == true || tp["cao_tuong_dac"] == true {
        let mut trung = Vec::new();
        if tp["nuoc_tuong_dac"] == true {
            trung.push(format!(
                "phía hợp nước trùng phương linh thần ({})",
                s(&tp["linh"]["phuong"])
            ));
        }
        if tp["cao_tuong_dac"] == true {
            trung.push(format!(
                "phía hợp đất cao trùng phương chính thần ({})",
                s(&tp["chinh"]["phuong"])
            ));
        }
        cach.add(
            "thuy_phap_tuong_dac",
            "tot",
            format!(
                "Vận {vx}: {}. Sách nói bàn sao hợp với linh thần, chính thần thì sức càng mạnh.",
                trung.join(" và ")
            ),
        );
    }
    let cn = arr(&tp["cung_nguyen"]);
    if !cn.is_empty() {
        let ds: Vec<String> = cn
            .iter()
            .map(|x| format!("{} (sao {})", s(&x["phuong"]), x["sao"]))
            .collect();
        cach.add("thuy_phap_dong_nguyen", "ghi", format!("Các phía {} có sao của vận sau trong cùng nguyên; có nước ở đây sách nói cũng hợp.", ds.join(", ")));
    }
    let mut ln = Value::Null;
    if let Some(nx) = nam_xem_i {
        let mut l = luu_nien(&b, nx);
        let (nh, tt) = (&l["ngu_hoang"], &l["thai_tue"]);
        let ln_sao = s(&l["sao"]);
        if nh["toi_toa"] == true {
            cach.add("ngu_hoang_tu_tao", "ky", format!("Năm {nx} sao {ln_sao} vào giữa, Ngũ Hoàng bay tới {}, đúng phía sau lưng nhà này. Sách dặn năm như vậy kỵ xây, sửa.", s(&nh["phuong"])));
        } else if nh["cung"] == "中" {
            cach.add(
                "ngu_hoang_tu_tao",
                "ghi",
                format!("Năm {nx} Ngũ Hoàng ở ô giữa, không tới phía sau lưng nhà này."),
            );
        } else {
            let truoc = if nh["toi_huong"] == true {
                " (nhưng là phía trước mặt)"
            } else {
                ""
            };
            cach.add(
                "ngu_hoang_tu_tao",
                "ghi",
                format!(
                    "Năm {nx} Ngũ Hoàng bay tới {}, không phải phía sau lưng nhà này{truoc}.",
                    s(&nh["phuong"])
                ),
            );
        }
        let o = if tt["o_toa"] == true {
            ", là phía sau lưng nhà này"
        } else if tt["o_huong"] == true {
            ", là phía trước mặt nhà này"
        } else {
            ""
        };
        cach.add("thai_tue", "ghi", format!("Năm {nx} là năm {}, Thái Tuế ở phương {}{o}. Sách dặn xây sửa không phạm phương Thái Tuế.", s(&tt["chi_vi"]), s(&tt["phuong"])));
        if co(p, "thang_xem") {
            let st = sao_thang(nx, &p["thang_xem"])?;
            let ngay = st["tiet"]["tu"]
                .as_str()
                .filter(|x| !x.is_empty())
                .map_or(String::new(), |x| {
                    format!(" (từ {})", x.chars().take(10).collect::<String>())
                });
            let thang = &st["thang"];
            if st["ngu_hoang"] == "中" {
                cach.add("sao_thang_5", "ky", format!("Tháng {thang}{ngay} Ngũ Hoàng vào giữa: sách dặn cả tháng tám phương đều không nên động thổ, xây sửa."));
            } else {
                let nhp = cung_phuong(s(&st["ngu_hoang"]));
                let lung = st["ngu_hoang"] == NUM_LUO[b.cung_son];
                let duoi = if lung {
                    ", đúng sau lưng nhà: tránh động thổ phía này trong tháng."
                } else {
                    "; tránh động thổ phía này trong tháng."
                };
                cach.add("sao_thang", if lung { "ky" } else { "ghi" }, format!("Tháng {thang}{ngay} sao {} vào giữa, Ngũ Hoàng tháng bay tới phía {nhp}{duoi}", s(&st["sao"])));
            }
            l["thang"] = st;
        }
        ln = l;
    }
    let the_out = if dung_the {
        json!({"son_tinh": b.son_tinh.json_the(), "huong_tinh": b.huong_tinh.json_the()})
    } else {
        Value::Null
    };
    let mut kiem_out = kiem;
    kiem_out["dung_the"] = json!(dung_the);
    let dem: Map<String, Value> = ["tot", "ky", "ghi"]
        .iter()
        .map(|k| {
            (
                (*k).to_string(),
                json!(cach.0.iter().filter(|c| c["loai"] == *k).count()),
            )
        })
        .collect();
    Ok(json!({
        "ok": true, "schema": SCHEMA,
        "toa_huong": {"goi": th["goi"], "huong": th["huong"], "toa": th["toa"]},
        "van": van_info, "kiem": kiem_out,
        "son_tinh": ha.son_tinh.json(), "huong_tinh": ha.huong_tinh.json(),
        "the_quai": the_out, "cung": cung, "pham": b.pham, "nhap_tu": nt,
        "thanh_mon": tm, "luu_nien": ln, "cuc": cuc_v, "thuy_phap": tp,
        "cach": cach.0, "dem": dem, "ghi_chu": GHI_CHU
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{SaoThe, ban, phi_tinh};

    const HA: &str =
        include_str!("../../../../../du-lieu/tri-thuc/huyen_khong_mau/huyen_khong_ha_quai.json");
    const THE: &str =
        include_str!("../../../../../du-lieu/tri-thuc/huyen_khong_mau/huyen_khong_the_quai.json");

    fn dong(s: &str) -> Vec<Value> {
        let v: Value = serde_json::from_str(s).expect("bảng thử đọc được");
        v["dong"].as_array().cloned().expect("có các dòng")
    }

    fn so(v: &Value) -> i128 {
        i128::from(v.as_i64().expect("số nguyên"))
    }

    fn chu(v: &Value) -> char {
        v.as_str().and_then(|s| s.chars().next()).expect("một chữ")
    }

    /// `test_ha_quai_matches_book_table`: quyển 4, 下卦圖, đủ 216 dòng.
    #[test]
    fn ha_quai_khop_bang_cua_sach() {
        let ds = dong(HA);
        assert_eq!(ds.len(), 216);
        for r in ds {
            let b = ban(so(&r["van"]), chu(&r["son"]), SaoThe::Khong);
            assert_eq!(b.huong, chu(&r["huong"]));
            assert_eq!(
                (b.son_tinh.den, b.huong_tinh.den),
                (so(&r["son_den"]), so(&r["huong_den"]))
            );
            let pham = match b.pham {
                Some("dao_son_dao_huong") => "当旺",
                Some("thuong_son_ha_thuy") => "上山下水",
                Some("thuong_son") => "上山",
                Some("ha_thuy") => "下水",
                _ => "",
            };
            assert_eq!(pham, r["pham"], "{r}");
            let di = (b.son_tinh.di(), b.huong_tinh.di());
            let sach = (
                r["son_di"].as_str().unwrap_or(""),
                r["huong_di"].as_str().unwrap_or(""),
            );
            if r["loi_chep"] == true {
                assert_ne!(di, sach);
            } else {
                assert_eq!(di, sach);
            }
        }
    }

    /// `test_the_quai_matches_book_table`: quyển 5, 起星圖, đủ 216 cục.
    #[test]
    fn the_quai_khop_bang_cua_sach() {
        for r in dong(THE) {
            let b = ban(so(&r["van"]), chu(&r["son"]), SaoThe::Dung);
            assert_eq!(b.huong, chu(&r["huong"]));
            for (ten, got) in [("son_tinh", &b.son_tinh), ("huong_tinh", &b.huong_tinh)] {
                let x = &r[ten];
                assert_eq!(got.den, so(&x["den"]));
                if x["loi_chep"] == true {
                    assert_ne!(got.vao, so(&x["vao"]));
                    assert_eq!(got.vao, so(&x["sao_the"]));
                    continue;
                }
                assert_eq!(got.vao, so(&x["vao"]));
                if let Some(di) = x["di"].as_str() {
                    assert_eq!(got.di(), di);
                }
            }
        }
    }

    #[test]
    fn toa_ty_huong_ngo_van_8_pham_ha_thuy() {
        let r = phi_tinh(&json!({"huong": 180, "nam": 2015})).expect("đầu vào hợp lệ");
        assert_eq!(r["van"]["so"], 8);
        assert_eq!(r["pham"], "ha_thuy");
        assert_eq!(r["cung"].as_array().map(Vec::len), Some(9));
    }

    #[test]
    fn thieu_van() {
        let e = phi_tinh(&json!({"huong": 180})).err();
        assert!(matches!(
            e,
            Some(crate::Loi::Ma {
                code: "VAN_INVALID",
                ..
            })
        ));
    }
}
