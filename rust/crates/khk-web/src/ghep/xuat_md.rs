//! Xuất kết quả thành một tệp Markdown (`POST /api/xuat-md`), như `xuat_md.py`: gọi đúng các môn
//! đã có (Tử Vi, Bát Tự, Hướng nhà, Sổ vận mệnh, Mai Hoa) rồi trình bày lại. Bảng Markdown thường,
//! quẻ vẽ bằng ký tự, Mermaid chỉ là phần thêm.

use serde_json::{Map, Value, json};

use super::bat_trach;
use super::py::{dung, g_cua, py_str};
use super::{Chay, chuoi};
use crate::api::{ApiError, Loi};
use crate::cau_hinh::{la_khoang_trang_py, strip_py};

const SCHEMA: &str = "KHK_XUAT_MD_V1";
const ELEMENTS: [&str; 5] = ["Mộc", "Hỏa", "Thổ", "Kim", "Thủy"];
const TUVI_LAYOUT: [[Option<&str>; 4]; 4] = [
    [Some("巳"), Some("午"), Some("未"), Some("申")],
    [Some("辰"), None, None, Some("酉")],
    [Some("卯"), None, None, Some("戌")],
    [Some("寅"), Some("丑"), Some("子"), Some("亥")],
];
const BT_LAYOUT: [[Option<&str>; 3]; 3] = [
    [Some("巽"), Some("離"), Some("坤")],
    [Some("震"), None, Some("兌")],
    [Some("艮"), Some("坎"), Some("乾")],
];
const DISCLAIMER: &str = "Bản này ghi lại cách an sao, lập trụ, lập quẻ theo sách cổ để tham khảo. \
                          Đây không phải lời đoán và chưa được kiểm chứng bằng thực nghiệm. \
                          Việc quan trọng nên quyết theo điều kiện thực tế.";

fn can_vi(c: &str) -> Option<&'static str> {
    Some(match c {
        "甲" => "Giáp",
        "乙" => "Ất",
        "丙" => "Bính",
        "丁" => "Đinh",
        "戊" => "Mậu",
        "己" => "Kỷ",
        "庚" => "Canh",
        "辛" => "Tân",
        "壬" => "Nhâm",
        "癸" => "Quý",
        _ => return None,
    })
}

fn chi_vi(c: &str) -> Option<&'static str> {
    Some(match c {
        "子" => "Tý",
        "丑" => "Sửu",
        "寅" => "Dần",
        "卯" => "Mão",
        "辰" => "Thìn",
        "巳" => "Tỵ",
        "午" => "Ngọ",
        "未" => "Mùi",
        "申" => "Thân",
        "酉" => "Dậu",
        "戌" => "Tuất",
        "亥" => "Hợi",
        _ => return None,
    })
}

fn bt_group(g: &str) -> &'static str {
    match g {
        "cat" => "tốt",
        "hung" => "xấu",
        "ban_cung" => "bản cung",
        _ => "",
    }
}

/// `str(x)` trong f-string.
fn f(v: &Value) -> String {
    py_str(v)
}

/// `str(v or "")`.
fn hoac_rong(v: Option<&Value>) -> String {
    match v {
        Some(x) if dung(Some(x)) => py_str(x),
        _ => String::new(),
    }
}

fn ganzhi_vi(gz: Option<&Value>) -> String {
    hoac_rong(gz)
        .chars()
        .map(|c| {
            let s = c.to_string();
            can_vi(&s).or_else(|| chi_vi(&s)).map_or(s, str::to_owned)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `cell(text)`: chữ đặt trong ô bảng, không để `|` hay xuống dòng làm vỡ bảng.
fn cell(text: &Value) -> String {
    let s = if text.is_null() {
        String::new()
    } else {
        py_str(text)
    };
    cell_str(&s)
}

fn cell_str(s: &str) -> String {
    // `re.sub(r"\s*\n\s*", " ", s)`: mỗi đoạn khoảng trắng liền nhau có chứa `\n` thành một dấu cách.
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < cs.len() {
        if la_khoang_trang_py(cs[i]) {
            let mut j = i;
            while j < cs.len() && la_khoang_trang_py(cs[j]) {
                j += 1;
            }
            if cs[i..j].contains(&'\n') {
                out.push(' ');
            } else {
                out.extend(&cs[i..j]);
            }
            i = j;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    strip_py(&out.replace('|', "/")).to_owned()
}

fn table(rows: &[Vec<String>], header: &[&str], align: &str) -> Vec<String> {
    let mut out = vec![
        format!("| {} |", header.join(" | ")),
        format!("|{}|", vec![align; header.len()].join("|")),
    ];
    out.extend(rows.iter().map(|r| format!("| {} |", r.join(" | "))));
    out
}

/// `label(text)`: chữ đặt trong nhãn Mermaid.
fn label(text: &str) -> String {
    let s: String = text
        .chars()
        .map(|c| if "\"`[]{}<>|#;".contains(c) { ' ' } else { c })
        .collect();
    strip_py(&s).to_owned()
}

fn label_v(v: &Value) -> String {
    label(&hoac_rong(Some(v)))
}

fn mermaid(lines: Vec<String>) -> Vec<String> {
    let mut out = vec!["```mermaid".to_owned()];
    out.extend(lines);
    out.push("```".to_owned());
    out
}

/// `dmy(iso)`: `YYYY-MM-DD…` thành `DD/MM/YYYY`.
/// Ngày sinh dương lịch thật (`YYYY-MM-DD`): `solar_date_used` lùi một ngày khi `late_zi_applied`.
fn ngay_sinh_that(cal: &Value) -> String {
    let dung = f(&cal["solar_date_used"]);
    if cal["late_zi_applied"].as_bool() != Some(true) {
        return dung;
    }
    let so = |a: usize, b: usize| dung.get(a..b).and_then(|x| x.parse::<u32>().ok());
    match (so(0, 4), so(5, 7), so(8, 10)) {
        (Some(nam), Some(thang), Some(ngay)) if dung.len() == 10 => {
            let Ok(nam) = i32::try_from(nam) else {
                return dung;
            };
            let d = khk_lich::thoi_gian::Ngay { nam, thang, ngay }.cong(-1);
            format!("{:04}-{:02}-{:02}", d.nam, d.thang, d.ngay)
        }
        _ => dung,
    }
}

fn dmy(v: Option<&Value>) -> String {
    let s = hoac_rong(v);
    let cs: Vec<char> = s.chars().collect();
    let so = |a: usize, b: usize| {
        cs.get(a..b)
            .is_some_and(|x| x.iter().all(char::is_ascii_digit))
    };
    if cs.len() >= 10 && so(0, 4) && cs[4] == '-' && so(5, 7) && cs[7] == '-' && so(8, 10) {
        let ph = |a: usize, b: usize| cs[a..b].iter().collect::<String>();
        return format!("{}/{}/{}", ph(8, 10), ph(5, 7), ph(0, 4));
    }
    s
}

fn hoa(t: Option<&Value>) -> String {
    match t {
        Some(x) if dung(Some(x)) => format!(" **{}**", f(x)),
        _ => String::new(),
    }
}

/// `re.sub(r"\s*\(.*\)$", "", s)`: bỏ phần ngoặc ở cuối (cùng khoảng trắng đứng trước).
fn bo_ngoac_cuoi(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let n = cs.len();
    for i in 0..n {
        if cs[i] != '(' {
            continue;
        }
        let rest = &cs[i + 1..];
        let het = if rest.last() == Some(&')') && !rest.contains(&'\n') {
            Some(n)
        } else if rest.len() >= 2
            && rest[rest.len() - 2..] == [')', '\n']
            && !rest[..rest.len() - 1].contains(&'\n')
        {
            Some(n - 1)
        } else {
            None
        };
        if let Some(het) = het {
            let mut j = i;
            while j > 0 && la_khoang_trang_py(cs[j - 1]) {
                j -= 1;
            }
            let mut out: String = cs[..j].iter().collect();
            out.extend(&cs[het..]);
            return out;
        }
    }
    s.to_owned()
}

/// `re.sub(r"(\d)\.(\d)", r"\1,\2", s)`.
fn dau_phay(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let so = |c: char| c.is_ascii_digit();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if i + 2 < cs.len() && so(cs[i]) && cs[i + 1] == '.' && so(cs[i + 2]) {
            out.push(cs[i]);
            out.push(',');
            out.push(cs[i + 2]);
            i += 3;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}

fn mang(v: Option<&Value>) -> Vec<Value> {
    match v {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    }
}

/// `x or {}` của một giá trị.
fn hoac_obj(v: Option<&Value>) -> Value {
    match v {
        Some(x) if dung(Some(x)) => x.clone(),
        _ => json!({}),
    }
}

fn get_or<'a>(v: &'a Value, k: &str, mac_dinh: &'a Value) -> &'a Value {
    v.get(k).unwrap_or(mac_dinh)
}

// ---------- Tử Vi ----------

fn palace_cell(p: &Value, hz: &Value, luu: &Map<String, Value>) -> String {
    let b = &p["branch"];
    let mut marks = Vec::new();
    if hoac_obj(hz.get("dai_han")).get("palace") == Some(b) {
        marks.push("ĐH");
    }
    if hoac_obj(hz.get("tieu_han")).get("branch") == Some(b) {
        marks.push("TH");
    }
    if hoac_obj(hz.get("luu_nien")).get("thai_tue") == Some(b) {
        marks.push("TT");
    }
    let head = format!(
        "**{}**{}",
        f(&p["name_vi"]),
        if dung(p.get("is_than")) {
            " · Thân"
        } else {
            ""
        }
    );
    let tk: String = [("tuan", "Tuần"), ("triet", "Triệt")]
        .iter()
        .filter(|(k, _)| dung(p.get(*k)))
        .fold(String::new(), |mut acc, (_, n)| {
            acc.push_str(" · ");
            acc.push_str(n);
            acc
        });
    let mut lines = vec![head, format!("{}{tk}", f(&p["can_chi_vi"]))];
    let star = |s: &Value, bright: bool| -> String {
        let name = format!(
            "{}{}",
            bo_ngoac_cuoi(&f(&s["vi"])),
            if dung(s.get("profile")) { "°" } else { "" }
        );
        let br = if bright && dung(s.get("brightness")) {
            format!(" ({})", f(&s["brightness"]["vi"]))
        } else {
            String::new()
        };
        let lu = match s
            .get("han")
            .and_then(Value::as_str)
            .and_then(|h| luu.get(h))
        {
            Some(t) => format!(" *lưu {}*", f(t).replace("Hóa ", "")),
            None => String::new(),
        };
        format!("{name}{br}{}{lu}", hoa(s.get("sihua")))
    };
    let main: Vec<String> = mang(p.get("main_stars"))
        .iter()
        .map(|s| star(s, true))
        .collect();
    lines.push(if main.is_empty() {
        "*(không có sao chính)*".to_owned()
    } else {
        main.join("<br>")
    });
    let aux: Vec<String> = mang(p.get("aux_stars"))
        .iter()
        .map(|s| star(s, false))
        .collect();
    if !aux.is_empty() {
        lines.push(format!("*Phụ:* {}", aux.join(", ")));
    }
    let mut foot = Vec::new();
    if dung(p.get("dai_han")) {
        foot.push(format!(
            "{}–{} tuổi",
            f(&p["dai_han"]["age_start"]),
            f(&p["dai_han"]["age_end"])
        ));
    }
    if dung(p.get("trang_sinh")) {
        foot.push(f(&p["trang_sinh"]));
    }
    if !marks.is_empty() {
        foot.push(format!("**{}**", marks.join(" ")));
    }
    lines.push(foot.join(" · "));
    lines
        .iter()
        .filter(|x| !x.is_empty())
        .map(|x| cell_str(x))
        .collect::<Vec<_>>()
        .join("<br>")
}

/// Có thêm hình Mermaid hay không (`mermaid` của yêu cầu, mặc định có).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mermaid {
    Co,
    Khong,
}

#[expect(
    clippy::too_many_lines,
    reason = "theo đúng hàm `tu_vi_section` của bản Python"
)]
fn tu_vi_section(tv: &Map<String, Value>, ve: Mermaid) -> Vec<String> {
    let use_mermaid = ve == Mermaid::Co;
    let c = &tv["chart"];
    let hz = hoac_obj(tv.get("horoscope"));
    let cal = &tv["calendar"];
    let lunar = &cal["lunar"];
    let palaces = mang(c.get("palaces"));
    let by = |b: &str| palaces.iter().rev().find(|p| p["branch"] == b);
    let luu_items = mang(hoac_obj(hz.get("luu_nien_sihua")).get("items"));
    let luu: Map<String, Value> = luu_items
        .iter()
        .map(|s| (f(&s["star_han"]), s["type"].clone()))
        .collect();
    let sihua_ds: Vec<String> = mang(c.get("year_sihua"))
        .iter()
        .map(|s| format!("{} {}", f(&s["star_vi"]), f(&s["type"])))
        .collect();
    let sihua = sihua_ds.join(", ");
    let center = [
        format!(
            "**Âm lịch**<br>{}/{}{} năm {}<br>giờ {}",
            f(&lunar["day"]),
            f(&lunar["month"]),
            if dung(lunar.get("is_leap_month")) {
                " nhuận"
            } else {
                ""
            },
            f(&lunar["year_can_chi_vi"]),
            f(&cal["hour_branch_vi"])
        ),
        format!(
            "Mệnh ở **{}**<br>Thân ở ô {}<br>{}",
            f(&c["menh"]["branch_vi"]),
            f(&c["than"]["palace_vi"]),
            f(&c["cuc"]["name_vi"])
        ),
        format!("**Tứ hóa năm sinh**<br>{}", sihua_ds.join("<br>")),
        if dung(hz.get("query_lunar_year")) {
            format!(
                "**Năm xem {}**<br>{} · {} tuổi mụ",
                f(&hz["query_lunar_year"]),
                f(get_or(&hz, "year_can_chi_vi", &json!(""))),
                f(&hz["nominal_age_tuoi_mu"])
            )
        } else {
            String::new()
        },
    ];
    let mut rows = Vec::new();
    let mut k = 0;
    for row in TUVI_LAYOUT {
        let mut out = Vec::new();
        for b in row {
            match b {
                None => {
                    out.push(center[k].clone());
                    k += 1;
                }
                Some(b) => out.push(by(b).map_or_else(String::new, |p| palace_cell(p, &hz, &luu))),
            }
        }
        rows.push(out);
    }
    let mut lines = vec!["## Lá số Tử Vi".to_owned(), String::new()];
    lines.extend(table(&rows, &[" "; 4], ":---:"));
    lines.extend([
        String::new(),
        "> **Cách đọc.** Mỗi ô là một cung. Dòng đầu là tên cung và can chi; kế đó là sao chính kèm độ sáng, \
         rồi phụ tinh. Chữ đậm sau tên sao là tứ hóa năm sinh; chữ nghiêng *lưu* là tứ hóa của năm xem. \
         ĐH là đại hạn (vận 10 năm), TH là tiểu hạn (vận năm), TT là Thái Tuế. Dấu ° là sao an theo dị bản."
            .to_owned(),
        String::new(),
    ]);
    if !sihua.is_empty() {
        lines.push(format!("- Tứ hóa năm sinh: {sihua}"));
    }
    if !luu_items.is_empty() {
        let ds: Vec<String> = luu_items
            .iter()
            .map(|s| format!("{} {}", f(&s["star_vi"]), f(&s["type"])))
            .collect();
        lines.push(format!(
            "- Tứ hóa năm xem {} (cách dùng thông dụng, Toàn Thư không có bài riêng): {}",
            f(get_or(&hz, "query_lunar_year", &json!(""))),
            ds.join(", ")
        ));
    }
    if dung(c.get("menh_chu")) {
        lines.push(format!(
            "- Mệnh chủ: {}. Thân chủ: {}",
            f(&c["menh_chu"]["vi"]),
            f(&c["than_chu"]["vi"])
        ));
    }
    let menh = palaces.iter().find(|p| p["name_vi"] == "Mệnh");
    let tp = hoac_obj(menh.and_then(|m| m.get("tam_phuong_tu_chinh")));
    if let Some(menh) = menh
        && dung(Some(menh))
        && dung(Some(&tp))
    {
        let names = |n: &str| palaces.iter().rev().find(|p| p["name_vi"] == n);
        let doi = tp
            .get("doi_cung")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let hop: Vec<String> = mang(tp.get("tam_hop"))
            .iter()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect();
        let stars = |n: &str| -> String {
            let ms: Vec<String> = names(n)
                .map_or_default(|p| mang(p.get("main_stars")))
                .iter()
                .map(|s| f(&s["vi"]))
                .collect();
            if ms.is_empty() {
                "không có sao chính".to_owned()
            } else {
                ms.join(", ")
            }
        };
        lines.extend([
            String::new(),
            "### Tam phương tứ chính của cung Mệnh".to_owned(),
            String::new(),
            "Bốn cung sách bảo xem cùng nhau: cung Mệnh, cung đối diện và hai cung tam hợp."
                .to_owned(),
            String::new(),
        ]);
        let mut bang = vec![vec![
            format!("**Mệnh** ({})", f(&menh["branch_vi"])),
            "cung đang xem".to_owned(),
            stars("Mệnh"),
        ]];
        let doi_co = doi.as_deref().and_then(names);
        if let (Some(d), Some(p)) = (&doi, doi_co) {
            bang.push(vec![
                format!("**{d}** ({})", f(&p["branch_vi"])),
                "đối cung".to_owned(),
                stars(d),
            ]);
        }
        let hop_co: Vec<&String> = hop.iter().filter(|n| names(n).is_some()).collect();
        for n in &hop_co {
            let p = names(n).map_or(Value::Null, Clone::clone);
            bang.push(vec![
                format!("**{n}** ({})", f(&p["branch_vi"])),
                "tam hợp".to_owned(),
                stars(n),
            ]);
        }
        lines.extend(table(&bang, &["Cung", "Vị trí", "Sao chính"], "---"));
        if use_mermaid {
            let node = |i: usize, n: &str| {
                let bvi = names(n).map_or(Value::Null, |p| p["branch_vi"].clone());
                format!(
                    "  N{i}[\"{} · {}<br/>{}\"]",
                    label(n),
                    label_v(&bvi),
                    label(&stars(n))
                )
            };
            let mut g = vec!["flowchart TD".to_owned(), node(0, "Mệnh")];
            if let (Some(d), Some(_)) = (&doi, doi_co) {
                g.push(node(1, d));
                g.push("  N0 ---|đối cung| N1".to_owned());
            }
            for (i, n) in hop_co.iter().enumerate() {
                g.push(node(i + 2, n));
                g.push(format!("  N0 ---|tam hợp| N{}", i + 2));
            }
            g.push("  style N0 stroke-width:3px".to_owned());
            lines.push(String::new());
            lines.extend(mermaid(g));
        }
    }
    lines
}

// ---------- Bát Tự ----------

const COLS: [(&str, &str); 4] = [
    ("year", "Trụ năm"),
    ("month", "Trụ tháng"),
    ("day", "Trụ ngày"),
    ("hour", "Trụ giờ"),
];

fn pv(k: &str) -> String {
    match k {
        "year" => "năm",
        "month" => "tháng",
        "day" => "ngày",
        "hour" => "giờ",
        "liunian" => "năm xem",
        "dayun" => "đại vận",
        _ => return k.to_owned(),
    }
    .to_owned()
}

/// `int(x)` của Python cho số (cắt phần lẻ).
fn int_py(v: &Value) -> i64 {
    match v {
        Value::Number(n) => n.as_i64().unwrap_or_else(|| {
            #[expect(clippy::cast_possible_truncation, reason = "int() cắt phần lẻ")]
            let i = n.as_f64().unwrap_or_default().trunc() as i64;
            i
        }),
        Value::Bool(b) => i64::from(*b),
        _ => 0,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "theo đúng hàm `bat_tu_section` của bản Python"
)]
fn bat_tu_section(bt: &Map<String, Value>, ve: Mermaid) -> Vec<String> {
    let use_mermaid = ve == Mermaid::Co;
    let p_all = &bt["pillars"];
    let dm = &bt["day_master"];
    let row = |name: &str, fun: &dyn Fn(&Value, &str) -> Value| -> Vec<String> {
        let mut r = vec![format!("**{name}**")];
        r.extend(COLS.iter().map(|(k, _)| cell(&fun(&p_all[*k], k))));
        r
    };
    let hidden = |p: &Value| -> String {
        mang(p.get("hidden_stems"))
            .iter()
            .map(|s| {
                let st = f(&s["stem"]);
                let mut x = format!("{} {st}", can_vi(&st).map_or(st.clone(), str::to_owned));
                if dung(s.get("ten_god")) {
                    x.push(' ');
                    x.push_str(&f(&s["ten_god"]["vi"]));
                }
                if dung(s.get("main_qi")) {
                    x.push_str(" (bản khí)");
                }
                x
            })
            .collect::<Vec<_>>()
            .join("<br>")
    };
    let rong = json!("");
    let rows = vec![
        row("Thập thần", &|p, k| {
            if k == "day" {
                json!("**Nhật chủ**")
            } else {
                get_or(&hoac_obj(p.get("stem_ten_god")), "vi", &rong).clone()
            }
        }),
        row("Can", &|p, _| {
            let st = f(&p["stem"]);
            json!(format!(
                "**{st}** {} · {}",
                can_vi(&st).unwrap_or_default(),
                f(&p["stem_element"])
            ))
        }),
        row("Chi", &|p, _| {
            let b = f(&p["branch"]);
            json!(format!(
                "**{b}** {} · {}",
                chi_vi(&b).unwrap_or_default(),
                f(&p["branch_element"])
            ))
        }),
        {
            let mut r = vec!["**Tàng can**".to_owned()];
            r.extend(COLS.iter().map(|(k, _)| hidden(&p_all[*k])));
            r
        },
        row("Nạp âm", &|p, _| {
            get_or(&hoac_obj(p.get("nap_am")), "vi", &rong).clone()
        }),
        row("Trường sinh", &|p, _| {
            let vi = get_or(&hoac_obj(p.get("truong_sinh")), "vi", &rong).clone();
            if dung(p.get("void_by_day")) {
                json!(format!("{} · Không vong", f(&vi)))
            } else {
                vi
            }
        }),
    ];
    let mut lines = vec!["## Bát Tự (bốn trụ)".to_owned(), String::new()];
    let mut header = vec![" "];
    header.extend(COLS.iter().map(|(_, n)| *n));
    lines.extend(table(&rows, &header, ":---:"));
    let dms = f(&dm["stem"]);
    lines.extend([
        String::new(),
        format!(
            "> **Cách đọc.** Bốn cột là năm, tháng, ngày, giờ sinh. Can của trụ ngày là Nhật chủ, chữ đại diện cho \
             người xem: **{} {dms}** ({} {}). Thập thần là quan hệ của từng chữ với Nhật chủ.",
            can_vi(&dms).unwrap_or_default(),
            f(&dm["polarity"]),
            f(&dm["element"])
        ),
        String::new(),
    ]);
    let tally = hoac_obj(hoac_obj(bt.get("element_tally_raw")).get("counts"));
    if dung(Some(&tally)) {
        lines.extend([
            "### Ngũ hành trong bốn trụ".to_owned(),
            String::new(),
            "Đếm thô 4 can và bản khí của 4 chi, mỗi chữ 1. Chỉ để nhìn nhanh, không phải kết luận vượng nhược."
                .to_owned(),
            String::new(),
        ]);
        let khong = json!(0);
        let bang: Vec<Vec<String>> = ELEMENTS
            .iter()
            .map(|e| {
                let n = get_or(&tally, e, &khong);
                let hinh = "█".repeat(usize::try_from(int_py(n)).unwrap_or(0));
                vec![
                    (*e).to_owned(),
                    f(n),
                    if hinh.is_empty() {
                        "·".to_owned()
                    } else {
                        hinh
                    },
                ]
            })
            .collect();
        lines.extend(table(&bang, &["Hành", "Số chữ", "Hình"], "---"));
        if use_mermaid && ELEMENTS.iter().any(|e| dung(tally.get(*e))) {
            let mut g = vec![
                "pie showData".to_owned(),
                "  title Ngũ hành trong bốn trụ".to_owned(),
            ];
            g.extend(
                ELEMENTS
                    .iter()
                    .filter(|e| dung(tally.get(**e)))
                    .map(|e| format!("  \"{e}\" : {}", int_py(&tally[*e]))),
            );
            lines.push(String::new());
            lines.extend(mermaid(g));
        }
        lines.push(String::new());
    }
    let rels = mang(bt.get("relations"));
    if !rels.is_empty() {
        lines.extend(["### Hợp, xung, hình, hại".to_owned(), String::new()]);
        for x in &rels {
            let hoa = if dung(x.get("transforms_to")) {
                format!(" (hóa {})", f(&x["transforms_to"]))
            } else {
                String::new()
            };
            let giua: Vec<String> = mang(x.get("between")).iter().map(|k| pv(&f(k))).collect();
            lines.push(format!(
                "- **{}** {}{hoa}: trụ {}",
                f(&x["vi"]),
                f(get_or(x, "text_vi", &rong)),
                giua.join(" và ")
            ));
        }
        lines.push(String::new());
    }
    let mut sats: Vec<(Value, Value, Vec<Value>)> = Vec::new();
    for t in mang(bt.get("than_sat")) {
        if dung(t.get("at")) {
            let id = t["id"].clone();
            let vi_tri = if let Some(i) = sats.iter().position(|(k, _, _)| *k == id) {
                i
            } else {
                sats.push((id, t["vi"].clone(), Vec::new()));
                sats.len() - 1
            };
            let cu = sats[vi_tri].2.clone();
            let them: Vec<Value> = mang(t.get("at"))
                .into_iter()
                .filter(|k| !cu.contains(k))
                .collect();
            sats[vi_tri].2.extend(them);
        }
    }
    if !sats.is_empty() {
        lines.extend(["### Thần sát rơi vào bốn trụ".to_owned(), String::new()]);
        let bang: Vec<Vec<String>> = sats
            .iter()
            .map(|(_, vi, at)| {
                let o: Vec<String> = ["year", "month", "day", "hour"]
                    .iter()
                    .filter(|k| at.iter().any(|a| a == **k))
                    .map(|k| pv(k))
                    .collect();
                vec![f(vi), o.join(", ")]
            })
            .collect();
        lines.extend(table(&bang, &["Thần sát", "Ở trụ"], "---"));
        lines.push(String::new());
    }
    let mut tham_khao = Vec::new();
    let pillars = hoac_obj(bt.get("pillars"));
    for t in mang(bt.get("than_sat_tham_khao")) {
        let targets = mang(t.get("targets"));
        let at: Vec<&str> = ["year", "month", "day", "hour"]
            .into_iter()
            .filter(|k| {
                let b = hoac_obj(pillars.get(*k))
                    .get("branch")
                    .cloned()
                    .unwrap_or(Value::Null);
                targets.contains(&b)
            })
            .collect();
        if !at.is_empty() {
            let tv: Vec<String> = mang(t.get("targets_vi")).iter().map(f).collect();
            tham_khao.push(format!(
                "- {}, {}: {} ở trụ {}",
                f(get_or(&t, "basis_vi", &rong)),
                f(get_or(&t, "position_vi", &rong)),
                tv.join(", "),
                at.iter().map(|k| pv(k)).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    if !tham_khao.is_empty() {
        lines.extend([
            "### Tham khảo: Nhận can âm (dị bản, không tính điểm)".to_owned(),
            String::new(),
        ]);
        lines.extend(tham_khao);
        lines.push(String::new());
    }
    let dy = hoac_obj(bt.get("dayun"));
    let ln = hoac_obj(bt.get("liunian"));
    let steps = mang(dy.get("pillars"));
    if !steps.is_empty() {
        let now = ln
            .get("dayun_in_effect_mid_year")
            .cloned()
            .unwrap_or(Value::Null);
        let way = if dy.get("direction").and_then(Value::as_str) == Some("FORWARD") {
            "thuận"
        } else {
            "nghịch"
        };
        let start = dau_phay(&bo_ngoac_cuoi(&hoac_rong(dy.get("start_age_vi"))));
        let them = if now.as_str() == Some("BEFORE_FIRST_DAYUN") {
            " Chưa vào vận đầu tiên.".to_owned()
        } else if dung(Some(&now)) && dung(ln.get("year")) {
            format!(
                " Năm {} đang ở vận **{} {}**.",
                f(&ln["year"]),
                ganzhi_vi(Some(&now)),
                f(&now)
            )
        } else {
            String::new()
        };
        lines.extend([
            "### Đại vận (vận 10 năm)".to_owned(),
            String::new(),
            format!("Khởi vận lúc {start}, đi {way}.{them}"),
            String::new(),
        ]);
        let bang: Vec<Vec<String>> = steps
            .iter()
            .map(|p| {
                vec![
                    format!(
                        "{}{} {}",
                        if p["ganzhi"] == now { "**▶** " } else { "" },
                        f(&p["vi"]),
                        f(&p["ganzhi"])
                    ),
                    format!("{} tuổi", int_py(&p["start_age_years"])),
                    dmy(Some(get_or(p, "approx_start_local", &rong))),
                    f(get_or(&hoac_obj(p.get("stem_ten_god")), "vi", &rong)),
                ]
            })
            .collect();
        lines.extend(table(
            &bang,
            &["Đại vận", "Từ", "Bắt đầu (ước tính)", "Thập thần"],
            "---",
        ));
        if use_mermaid {
            let mut g = vec!["flowchart LR".to_owned()];
            for (i, p) in steps.iter().enumerate() {
                g.push(format!(
                    "  V{i}[\"{}<br/>{} tuổi\"]",
                    label_v(&p["vi"]),
                    int_py(&p["start_age_years"])
                ));
            }
            g.push(format!(
                "  {}",
                (0..steps.len())
                    .map(|i| format!("V{i}"))
                    .collect::<Vec<_>>()
                    .join(" --> ")
            ));
            for (i, p) in steps.iter().enumerate() {
                if p["ganzhi"] == now {
                    g.push(format!("  style V{i} stroke-width:3px"));
                }
            }
            lines.push(String::new());
            lines.extend(mermaid(g));
        }
    }
    lines
}

// ---------- Hướng nhà ----------

fn huong_grid(m: &Value, dirs: &[Value]) -> Vec<String> {
    let by = |g: &str| dirs.iter().rev().find(|d| d["gua"] == g);
    let rows: Vec<Vec<String>> = BT_LAYOUT
        .iter()
        .map(|r| {
            r.iter()
                .map(|g| match g {
                    None => format!(
                        "**Cung {}**<br>{}<br>{} · {}",
                        f(&m["vi"]),
                        f(&m["group_vi"]),
                        f(&m["ganzhi_vi"]),
                        f(&m["yuan"]["vi"])
                    ),
                    Some(g) => {
                        let d = by(g).cloned().unwrap_or(Value::Null);
                        let st = &d["star"];
                        format!(
                            "**{}** ({})<br>{}<br>*{}*",
                            f(&d["direction_vi"]),
                            f(&d["gua_vi"]),
                            f(&st["vi"]),
                            bt_group(chuoi(&st["group"]))
                        )
                    }
                })
                .collect()
        })
        .collect();
    table(&rows, &[" "; 3], ":---:")
}

fn huong_nha_section(nha: &Value) -> Vec<String> {
    let m = &nha["menh"];
    let dirs = mang(nha.get("directions"));
    let mut lines = vec!["## Hướng nhà (Bát Trạch)".to_owned(), String::new()];
    lines.extend(huong_grid(m, &dirs));
    lines.extend([
        String::new(),
        "> **Cách đọc.** Bảng xếp như la bàn, hướng Nam ở trên. Theo sách Dương Trạch Thập Thư: hướng có sao tốt \
         thì đặt cửa, chỗ ở; hướng có sao xấu thì đặt chỗ phụ. Vợ chồng khác cung thì sách lấy cung người chồng."
            .to_owned(),
    ]);
    let nhom = |g: &str| -> Vec<String> {
        dirs.iter()
            .filter(|d| d["star"]["group"] == g)
            .map(|d| format!("{} ({})", f(&d["direction_vi"]), f(&d["star"]["vi"])))
            .collect()
    };
    lines.extend([
        String::new(),
        format!("- Sao tốt ở: {}", nhom("cat").join(", ")),
        format!("- Sao xấu ở: {}", nhom("hung").join(", ")),
    ]);
    if dung(nha.get("alt")) {
        let a = &nha["alt"];
        lines.extend([
            String::new(),
            format!(
                "### Nếu tính năm theo Lập Xuân ({})",
                f(&a["menh"]["ganzhi_vi"])
            ),
            String::new(),
            "Sinh giữa Tết và Lập Xuân nên có hai cách lấy năm; sách không nói rõ lấy mốc nào."
                .to_owned(),
            String::new(),
        ]);
        lines.extend(huong_grid(&a["menh"], &mang(a.get("directions"))));
    }
    lines
}

fn footer(release: &str) -> Vec<String> {
    vec![
        String::new(),
        "---".to_owned(),
        String::new(),
        format!(
            "*Khảo Huyền Kinh {release}. Tra cứu theo sách cổ, để tham khảo. \
             File này do người xem tự tải về; máy chủ không lưu ngày sinh.*"
        ),
        String::new(),
    ]
}

fn ket_thuc(lines: &[String]) -> String {
    let text = lines.join("\n");
    format!("{}\n", text.trim_end_matches(la_khoang_trang_py))
}

/// `item in (None, "")` của Python.
fn la_none_hay_rong(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null)) || v.is_some_and(|x| x == "")
}

#[expect(
    clippy::too_many_lines,
    reason = "theo đúng hàm `la_so` của bản Python"
)]
fn la_so(inp: &Map<String, Value>, run: Chay, ve: Mermaid, release: &str) -> Result<Value, Loi> {
    let use_mermaid = ve == Mermaid::Co;
    let inp_v = Value::Object(inp.clone());
    let tv = run.json("tu-vi", &inp_v)?;
    if !dung(tv.get("ok")) {
        return Ok(Value::Object(tv));
    }
    let cal = tv.get("calendar").cloned().ok_or(Loi::NoiBo("KeyError"))?;
    let ni = hoac_obj(tv.get("normalized_input"));
    let gender = match inp.get("gender") {
        Some(g) if dung(Some(g)) => g.clone(),
        _ => json!("nam"),
    };
    let la_nam = gender == "nam";
    let bt_raw = hoac_rong(inp.get("birth_time"));
    let hhmm: String = {
        let cs: Vec<char> = bt_raw.chars().collect();
        cs[cs.len().saturating_sub(5)..].iter().collect()
    };
    // Ngày sinh thật: sinh 23:00–23:59 và chọn "tính sang ngày hôm sau" thì `solar_date_used` đã cộng
    // một ngày; Bát Tự tự áp `late_zi_rule` với ngày giờ thật, gửi ngày đã cộng thì trụ ngày lệch hai lần.
    let sinh = ngay_sinh_that(&cal);
    let mut bat_in = Map::new();
    bat_in.insert("sex".into(), gender.clone());
    bat_in.insert("birth_time".into(), json!(format!("{sinh} {hhmm}")));
    for k in ["query_year", "utc_offset", "late_zi_rule"] {
        if !la_none_hay_rong(inp.get(k)) {
            bat_in.insert(k.into(), inp[k].clone());
        }
    }
    let bt = run.json("bat-tu", &Value::Object(bat_in))?;
    let yp = if dung(bt.get("ok")) {
        hoac_obj(bt.get("pillars")).get("year").cloned()
    } else {
        None
    };
    let mut nha_in = json!({"year": cal["lunar"]["year"], "gender": gender});
    if let Some(yp) = yp.filter(|y| dung(Some(y))) {
        let (s, b) = (&yp["stem"], &yp["branch"]);
        let (Some(s), Some(b)) = (s.as_str(), b.as_str()) else {
            return Err(Loi::NoiBo("TypeError"));
        };
        nha_in["year_ganzhi_lichun"] = json!(format!("{s}{b}"));
    }
    let nha = bat_trach::build(&nha_in).unwrap_or_else(|_| json!({"ok": false}));
    let mut so_in = inp.clone();
    let nhan = match inp.get("label") {
        Some(l) if dung(Some(l)) => l.clone(),
        _ => json!("Lá số"),
    };
    so_in.insert("label".into(), nhan);
    let so = run.dinh_dang("van-menh", &Value::Object(so_in), "md")?;

    let lunar = &cal["lunar"];
    let name: String = cell(&match inp.get("label") {
        Some(l) if dung(Some(l)) => l.clone(),
        _ => json!(""),
    })
    .chars()
    .take(60)
    .collect();
    let title = if name.is_empty() {
        "# Lá số".to_owned()
    } else {
        format!("# Lá số: {name}")
    };
    let chu_nhuan = if dung(lunar.get("is_leap_month")) {
        " nhuận"
    } else {
        ""
    };
    let lunar_txt = format!(
        "{} tháng {}{chu_nhuan} năm {} ({}), giờ {}",
        f(&lunar["day"]),
        f(&lunar["month"]),
        f(&lunar["year_can_chi_vi"]),
        f(&lunar["year"]),
        f(&cal["hour_branch_vi"])
    );
    let utc = match ni.get("utc_offset") {
        None => "7".to_owned(),
        Some(v @ (Value::Number(_) | Value::Bool(_))) => g_cua(v),
        // `format(None, "g")`, `format("...", "g")`: TypeError / ValueError.
        Some(_) => return Err(Loi::NoiBo("TypeError")),
    };
    let nam_xem = match ni.get("query_year") {
        Some(x) if dung(Some(x)) => f(x),
        _ => hoac_rong(inp.get("query_year")),
    };
    let mut lines = vec![
        title,
        String::new(),
        format!("> {DISCLAIMER}"),
        String::new(),
    ];
    lines.extend(table(
        &[
            vec![
                "Dương lịch".to_owned(),
                format!("{}, {hhmm}", dmy(Some(&json!(sinh)))),
            ],
            vec!["Âm lịch".to_owned(), lunar_txt],
            vec![
                "Giới tính".to_owned(),
                if la_nam { "Nam" } else { "Nữ" }.to_owned(),
            ],
            vec!["Năm xem".to_owned(), nam_xem],
            vec!["Múi giờ".to_owned(), format!("UTC+{utc}")],
        ],
        &["Mục", "Giá trị"],
        "---",
    ));
    lines.extend([
        String::new(),
        "**Trong file này:** lá số Tử Vi, Bát Tự (bốn trụ), hướng nhà, rồi phần chữ chi tiết của Sổ vận mệnh \
         (dòng thời gian, lời sách, ghi chú nguồn)."
            .to_owned(),
        String::new(),
    ]);
    if use_mermaid {
        lines.extend([
            "*Vài hình vẽ dùng Mermaid. Trình đọc không vẽ được thì sẽ hiện thành khối chữ; \
             nội dung ấy đã có sẵn ở bảng ngay phía trên hình.*"
                .to_owned(),
            String::new(),
        ]);
    }
    lines.extend(tu_vi_section(&tv, ve));
    if dung(bt.get("ok")) {
        lines.push(String::new());
        lines.extend(bat_tu_section(&bt, ve));
    }
    if dung(nha.get("ok")) {
        lines.push(String::new());
        lines.extend(huong_nha_section(&nha));
    }
    if dung(so.get("ok")) && dung(so.get("text")) {
        let text = f(&so["text"]);
        let body: Vec<&str> = text.split('\n').collect();
        if let Some(start) = body.iter().position(|x| x.starts_with("## ")) {
            lines.extend([
                String::new(),
                "---".to_owned(),
                String::new(),
                "# Sổ vận mệnh (phần chữ chi tiết)".to_owned(),
                String::new(),
            ]);
            lines.extend(body[start..].iter().map(|s| (*s).to_owned()));
        }
    }
    let rel = match tv.get("release") {
        Some(r) if dung(Some(r)) => f(r),
        _ => release.to_owned(),
    };
    lines.extend(footer(&rel));
    let slug = format!("{}-{}", sinh, if la_nam { "nam" } else { "nu" });
    Ok(
        json!({"ok": true, "schema": SCHEMA, "kind": "la-so", "mermaid": use_mermaid,
              "filename": format!("khk-la-so-{slug}.md"), "text": ket_thuc(&lines)}),
    )
}

// ---------- Mai Hoa ----------

fn hex_art(bits: &Value, moving: Option<&Value>) -> Vec<String> {
    (0..6)
        .rev()
        .map(|i| {
            let dong = moving.is_some_and(|m| match m {
                Value::Number(n) => n.as_f64() == Some(f64::from(i + 1)),
                Value::Bool(b) => i32::from(*b) == i + 1,
                _ => false,
            });
            let mark = if dong { "  ◀ hào động" } else { "" };
            let vach = if dung(bits.get(usize::try_from(i).unwrap_or(0))) {
                "━━━━━━━━━━━"
            } else {
                "━━━━   ━━━━"
            };
            format!("{vach}   hào {}{mark}", i + 1)
        })
        .collect()
}

/// `re.sub(r"^[A-Z0-9_]+:\s*", "", w)`.
fn bo_ma(w: &str) -> String {
    let n = w
        .bytes()
        .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_')
        .count();
    if n > 0 && w[n..].starts_with(':') {
        w[n + 1..].trim_start_matches(la_khoang_trang_py).to_owned()
    } else {
        w.to_owned()
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "theo đúng hàm `mai_hoa` của bản Python"
)]
fn mai_hoa(inp: &Map<String, Value>, run: Chay, ve: Mermaid, release: &str) -> Result<Value, Loi> {
    let use_mermaid = ve == Mermaid::Co;
    let r = run.json("mai-hoa", &Value::Object(inp.clone()))?;
    if !dung(r.get("ok")) {
        return Ok(Value::Object(r));
    }
    let (main, changed, mutual) = (&r["main"], &r["changed"], &r["mutual"]);
    let rel = hoac_obj(r.get("relations"));
    let t = hoac_obj(r.get("time"));
    let rong = json!("");
    let question: String = cell(&match r.get("question") {
        Some(q) if dung(Some(q)) => q.clone(),
        _ => json!(""),
    })
    .chars()
    .take(200)
    .collect();
    let cast = get_or(&t, "cast_time", &rong);
    let cast_s = f(cast);
    let ky_tu_cast: Vec<char> = cast_s.chars().collect();
    let cuoi5: String = ky_tu_cast[ky_tu_cast.len().saturating_sub(5)..]
        .iter()
        .collect();
    let mut lines = vec![
        "# Quẻ Mai Hoa".to_owned(),
        String::new(),
        format!("> {DISCLAIMER}"),
        String::new(),
    ];
    lines.extend(table(
        &[
            vec!["Việc hỏi".to_owned(), question],
            vec![
                "Lúc khởi quẻ".to_owned(),
                format!("{} {cuoi5}", dmy(Some(cast))),
            ],
            vec![
                "Tháng, ngày".to_owned(),
                format!(
                    "tháng {}, ngày {}",
                    ganzhi_vi(t.get("month_ganzhi")),
                    ganzhi_vi(t.get("day_ganzhi"))
                ),
            ],
            vec![
                "Cách khởi".to_owned(),
                if r.get("method").and_then(Value::as_str) == Some("numbers") {
                    "theo số đếm"
                } else {
                    "theo năm tháng ngày giờ"
                }
                .to_owned(),
            ],
        ],
        &["Mục", "Giá trị"],
        "---",
    ));
    lines.extend([
        String::new(),
        "## Quẻ".to_owned(),
        String::new(),
        format!(
            "**Quẻ chủ: {}** ({})",
            f(&main["name_vi"]),
            f(&main["name"])
        ),
        String::new(),
        "```text".to_owned(),
    ]);
    lines.extend(hex_art(&main["bits"], r.get("moving_line")));
    lines.extend([
        "```".to_owned(),
        String::new(),
        format!(
            "**Quẻ biến: {}** ({})",
            f(&changed["name_vi"]),
            f(&changed["name"])
        ),
        String::new(),
        "```text".to_owned(),
    ]);
    lines.extend(hex_art(&changed["bits"], None));
    lines.extend([
        "```".to_owned(),
        String::new(),
        "> **Cách đọc.** Vạch liền là hào dương, vạch đứt là hào âm, đếm từ dưới lên. Hào động đổi âm dương \
         thì quẻ chủ thành quẻ biến. Sách dùng quẻ chủ xem lúc đầu, quẻ hỗ xem diễn biến giữa chừng, \
         quẻ biến xem kết cục."
            .to_owned(),
        String::new(),
    ]);
    let (body, use_) = (&r["body"], &r["use"]);
    let mut rows = vec![
        vec![
            "Thể (người hỏi)".to_owned(),
            format!(
                "{} {}, hành {}",
                f(&body["vi"]),
                f(&body["han"]),
                f(&body["element_vi"])
            ),
            String::new(),
        ],
        vec![
            "Dụng (việc hỏi)".to_owned(),
            format!(
                "{} {}, hành {}",
                f(&use_["vi"]),
                f(&use_["han"]),
                f(&use_["element_vi"])
            ),
            if dung(rel.get("use")) {
                format!("Dụng {}", f(&rel["use"]["relation_vi"]))
            } else {
                String::new()
            },
        ],
    ];
    for (key, name) in [
        ("mutual_upper", "Quẻ hỗ, phần trên"),
        ("mutual_lower", "Quẻ hỗ, phần dưới"),
        ("changed", "Quẻ biến"),
    ] {
        if dung(rel.get(key)) {
            let tg = &rel[key]["trigram"];
            rows.push(vec![
                name.to_owned(),
                format!(
                    "{} {}, hành {}",
                    f(&tg["vi"]),
                    f(&tg["han"]),
                    f(&tg["element_vi"])
                ),
                f(&rel[key]["relation_vi"]),
            ]);
        }
    }
    lines.extend(["## Thể và Dụng".to_owned(), String::new()]);
    lines.extend(table(&rows, &["Vai", "Quẻ đơn", "Quan hệ với Thể"], "---"));
    lines.push(String::new());
    let season = hoac_obj(r.get("season"));
    if dung(season.get("season_vi")) {
        lines.extend([
            format!("- Mùa lúc khởi quẻ: {}", f(&season["season_vi"])),
            String::new(),
        ]);
    }
    if use_mermaid {
        lines.extend(mermaid(vec![
            "flowchart LR".to_owned(),
            format!(
                "  A[\"Quẻ chủ<br/>{}\"] --> B[\"Quẻ hỗ<br/>{}\"]",
                label_v(&main["name_vi"]),
                label_v(&mutual["name"])
            ),
            format!(
                "  B --> C[\"Quẻ biến<br/>{}\"]",
                label_v(&changed["name_vi"])
            ),
        ]));
        lines.push(String::new());
    }
    let notes: Vec<String> = mang(r.get("warnings"))
        .iter()
        .map(|w| bo_ma(&py_str(w)))
        .collect();
    if !notes.is_empty() {
        lines.extend(["## Ghi chú nguồn".to_owned(), String::new()]);
        for n in notes {
            let mut cs = n.chars();
            let dau: String = cs.next().map_or_default(|c| c.to_uppercase().collect());
            lines.push(format!("- {dau}{}", cs.as_str()));
        }
    }
    lines.extend(footer(release));
    let ngay: String = ky_tu_cast
        .iter()
        .take(10)
        .filter(|c| c.is_ascii_digit())
        .collect();
    let ngay = if ngay.is_empty() {
        "que".to_owned()
    } else {
        ngay
    };
    Ok(
        json!({"ok": true, "schema": SCHEMA, "kind": "mai-hoa", "mermaid": use_mermaid,
              "filename": format!("khk-mai-hoa-{ngay}.md"), "text": ket_thuc(&lines)}),
    )
}

/// `build(payload, run)` của `xuat_md.py`.
///
/// # Errors
///
/// `INPUT_NOT_OBJECT` (400), `KIND_INVALID`, `INPUT_INVALID` (422) và lỗi của các môn.
pub(crate) fn build(payload: &Value, run: Chay, release: &str) -> Result<Value, Loi> {
    let Value::Object(p) = payload else {
        return Err(super::khong_phai_object().into());
    };
    let kind = p.get("kind").unwrap_or(&Value::Null);
    if kind.is_array() || kind.is_object() {
        // `kind not in BUILDERS` với list / dict: TypeError (không băm được).
        return Err(Loi::NoiBo("TypeError"));
    }
    let kind = kind.as_str().filter(|k| *k == "la-so" || *k == "mai-hoa");
    let Some(kind) = kind else {
        return Err(ApiError::new(
            422,
            "KIND_INVALID",
            "kind phải là một trong: la-so, mai-hoa",
        )
        .into());
    };
    let Some(Value::Object(inp)) = p.get("input") else {
        return Err(ApiError::new(
            422,
            "INPUT_INVALID",
            "input là JSON object, giống dữ liệu gửi cho môn tương ứng",
        )
        .into());
    };
    let ve = if p.get("mermaid") == Some(&Value::Bool(false)) {
        Mermaid::Khong
    } else {
        Mermaid::Co
    };
    if kind == "la-so" {
        la_so(inp, run, ve, release)
    } else {
        mai_hoa(inp, run, ve, release)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{bo_ma, bo_ngoac_cuoi, cell, dau_phay, dmy, label};

    #[test]
    fn chu_nhu_python() {
        assert_eq!(cell(&json!("a | b\n  c")), "a / b c");
        assert_eq!(cell(&json!(" a  b ")), "a  b");
        assert_eq!(bo_ngoac_cuoi("Tử Vi (dị bản)"), "Tử Vi");
        assert_eq!(bo_ngoac_cuoi("A (b) C (d)"), "A");
        assert_eq!(bo_ngoac_cuoi("A (b) C"), "A (b) C");
        assert_eq!(dau_phay("3.5 tuổi 1.2.3"), "3,5 tuổi 1,2.3");
        assert_eq!(dmy(Some(&json!("2026-11-22 09:30"))), "22/11/2026");
        assert_eq!(dmy(Some(&json!("x"))), "x");
        assert_eq!(label("a\"b[c]"), "a b c");
        assert_eq!(bo_ma("SEASON_X: mùa"), "mùa");
        assert_eq!(bo_ma("không mã"), "không mã");
    }
}
