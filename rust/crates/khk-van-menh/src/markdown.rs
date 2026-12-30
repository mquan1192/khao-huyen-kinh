//! Sổ Markdown cho người đọc (`render_md` của bản Python): mã máy đổi thành lời thường, can chi
//! đọc tiếng Việt kèm chữ Hán, ngày viết dd/mm/yyyy. Chỉ đổi cách viết; số liệu giữ như JSON.

use std::fmt::Write as _;

use khk_tu_vi::can_chi::{CAN, CAN_VI, CHI, CHI_VI};
use serde_json::Value;

use crate::py::{dung, str_opt, str_py};
use crate::{LoiSo, chuoi, ten_than_vi};

/// Mười thập thần theo thứ tự `TEN_GOD_VI` của bản Python (thứ tự thay chữ trong lưu ý).
const THAP_THAN: [&str; 10] = [
    "比肩", "劫財", "食神", "傷官", "偏財", "正財", "七殺", "正官", "偏印", "正印",
];

fn tv_calendar(code: &str) -> Option<&'static str> {
    (code == "VN_AMLICH_UTC7_V1").then_some("âm lịch tính theo giờ Việt Nam (UTC+7)")
}

fn tv_hour(code: &str) -> Option<&'static str> {
    (code == "DOUBLE_HOUR_ZI_23_00").then_some("giờ Tý bắt đầu từ 23 giờ")
}

fn tv_day(code: &str) -> Option<&'static str> {
    match code {
        "NOT_APPLICABLE_NOT_23H" => Some(""),
        "LATE_ZI_NEXT_DAY" => {
            Some("sinh từ 23 giờ thì tính sang ngày hôm sau (theo lựa chọn đã khai)")
        }
        "LATE_ZI_SAME_DAY" => Some("sinh từ 23 giờ thì giữ ngày cũ (theo lựa chọn đã khai)"),
        _ => None,
    }
}

fn bt_calendar(code: &str) -> Option<&'static str> {
    (code == "KHK_LICH_TIET_KHI_JPL_V1").then_some("tiết khí tính theo số liệu thiên văn JPL")
}

fn ranh_gioi(code: &str) -> Option<&'static str> {
    match code {
        "立春" => Some("Lập Xuân (立春)"),
        "節" => Some("12 tiết (節)"),
        _ => None,
    }
}

/// Trạng thái nguyệt lệnh của engine: chỉ thuật lại quy tắc của sách, không kết luận.
fn nguyet_lenh(code: &str) -> Option<&'static str> {
    match code {
        "REVIEW" => Some("QMystic chưa có quy tắc nào khớp, nên không kết luận"),
        "FORMATION_SUPPORTED" => {
            Some("theo quy tắc của sách, có dấu hiệu đỡ cho nguyệt lệnh (thành cách)")
        }
        "FAILURE_RISK" => {
            Some("theo quy tắc của sách, có dấu hiệu làm hỏng nguyệt lệnh (phá cách)")
        }
        "MIXED_REQUIRES_RESCUE_ANALYSIS" => Some(
            "theo quy tắc của sách, có cả dấu hiệu đỡ lẫn dấu hiệu làm hỏng; cần người biết xem kỹ",
        ),
        _ => None,
    }
}

/// Vượng nhược chỉ có khi người dùng khai; chữ Hán là nguyên chữ engine ghi.
fn vuong_nhuoc(code: &str) -> Option<&'static str> {
    match code {
        "UNRESOLVED" => {
            Some("chưa khai. QMystic không tự định; chỉ ghi khi anh/chị hoặc thầy khai rõ")
        }
        "宜洩宜傷" => Some(
            "đã khai là vượng (mạnh). Hướng theo truyền thống: 宜洩宜傷 (tạm dịch: nên tiết bớt, nên chế bớt)",
        ),
        "喜幫喜助" => Some(
            "đã khai là nhược (yếu). Hướng theo truyền thống: 喜幫喜助 (tạm dịch: mừng được giúp, được trợ)",
        ),
        "極端不可按普通扶抑直接反推" => Some(
            "đã khai là cực vượng hoặc cực nhược. Hướng theo truyền thống: 極端不可按普通扶抑直接反推 \
             (tạm dịch: trường hợp cực đoan, không suy thẳng theo phép phù ức thông thường)",
        ),
        _ => None,
    }
}

/// Lời thường của một mã; mã chưa có lời thì giữ nguyên mã (`_plain`).
fn loi_thuong(bang: fn(&str) -> Option<&'static str>, code: &Value) -> String {
    code.as_str()
        .and_then(bang)
        .map_or_else(|| format!("quy ước `{}`", str_py(code)), str::to_owned)
}

fn vi_tri<const N: usize>(bang: &[&str; N], c: char) -> Option<usize> {
    let mut b = [0_u8; 4];
    let s: &str = c.encode_utf8(&mut b);
    bang.iter().position(|x| *x == s)
}

/// Can chi chữ Hán thành tiếng Việt kèm chữ Hán: 丙午 → Bính Ngọ 丙午 (`_gz`).
fn can_chi(v: Option<&Value>) -> String {
    let s = match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => str_py(v),
    };
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if let (Some(a), Some(b)) = (
            vi_tri(&CAN, c[i]),
            c.get(i + 1).and_then(|x| vi_tri(&CHI, *x)),
        ) {
            let _ = write!(out, "{} {} {}{}", CAN_VI[a], CHI_VI[b], c[i], c[i + 1]);
            i += 2;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Can kèm âm đọc: 甲 → Giáp 甲 (`_stem`).
fn can(han: &str) -> String {
    CAN.iter()
        .position(|x| *x == han)
        .map_or_else(|| han.to_owned(), |i| format!("{} {han}", CAN_VI[i]))
}

/// `'1990-05-15 14:30'` → `'14:30 ngày 15/05/1990'`; `'1990-05-15'` → `'15/05/1990'` (`_dmy`).
fn ngay_vn(v: Option<&Value>) -> String {
    let s = match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => str_py(v),
    };
    let c: Vec<char> = s.chars().collect();
    let so = |a: usize, n: usize| c.len() >= a + n && c[a..a + n].iter().all(char::is_ascii_digit);
    let lay = |a: usize, n: usize| c[a..a + n].iter().collect::<String>();
    if !(so(0, 4) && c.get(4) == Some(&'-') && so(5, 2) && c.get(7) == Some(&'-') && so(8, 2)) {
        return s;
    }
    let ngay = format!("{}/{}/{}", lay(8, 2), lay(5, 2), lay(0, 4));
    let co_gio =
        matches!(c.get(10), Some(' ' | 'T')) && so(11, 2) && c.get(13) == Some(&':') && so(14, 2);
    if co_gio {
        format!("{}:{} ngày {ngay}", lay(11, 2), lay(14, 2))
    } else {
        ngay
    }
}

/// `f"{x:.1f}".replace(".", ",")`.
fn so_le(v: &Value) -> String {
    match v.as_f64() {
        Some(x) => format!("{x:.1}").replace('.', ","),
        None => str_py(v),
    }
}

/// `format(x, "+g")` của Python.
fn dang_g(x: f64) -> String {
    let dau = if x.is_sign_negative() { "-" } else { "+" };
    let a = x.abs();
    if a == 0.0 {
        return format!("{dau}0");
    }
    let e = format!("{a:.5e}");
    let (mant, mu) = e.split_once('e').unwrap_or((&e, "0"));
    let mu: i32 = mu.parse().unwrap_or(0);
    let bo_khong = |s: String| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            s
        }
    };
    if (-4..6).contains(&mu) {
        let le = usize::try_from(5 - mu).unwrap_or(0);
        format!("{dau}{}", bo_khong(format!("{a:.le$}")))
    } else {
        let mau = if mu < 0 { '-' } else { '+' };
        format!(
            "{dau}{}e{mau}{:02}",
            bo_khong(mant.to_owned()),
            mu.unsigned_abs()
        )
    }
}

/// `float(v)` của Python cho múi giờ (đã qua bước kiểm của Tử Vi).
fn so_thuc(v: &Value) -> Result<f64, LoiSo> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::String(s) => crate::py::strip(s).replace('_', "").parse().ok(),
        _ => None,
    }
    .ok_or_else(|| LoiSo::Sap("float() không nhận giá trị này".into()))
}

/// `'[Tử Vi] MA_CANH_BAO: lời'` → `'Tử Vi: lời'` (`_warning_vi`).
fn luu_y(w: &str) -> String {
    let khong_doi = || w.to_owned();
    let Some(sau) = w.strip_prefix('[') else {
        return khong_doi();
    };
    let Some(dong) = sau.find(']') else {
        return khong_doi();
    };
    let nhan = &sau[..dong];
    let Some(con) = sau[dong + 1..].strip_prefix(' ') else {
        return khong_doi();
    };
    if nhan.is_empty() {
        return khong_doi();
    }
    let con = con.strip_prefix("không lập được: ").unwrap_or(con);
    let ma_dai = con
        .bytes()
        .take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
        .count();
    let dung_ma = con.bytes().next().is_some_and(|b| b.is_ascii_uppercase()) && ma_dai >= 2;
    let Some(than) = con[ma_dai..]
        .strip_prefix(": ")
        .filter(|t| dung_ma && !t.is_empty())
    else {
        return khong_doi();
    };
    let mut body = than.replace("engine", "QMystic");
    for han in THAP_THAN {
        if let Some(vi) = ten_than_vi(han) {
            body = body.replace(han, &format!("{vi} {han}"));
        }
    }
    format!("{nhan}: {body}")
}

fn bang_md(dau: &[&str], hang: &[Vec<String>]) -> Vec<String> {
    let mut out = vec![
        format!("| {} |", dau.join(" | ")),
        format!("|{}", "---|".repeat(dau.len())),
    ];
    for h in hang {
        let o: Vec<String> = h.iter().map(|c| c.replace('|', "/")).collect();
        out.push(format!("| {} |", o.join(" | ")));
    }
    out
}

fn mang(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn thieu(k: &str) -> LoiSo {
    LoiSo::Sap(format!("thiếu {k}"))
}

/// Sổ Markdown của một kết quả (`render_md`), kể cả kết quả lỗi.
///
/// # Errors
/// [`LoiSo::Sap`] ở những chỗ bản Python sập khi in sổ (ví dụ `utc_offset: null`).
#[expect(
    clippy::too_many_lines,
    reason = "giữ một mạch như render_md() của bản Python để dễ đối chiếu từng dòng"
)]
pub fn markdown(r: &Value) -> Result<String, LoiSo> {
    if !dung(r.get("ok")) {
        let mut l = vec![
            "# Chưa lập được sổ".to_owned(),
            String::new(),
            format!(
                "{} (mã lỗi `{}`)",
                str_py(&r["error"]["message"]),
                str_py(&r["error"]["code"])
            ),
            String::new(),
        ];
        l.extend(
            mang(&r["ask_user"])
                .iter()
                .map(|q| format!("- {}", str_py(q))),
        );
        let mut s = l.join("\n");
        s.push('\n');
        return Ok(s);
    }
    let (tv, bz) = (&r["tu_vi"], r.get("bat_tu").filter(|b| !b.is_null()));
    let (ch, cal) = (&tv["chart"], &tv["calendar"]);
    let title = if dung(r.get("label")) {
        format!("Sổ vận mệnh: {}", str_py(&r["label"]))
    } else {
        "Sổ vận mệnh".to_owned()
    };
    let mut out = vec![
        format!("# {title}"),
        String::new(),
        format!("> {}", str_py(&r["disclaimer"])),
        String::new(),
    ];

    out.extend(["## 1. Thông tin và quy ước".to_owned(), String::new()]);
    let inp = &r["input"];
    let lu = &cal["lunar"];
    let tvr = &tv["ruleset"];
    let day_rule = loi_thuong(tv_day, &tvr["day_boundary"]);
    let loai = if inp.get("calendar_type").and_then(Value::as_str) == Some("lunar") {
        "âm lịch"
    } else {
        "dương lịch"
    };
    let mui = match inp.get("utc_offset") {
        None => 7.0,
        Some(v) => so_thuc(v)?,
    };
    out.push(format!(
        "- Ngày giờ sinh đã khai: {} ({loai}), giới tính {}, múi giờ UTC{}",
        ngay_vn(inp.get("birth_time")),
        str_opt(inp.get("gender")),
        dang_g(mui)
    ));
    out.push(format!(
        "- Ngày dương lịch: {}. Ngày âm lịch: {} tháng {}{} năm {} ({}), giờ {}",
        ngay_vn(cal.get("solar_date_used")),
        str_py(&lu["day"]),
        str_py(&lu["month"]),
        if dung(lu.get("is_leap_month")) {
            " nhuận"
        } else {
            ""
        },
        str_py(&lu["year_can_chi_vi"]),
        str_py(&lu["year"]),
        str_py(&cal["hour_branch_vi"])
    ));
    out.push(format!(
        "- Tử Vi dùng {}; {}{}",
        loi_thuong(tv_calendar, &tvr["calendar"]),
        loi_thuong(tv_hour, &tvr["hour_boundary"]),
        if day_rule.is_empty() {
            String::new()
        } else {
            format!("; {day_rule}")
        }
    ));
    if let Some(bz) = bz {
        let bzr = &bz["ruleset"];
        out.push(format!(
            "- Bát Tự dùng {}: năm đổi ở {}, tháng đổi ở {}. Ngày giờ dương lịch dùng: {}",
            loi_thuong(bt_calendar, &bzr["calendar_profile"]),
            loi_thuong(ranh_gioi, &bzr["year_boundary"]),
            loi_thuong(ranh_gioi, &bzr["month_boundary"]),
            ngay_vn(bz["normalized_input"].get("birth_time"))
        ));
    }
    out.push(String::new());

    out.extend(["## 2. Tử Vi".to_owned(), String::new()]);
    out.push(format!(
        "- Ô Mệnh ở {}. Thân nằm chung ô {} ({}). Cục: {} (hành {})",
        str_py(&ch["menh"]["branch_vi"]),
        str_py(&ch["than"]["palace_vi"]),
        str_py(&ch["than"]["branch_vi"]),
        str_py(&ch["cuc"]["name_vi"]),
        str_py(&ch["cuc"]["nayin_vi"])
    ));
    let tu_hoa: Vec<String> = mang(&ch["year_sihua"])
        .iter()
        .map(|s| format!("{} {}", str_py(&s["star_vi"]), str_py(&s["type"])))
        .collect();
    out.push(format!("- Tứ hóa năm sinh: {}", tu_hoa.join(", ")));
    out.push(String::new());
    let mut hang = Vec::new();
    for pl in mang(&ch["palaces"]) {
        let ms: Vec<String> = mang(&pl["main_stars"])
            .iter()
            .map(|s| {
                let mut t = str_py(&s["vi"]);
                if dung(s.get("brightness")) {
                    let _ = write!(t, " ({})", str_py(&s["brightness"]["vi"]));
                }
                if dung(s.get("sihua")) {
                    let _ = write!(t, " {}", str_py(&s["sihua"]));
                }
                t
            })
            .collect();
        let ms = if ms.is_empty() {
            "(không có sao chính)".to_owned()
        } else {
            ms.join(", ")
        };
        let aux: Vec<String> = mang(&pl["aux_stars"])
            .iter()
            .map(|s| {
                let mut t = str_py(&s["vi"]);
                if dung(s.get("sihua")) {
                    let _ = write!(t, " {}", str_py(&s["sihua"]));
                }
                t
            })
            .collect();
        let dh = pl.get("dai_han").filter(|d| dung(Some(d)));
        hang.push(vec![
            format!(
                "{}{}",
                str_py(&pl["name_vi"]),
                if dung(pl.get("is_than")) {
                    " (Thân)"
                } else {
                    ""
                }
            ),
            str_py(&pl["can_chi_vi"]),
            ms,
            aux.join(", "),
            dh.map_or_else(String::new, |d| {
                format!(
                    "{}–{}",
                    str_opt(d.get("age_start")),
                    str_opt(d.get("age_end"))
                )
            }),
        ]);
    }
    out.extend(bang_md(
        &[
            "Ô (cung)",
            "Can chi",
            "Sao chính (độ sáng)",
            "Sao phụ",
            "Vận 10 năm (tuổi mụ)",
        ],
        &hang,
    ));
    out.push(String::new());
    if dung(tv.get("horoscope")) {
        let h = &tv["horoscope"];
        let o = |k: &str| -> Result<String, LoiSo> {
            h[k].get("palace_vi").map(str_py).ok_or_else(|| thieu(k))
        };
        // Trẻ chưa tới tuổi khởi hạn (2 đến 6 tuổi mụ, tùy cục): Tử Vi không cho đại hạn, tiểu hạn.
        let han = if h["tieu_han"].is_null() {
            "chưa tới tuổi khởi hạn nên chưa có vận 10 năm (đại hạn) và vận năm (tiểu hạn)"
                .to_owned()
        } else if h["dai_han"]["status"] == "AFTER_LAST_DAI_HAN" {
            format!(
                "đã đi hết 12 vận 10 năm (đại hạn), vận năm (tiểu hạn) ở ô {}",
                o("tieu_han")?
            )
        } else {
            format!(
                "vận 10 năm (đại hạn) ở ô {}, vận năm (tiểu hạn) ở ô {}",
                o("dai_han")?,
                o("tieu_han")?
            )
        };
        out.push(format!(
            "Năm xem {} {} ({} tuổi mụ): {han}, Thái Tuế ở ô {}, Đẩu Quân ở ô {}.",
            str_py(&h["query_lunar_year"]),
            str_py(&h["year_can_chi_vi"]),
            str_py(&h["nominal_age_tuoi_mu"]),
            str_py(&h["luu_nien"]["thai_tue_palace_vi"]),
            o("dau_quan")?
        ));
        out.push(String::new());
    }

    out.extend(["## 3. Bát Tự".to_owned(), String::new()]);
    if let Some(bz) = bz {
        let ps = &bz["pillars"];
        let hang: Vec<Vec<String>> = [
            ("year", "Năm"),
            ("month", "Tháng"),
            ("day", "Ngày"),
            ("hour", "Giờ"),
        ]
        .iter()
        .map(|(k, lab)| {
            let p = &ps[*k];
            let an: Vec<String> = mang(&p["hidden_stems"])
                .iter()
                .map(|x| format!("{} {}", can(chuoi(&x["stem"])), str_py(&x["ten_god"]["vi"])))
                .collect();
            vec![
                (*lab).to_owned(),
                str_py(&p["vi"]),
                str_py(&p["ganzhi"]),
                if *k == "day" {
                    "Nhật chủ".to_owned()
                } else {
                    str_py(&p["stem_ten_god"]["vi"])
                },
                an.join(", "),
            ]
        })
        .collect();
        out.extend(bang_md(
            &[
                "Cột (trụ)",
                "Can chi",
                "Chữ Hán",
                "Quan hệ với Nhật chủ",
                "Can ẩn trong chi (tàng can)",
            ],
            &hang,
        ));
        out.push(String::new());
        let (dm, mc) = (&bz["day_master"], &bz["month_command"]);
        let mtg = str_py(&mc["month_ten_god"]);
        let mtg_vi = ten_than_vi(&mtg).map_or_else(|| mtg.clone(), |vi| format!("{vi} {mtg}"));
        out.push(format!(
            "- Nhật chủ (chữ đại diện cho người xem): {}, {} {}",
            can(chuoi(&dm["stem"])),
            str_py(&dm["polarity"]),
            str_py(&dm["element"])
        ));
        out.push(format!(
            "- Nguyệt lệnh: {mtg_vi}. Về thành cách hay phá cách: {}",
            loi_thuong(nguyet_lenh, &mc["state"])
        ));
        out.push(format!(
            "- Vượng nhược (Nhật chủ mạnh hay yếu): {}",
            loi_thuong(vuong_nhuoc, &bz["strength"]["traditional_tendency"])
        ));
        if dung(bz.get("liunian")) {
            let ln = &bz["liunian"];
            out.push(format!(
                "- Năm xem {} {} ({}), tính từ Lập Xuân, {}. Vận 10 năm đang đi giữa năm: {}",
                str_py(&ln["year"]),
                can_chi(ln.get("ganzhi")),
                str_py(&ln["stem_ten_god"]["vi"]),
                ngay_vn(ln.get("starts_at_lichun_local")),
                match ln.get("dayun_in_effect_mid_year") {
                    Some(v) if v.as_str() == Some("BEFORE_FIRST_DAYUN") =>
                        "chưa vào vận đầu tiên".to_owned(),
                    v => can_chi(v),
                }
            ));
        }
        out.push(String::new());
    } else {
        out.extend([
            "Chưa lập được Bát Tự (xem mục Lưu ý).".to_owned(),
            String::new(),
        ]);
    }

    out.extend([
        "## 4. Dòng thời gian".to_owned(),
        String::new(),
        "### Vận 10 năm theo Tử Vi (đại hạn; tuổi mụ, năm âm lịch)".to_owned(),
        String::new(),
    ]);
    let hang: Vec<Vec<String>> = mang(&r["timeline"]["tu_vi_dai_han"])
        .iter()
        .map(|x| {
            let sao: Vec<String> = mang(&x["main_stars_vi"]).iter().map(str_py).collect();
            vec![
                format!("{}–{}", str_py(&x["age_start"]), str_py(&x["age_end"])),
                format!(
                    "{}–{}",
                    str_py(&x["lunar_years"][0]),
                    str_py(&x["lunar_years"][1])
                ),
                format!("{} ({})", str_py(&x["palace_vi"]), str_py(&x["can_chi_vi"])),
                if sao.is_empty() {
                    "không có sao chính".to_owned()
                } else {
                    sao.join(", ")
                },
            ]
        })
        .collect();
    out.extend(bang_md(&["Tuổi", "Năm", "Ô (cung)", "Sao chính"], &hang));
    out.push(String::new());
    let dv = mang(&r["timeline"]["bat_tu_dai_van"]);
    if !dv.is_empty() {
        out.extend([
            "### Vận 10 năm theo Bát Tự (đại vận; tuổi thực, ngày bắt đầu ước tính)".to_owned(),
            String::new(),
        ]);
        let hang: Vec<Vec<String>> = dv
            .iter()
            .map(|x| {
                vec![
                    ngay_vn(x.get("approx_start_local")),
                    so_le(&x["start_age_years"]),
                    format!("{} {}", str_py(&x["vi"]), str_py(&x["han"])),
                    str_py(&x["ten_god_vi"]),
                ]
            })
            .collect();
        out.extend(bang_md(
            &["Bắt đầu", "Tuổi", "Đại vận", "Quan hệ với Nhật chủ"],
            &hang,
        ));
        out.push(String::new());
    }

    out.extend([
        "## 5. Lời sách".to_owned(),
        String::new(),
        "Đây là lời sách nói chung về sao hoặc phép xem ấy, không phải lời đoán cho lá số này. \
         Nguyên văn Hán giữ nguyên; bản dịch Việt chưa được người hiệu đính."
            .to_owned(),
        String::new(),
    ]);
    for c in mang(&r["cards"]) {
        out.extend([
            format!(
                "**{}** · Nguồn: {} › {}",
                str_py(&c["why"]),
                str_py(&c["page"]),
                str_py(&c["locator"])
            ),
            String::new(),
            format!("> {}", str_py(&c["quote"])),
            ">".to_owned(),
            format!("> {}", str_py(&c["vi"])),
            String::new(),
        ]);
    }

    let nk = mang(&r["journal"]);
    if !nk.is_empty() {
        out.extend([
            "## 6. Nhật ký đặt cạnh vận hạn".to_owned(),
            String::new(),
            "Chỉ đặt cạnh nhau để tự quan sát; không chấm điểm, không suy ra nguyên nhân, không dùng để đoán."
                .to_owned(),
            String::new(),
        ]);
        let hang: Vec<Vec<String>> = nk
            .iter()
            .map(|j| {
                let tags: Vec<String> = mang(&j["tags"]).iter().map(str_py).collect();
                let bat = j.get("bat_tu").filter(|b| dung(Some(b)));
                let tvj = j.get("tu_vi").filter(|t| dung(Some(t)));
                let o = |v: Option<&Value>| match v {
                    None | Some(Value::Null) => String::new(),
                    Some(v) => str_py(v),
                };
                vec![
                    ngay_vn(j.get("date")),
                    format!(
                        "{}{}",
                        str_py(&j["text"]),
                        if tags.is_empty() {
                            String::new()
                        } else {
                            format!(" [{}]", tags.join(", "))
                        }
                    ),
                    o(bat.and_then(|b| b.get("dayun"))),
                    can_chi(bat.and_then(|b| b.get("liunian")).filter(|v| dung(Some(v)))),
                    tvj.map_or_else(String::new, |t| {
                        if t["tieu_han"].is_null() {
                            return "chưa tới tuổi khởi hạn".to_owned();
                        }
                        let g = |k: &str| t.get(k).map_or_else(String::new, str_py);
                        format!("{}; tiểu hạn {}", g("dai_han"), g("tieu_han"))
                    }),
                ]
            })
            .collect();
        out.extend(bang_md(
            &[
                "Ngày",
                "Sự kiện",
                "Đại vận (Bát Tự)",
                "Năm (Bát Tự)",
                "Tử Vi (đại hạn; tiểu hạn)",
            ],
            &hang,
        ));
        out.push(String::new());
    }

    out.extend([
        "## 7. Lưu ý và ranh giới".to_owned(),
        String::new(),
        "Các dòng dưới đây ghi QMystic lấy phép tính từ đâu và chỗ nào còn chưa đối chiếu."
            .to_owned(),
        String::new(),
    ]);
    out.extend(
        mang(&r["warnings"])
            .iter()
            .map(|w| format!("- {}", luu_y(&str_py(w)))),
    );
    out.push(String::new());
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{can_chi, dang_g, luu_y, ngay_vn, so_le};

    #[test]
    fn dang_g_nhu_python() {
        assert_eq!(dang_g(7.0), "+7");
        assert_eq!(dang_g(-5.5), "-5.5");
        assert_eq!(dang_g(5.75), "+5.75");
        assert_eq!(dang_g(0.0), "+0");
        assert_eq!(dang_g(-0.0), "-0");
        assert_eq!(dang_g(5.123_456_789), "+5.12346");
        assert_eq!(dang_g(0.000_01), "+1e-05");
    }

    #[test]
    fn ngay_va_can_chi() {
        assert_eq!(
            ngay_vn(Some(&json!("1990-05-15 14:30"))),
            "14:30 ngày 15/05/1990"
        );
        assert_eq!(ngay_vn(Some(&json!("1990-05-15"))), "15/05/1990");
        assert_eq!(ngay_vn(Some(&json!("1990-5-15"))), "1990-5-15");
        assert_eq!(ngay_vn(None), "");
        assert_eq!(can_chi(Some(&json!("丙午 (x)"))), "Bính Ngọ 丙午 (x)");
        assert_eq!(so_le(&json!(7.25)), "7,2");
    }

    #[test]
    fn luu_y_loi_thuong() {
        assert_eq!(luu_y("[Tử Vi] MA_X: lời engine"), "Tử Vi: lời QMystic");
        assert_eq!(
            luu_y("[Bát Tự] không lập được: QUERY_YEAR_OUT_OF_RANGE: 七殺"),
            "Bát Tự: Thất Sát 七殺"
        );
        assert_eq!(luu_y("[Sổ] ngày sinh âm lịch"), "[Sổ] ngày sinh âm lịch");
    }
}
