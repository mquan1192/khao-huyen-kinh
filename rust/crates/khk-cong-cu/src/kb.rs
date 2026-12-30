//! Trang KB của dự án (`kb/khk/du-an/`), dựng từ tệp trong repo: mỗi skill một trang, thêm các trang sổ
//! nguồn, đối chiếu, thẻ, văn khấn, phong thủy, mã Rust, web, tài liệu và `INDEX.md`.
//!
//! Trang viết tay (`notes.md`, `topics/*.md`) không bị sửa, chỉ được liệt kê vào `INDEX.md`. Trang
//! không ghi số dòng hay mã băm của tệp nguồn, để hai PR song song ít đụng nhau.

use std::collections::{BTreeMap, BTreeSet};

use crate::yaml::Value;

use crate::duong;
use crate::gia::{Gia, Loi, cac_tep_yaml, chu_cua, doc, doc_chu, goc};
use crate::sinh::Tep;

const TU_DONG: &str = "<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. \
                       Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->";

const TEN_MON: &[(&str, &str)] = &[
    ("bat_tu", "Bát Tự"),
    ("tu_vi", "Tử Vi"),
    ("luc_hao", "Lục Hào"),
    ("mai_hoa", "Mai Hoa"),
    ("trach_nhat", "Trạch Nhật"),
    ("ky_mon", "Kỳ Môn"),
    ("luc_nham", "Lục Nhâm"),
    ("thai_at", "Thái Ất"),
    ("that_chinh", "Thất Chính"),
    ("phong_thuy", "Phong thủy"),
    ("tuong_phap", "Tướng pháp"),
    ("kinh_su", "Kinh sử"),
    ("nen_tang", "Sách nền"),
];

const MON_CUA_SKILL: &[(&str, &[&str])] = &[
    ("khk-bat-tu", &["bat_tu"]),
    ("khk-tu-vi", &["tu_vi"]),
    ("khk-luc-hao", &["luc_hao"]),
    ("khk-mai-hoa", &["mai_hoa"]),
    ("khk-trach-nhat", &["trach_nhat"]),
    (
        "khk-tam-thuc",
        &["ky_mon", "thai_at", "that_chinh", "luc_nham"],
    ),
];

fn ten_mon(ma: &str) -> &str {
    TEN_MON
        .iter()
        .find(|(k, _)| *k == ma)
        .map_or(ma, |(_, t)| *t)
}

/// Chữ trong một ô bảng: một dòng, thoát `|`.
fn o_bang(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|")
}

/// Ghép các dòng, mỗi dòng kết thúc bằng xuống dòng.
fn ghep_dong(dong: &[String]) -> String {
    dong.iter().flat_map(|d| [d.as_str(), "\n"]).collect()
}

fn hang(o: &[&str]) -> String {
    let o: Vec<String> = o.iter().map(|s| o_bang(s)).collect();
    format!("| {} |", o.join(" | "))
}

fn bang(dau: &[&str]) -> Vec<String> {
    vec![hang(dau), format!("|{}", "---|".repeat(dau.len()))]
}

/// Tên các mục con của một thư mục (tính từ gốc repo), theo thứ tự tên.
fn trong_thu_muc(thu_muc: &str) -> Result<Vec<String>, Loi> {
    let loi = |e: std::io::Error| Loi(format!("{thu_muc}: {e}"));
    let mut ten = std::fs::read_dir(goc().join(thu_muc))
        .map_err(loi)?
        .map(|m| Ok(m.map_err(loi)?.file_name().to_string_lossy().into_owned()))
        .collect::<Result<Vec<_>, Loi>>()?;
    ten.sort();
    Ok(ten)
}

/// Mọi tệp có đuôi `duoi` dưới một thư mục, kể cả thư mục con.
fn tep_co_duoi(thu_muc: &str, duoi: &str) -> Result<Vec<String>, Loi> {
    let mut ra = Vec::new();
    for ten in trong_thu_muc(thu_muc)? {
        let duong = format!("{thu_muc}/{ten}");
        if goc().join(&duong).is_dir() {
            ra.extend(tep_co_duoi(&duong, duoi)?);
        } else if ten.ends_with(duoi) {
            ra.push(duong);
        }
    }
    Ok(ra)
}

/// Tiêu đề Markdown ngoài khối mã: (cấp, chữ).
fn cac_muc(md: &str) -> Vec<(usize, &str)> {
    let mut trong_ma = false;
    let mut ra = Vec::new();
    for dong in md.lines() {
        if dong.trim_start().starts_with("```") {
            trong_ma = !trong_ma;
        } else if !trong_ma {
            let cap = dong.len() - dong.trim_start_matches('#').len();
            if let Some(chu) = dong.get(cap..).and_then(|s| s.strip_prefix(' '))
                && (1..=6).contains(&cap)
            {
                ra.push((cap, chu.trim()));
            }
        }
    }
    ra
}

fn tieu_de(md: &str) -> &str {
    cac_muc(md)
        .into_iter()
        .find(|(c, _)| *c == 1)
        .map_or("(không có tiêu đề)", |(_, t)| t)
}

/// Dàn ý: các mục từ cấp 2 đến cấp `sau`.
fn dan_y(md: &str, sau: usize) -> Vec<String> {
    let ra: Vec<String> = cac_muc(md)
        .into_iter()
        .filter(|(c, _)| (2..=sau).contains(c))
        .map(|(c, t)| format!("{}- {t}", "  ".repeat(c - 2)))
        .collect();
    if ra.is_empty() {
        vec!["- (không có mục con)".to_owned()]
    } else {
        ra
    }
}

/// Đoạn đầu của chú thích `//!`, ghép thành một dòng.
fn chu_thich_dau(rs: &str) -> String {
    rs.lines()
        .map_while(|d| d.strip_prefix("//!"))
        .map(str::trim)
        .take_while(|d| !d.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Khối YAML đầu tệp của `SKILL.md`.
fn dau_tep(md: &str) -> Value {
    md.strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---"))
        .and_then(|(y, _)| crate::yaml::from_str(y).ok())
        .unwrap_or(Value::Null)
}

/// Một trang: đường dẫn trong `kb/khk/du-an`, các nguồn, và các dòng.
struct Trang {
    duong: String,
    nguon: Vec<String>,
    dong: Vec<String>,
}

impl Trang {
    fn moi(ten: &str, tieu_de: &str, nguon: &[&str]) -> Self {
        let nguon: Vec<String> = nguon.iter().map(|s| format!("`{s}`")).collect();
        Self {
            duong: format!("modules/{ten}.md"),
            dong: vec![
                format!("# {tieu_de}"),
                String::new(),
                TU_DONG.to_owned(),
                String::new(),
                format!("- Nguồn: {} · State: current", nguon.join(", ")),
            ],
            nguon,
        }
    }

    /// Thêm một mục cấp 2 với các dòng của nó.
    fn muc(&mut self, ten: &str, dong: Vec<String>) {
        self.dong
            .extend([String::new(), format!("## {ten}"), String::new()]);
        self.dong.extend(dong);
    }

    /// Thêm một đoạn.
    fn doan(&mut self, chu: String) {
        self.dong.extend([String::new(), chu]);
    }

    fn tieu_de(&self) -> &str {
        self.dong[0].trim_start_matches("# ")
    }
}

/// Dữ liệu dùng chung cho nhiều trang.
struct Nguon {
    works: Value,
    thu_muc: Value,
    doi_chieu: Value,
}

impl Nguon {
    fn sach(&self) -> &[Value] {
        self.works.o("works").ds()
    }

    fn bang_sach(&self, mon: &[&str]) -> Vec<String> {
        let mut b = bang(&["Sách", "Chữ Hán", "Trạng thái"]);
        b.extend(
            self.sach()
                .iter()
                .filter(|w| mon.contains(&w.o("mon").chu()))
                .map(|w| hang(&[w.o("vi").chu(), w.o("han").chu(), w.o("status").chu()])),
        );
        b
    }
}

fn co_khong(v: &Value) -> &'static str {
    if v.co() { "có" } else { "" }
}

fn trang_skill(ten: &str, n: &Nguon) -> Result<Trang, Loi> {
    let thu_muc = format!("skills/{ten}");
    let md = doc_chu(&format!("{thu_muc}/SKILL.md"))?;
    let mut t = Trang::moi(
        ten,
        &format!("{ten}: {}", tieu_de(&md)),
        &[&format!("{thu_muc}/")],
    );
    t.muc(
        "Dùng khi nào",
        vec![o_bang(dau_tep(&md).o("description").chu())],
    );
    t.muc("Các mục của SKILL.md", dan_y(&md, 3));
    let kem: Vec<String> = tep_co_duoi(&thu_muc, ".md")?
        .into_iter()
        .filter(|p| !p.ends_with("/SKILL.md"))
        .map(|p| Ok(format!("- `{p}`: {}", tieu_de(&doc_chu(&p)?))))
        .collect::<Result<_, Loi>>()?;
    if !kem.is_empty() {
        t.muc("Tài liệu kèm", kem);
    }
    let Some((_, mon)) = MON_CUA_SKILL.iter().find(|(k, _)| *k == ten) else {
        return Ok(t);
    };
    t.muc("Sách trong sổ nguồn", n.bang_sach(mon));
    t.doan(format!("Chi tiết: `{}`.", duong::WORKS));
    let mut b = bang(&["Mã", "Bảng", "KHK chọn", "Suy luận"]);
    for i in n.doi_chieu.o("items").ds() {
        if mon.contains(&i.o("mon").chu()) {
            b.push(hang(&[
                &format!("`{}`", i.o("id").chu()),
                i.o("ten").chu(),
                &chu_cua(i.o("khk")),
                co_khong(i.o("suy_luan")),
            ]));
        }
    }
    t.muc("Điểm đối chiếu sách", b);
    t.doan(format!(
        "Lý do từng điểm: `{}`, dữ liệu ở `{}`.",
        duong::RA_DOI_CHIEU,
        duong::DOI_CHIEU
    ));
    Ok(t)
}

fn trang_so_nguon(n: &Nguon) -> Result<Trang, Loi> {
    let doc_them = "du-lieu/so-nguon/README.md";
    let mut t = Trang::moi(
        "so-nguon",
        "Sổ nguồn cổ thư",
        &[
            duong::WORKS,
            duong::THU_MUC,
            duong::DOC_SACH,
            duong::NGUON_KHAC,
            doc_them,
        ],
    );
    let tong: Vec<String> = doc(duong::DOC_SACH)?
        .o("tong")
        .cap()
        .into_iter()
        .map(|(k, v)| format!("{k} = {}", chu_cua(v)))
        .collect();
    let thu_muc = n.thu_muc.o("works").ds();
    t.muc(
        "Tổng số",
        vec![
            format!(
                "- `{}`: {} bộ KHK đã dùng hoặc đã tìm bản chép.",
                duong::WORKS,
                n.sach().len()
            ),
            format!(
                "- `{}`: {} bộ sách nền và sách hay dẫn, chưa đưa vào phép tính.",
                duong::THU_MUC,
                thu_muc.len()
            ),
            format!(
                "- Sổ sách đã đọc (`{}`): {}.",
                duong::DOC_SACH,
                tong.join(", ")
            ),
        ],
    );
    let dem = |ds: &[Value], m: &str| ds.iter().filter(|w| w.o("mon").chu() == m).count();
    let cac_mon: BTreeSet<&str> = n
        .sach()
        .iter()
        .chain(thu_muc)
        .map(|w| w.o("mon").chu())
        .collect();
    let mut b = bang(&["Môn", "works.yaml", "thu_muc.yaml"]);
    for m in cac_mon {
        b.push(hang(&[
            &format!("{} (`{m}`)", ten_mon(m)),
            &dem(n.sach(), m).to_string(),
            &dem(thu_muc, m).to_string(),
        ]));
    }
    t.muc("Số bộ theo môn", b);
    let mut b = bang(&["Mã", "Sách", "Chữ Hán", "Môn", "Trạng thái"]);
    b.extend(n.sach().iter().map(|w| {
        hang(&[
            &format!("`{}`", w.o("id").chu()),
            w.o("vi").chu(),
            w.o("han").chu(),
            &format!("`{}`", w.o("mon").chu()),
            w.o("status").chu(),
        ])
    }));
    t.muc("Sách trong works.yaml", b);
    t.muc("Quy ước", dan_y(&doc_chu(doc_them)?, 3));
    Ok(t)
}

fn trang_doi_chieu(n: &Nguon) -> Trang {
    let mut t = Trang::moi(
        "doi-chieu-sach",
        "Đối chiếu chéo giữa các sách",
        &[duong::DOI_CHIEU, duong::RA_DOI_CHIEU],
    );
    t.muc("Quy tắc chọn", vec![o_bang(n.doi_chieu.o("rule").chu())]);
    let diem = n.doi_chieu.o("items").ds();
    let mut b = bang(&[
        "Mã",
        "Môn",
        "Bảng",
        "Câu hỏi",
        "KHK chọn",
        "Suy luận",
        "Mã nguồn",
    ]);
    b.extend(diem.iter().map(|i| {
        hang(&[
            &format!("`{}`", i.o("id").chu()),
            ten_mon(i.o("mon").chu()),
            i.o("ten").chu(),
            i.o("hoi").chu(),
            &chu_cua(i.o("khk")),
            co_khong(i.o("suy_luan")),
            i.o("khk_ref").chu(),
        ])
    }));
    t.muc(&format!("{} điểm đối chiếu", diem.len()), b);
    t.doan(format!(
        "Câu trích và lý do từng điểm: `{}`.",
        duong::RA_DOI_CHIEU
    ));
    t
}

fn trang_the() -> Result<Trang, Loi> {
    let tep = format!("{}/cards.yaml", duong::TRI_THUC);
    let doc_them = format!("{}/README.md", duong::TRI_THUC);
    let d = doc(&tep)?;
    let the = d.o("cards").ds();
    let mut t = Trang::moi("the-tri-thuc", "Thẻ tri thức cổ thư", &[&tep, &doc_them]);
    let mut nhom: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut sach: BTreeMap<&str, usize> = BTreeMap::new();
    for c in the {
        *nhom
            .entry((c.o("mon").chu(), c.o("kind").chu()))
            .or_default() += 1;
        *sach.entry(c.o("source_id").chu()).or_default() += 1;
    }
    let mut b = bang(&["Môn", "Loại", "Số thẻ"]);
    for ((m, k), so) in nhom {
        b.push(hang(&[ten_mon(m), &format!("`{k}`"), &so.to_string()]));
    }
    t.muc(&format!("{} thẻ", the.len()), b);
    let mut b = bang(&["Mã sách", "Số thẻ"]);
    for (s, so) in sach {
        b.push(hang(&[&format!("`{s}`"), &so.to_string()]));
    }
    t.muc("Số thẻ theo sách", b);
    let dich = d.o("translation");
    t.doan(format!(
        "Bản dịch: {}; đã có người hiệu đính: {}.",
        o_bang(dich.o("by").chu()),
        if dich.o("reviewed").co() {
            "có"
        } else {
            "chưa"
        }
    ));
    t.doan("Tra: `khk the-co-thu`, đầu vào `{\"key\": [\"<sao hoặc thập thần>\"]}`.".to_owned());
    t.muc("Quy ước", dan_y(&doc_chu(&doc_them)?, 3));
    Ok(t)
}

fn trang_van_khan() -> Result<Trang, Loi> {
    let thu_muc = format!("{}/van_khan", duong::TRI_THUC);
    let mut t = Trang::moi("van-khan", "Văn khấn", &[&format!("{thu_muc}/")]);
    let mut bai = cac_tep_yaml(&format!("{thu_muc}/bai"))?
        .into_iter()
        .map(|b| doc(&format!("{thu_muc}/bai/{b}.yaml")))
        .collect::<Result<Vec<_>, Loi>>()?;
    bai.sort_by_key(|b| {
        (
            b.o("nhom").chu().to_owned(),
            b.o("thu_tu").so(),
            b.o("id").chu().to_owned(),
        )
    });
    let mut b = bang(&["Mã", "Lễ", "Nhóm", "Lúc cúng"]);
    b.extend(bai.iter().map(|x| {
        hang(&[
            &format!("`{}`", x.o("id").chu()),
            x.o("ten").chu(),
            &format!("`{}`", x.o("nhom").chu()),
            x.o("khi_cung").chu(),
        ])
    }));
    t.muc(&format!("{} lễ", bai.len()), b);
    let nguon = doc(&format!("{thu_muc}/nguon.yaml"))?;
    let nguon = nguon.o("nguon").ds();
    let mut b = bang(&["Mã", "Tên", "Loại"]);
    b.extend(nguon.iter().map(|x| {
        hang(&[
            &format!("`{}`", x.o("id").chu()),
            x.o("ten").chu(),
            &format!("`{}`", x.o("loai").chu()),
        ])
    }));
    t.muc(&format!("{} nguồn", nguon.len()), b);
    t.doan("Điền bài: `khk van-khan`. Mã: `rust/crates/khk-tri-thuc/src/van_khan.rs`.".to_owned());
    t.muc(
        "Quy ước",
        dan_y(&doc_chu(&format!("{thu_muc}/README.md"))?, 3),
    );
    Ok(t)
}

/// Trang cho một thư mục con của kho tri thức chỉ có dữ liệu: dàn ý README và danh sách tệp.
fn trang_kho(ten: &str, tieu: &str, con: &str, mon: &[&str], n: &Nguon) -> Result<Trang, Loi> {
    let thu_muc = format!("{}/{con}", duong::TRI_THUC);
    let mut t = Trang::moi(ten, tieu, &[&format!("{thu_muc}/")]);
    t.muc(
        "Các mục của README",
        dan_y(&doc_chu(&format!("{thu_muc}/README.md"))?, 3),
    );
    t.muc(
        "Tệp",
        trong_thu_muc(&thu_muc)?
            .into_iter()
            .map(|f| format!("- `{thu_muc}/{f}`"))
            .collect(),
    );
    if !mon.is_empty() {
        t.muc("Sách trong sổ nguồn", n.bang_sach(mon));
    }
    Ok(t)
}

/// Mỗi crate một trang, để tìm kiếm trả về đúng phần cần đọc.
fn trang_ma() -> Result<Vec<Trang>, Loi> {
    let goc_crate = "rust/crates";
    let mut ra = Vec::new();
    for c in trong_thu_muc(goc_crate)? {
        let mut t = Trang::moi(
            &format!("rust-{c}"),
            &format!("Mã Rust: {c}"),
            &[&format!("{goc_crate}/{c}/")],
        );
        let toml = doc_chu(&format!("{goc_crate}/{c}/Cargo.toml"))?;
        let mo_ta = toml
            .lines()
            .find_map(|d| d.strip_prefix("description = "))
            .unwrap_or_default()
            .trim_matches('"');
        let mut dong = vec![mo_ta.to_owned(), String::new()];
        for f in tep_co_duoi(&format!("{goc_crate}/{c}/src"), ".rs")? {
            // Tệp sinh: lần sinh này có thể đang đổi nó.
            if f == duong::RA_THE {
                continue;
            }
            let y = chu_thich_dau(&doc_chu(&f)?);
            dong.push(if y.is_empty() {
                format!("- `{f}`")
            } else {
                format!("- `{f}`: {y}")
            });
        }
        t.muc("Tệp", dong);
        ra.push(t);
    }
    Ok(ra)
}

/// Link từ `INDEX.md` tới một nguồn: tệp thì tới tệp, thư mục thì tới trang chính của nó nếu có.
fn link_nguon(nguon: &str) -> String {
    let duong = nguon.trim_matches('`');
    let dich = if duong.ends_with('/') {
        ["SKILL.md", "README.md"]
            .iter()
            .map(|t| format!("{duong}{t}"))
            .find(|d| goc().join(d).is_file())
    } else {
        Some(duong.to_owned())
    };
    dich.map_or_else(|| nguon.to_owned(), |d| format!("[{nguon}](../../../{d})"))
}

fn trang_web() -> Result<Trang, Loi> {
    let mut t = Trang::moi(
        "web-api",
        "Web và API nhúng",
        &["web/", "rust/crates/khk-web/"],
    );
    t.muc(
        "Các mục của web/README.md",
        dan_y(&doc_chu("web/README.md")?, 3),
    );
    let mut duong_dan = BTreeSet::new();
    for f in ["src/xu_ly.rs", "src/api.rs"] {
        let ma = doc_chu(&format!("rust/crates/khk-web/{f}"))?;
        for doan in ma.split("\"/api/").skip(1) {
            let ten = doan.split('"').next().unwrap_or_default();
            if !ten.is_empty()
                && ten
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_/".contains(c))
            {
                duong_dan.insert(ten.to_owned());
            }
        }
    }
    t.muc(
        "Đường dẫn API đọc (GET)",
        duong_dan.iter().map(|d| format!("- `/api/{d}`")).collect(),
    );
    t.doan("Đường dẫn tính (POST): bảng `MON` trong `rust/crates/khk-web/src/api.rs` và `la_ghep` trong `src/ghep/mod.rs`.".to_owned());
    Ok(t)
}

fn trang_tai_lieu() -> Result<Trang, Loi> {
    let mut t = Trang::moi(
        "tai-lieu",
        "Tài liệu dự án và cách kiểm",
        &["README.md", "docs/", "CLAUDE.md"],
    );
    let mut tep = vec!["README.md".to_owned()];
    tep.extend(tep_co_duoi("docs", ".md")?);
    for f in tep {
        // Bảng đối chiếu là tệp sinh, lần sinh này có thể đang đổi nó; đã có trang riêng.
        if f != duong::RA_DOI_CHIEU {
            let md = doc_chu(&f)?;
            t.muc(&format!("{} (`{f}`)", tieu_de(&md)), dan_y(&md, 2));
        }
    }
    Ok(t)
}

fn muc_luc(trang: &[Trang]) -> Result<String, Loi> {
    let mut tay = vec!["notes.md".to_owned()];
    tay.extend(
        trong_thu_muc(&format!("{}/topics", duong::KB))?
            .into_iter()
            .map(|t| format!("topics/{t}")),
    );
    let mut ra = vec![
        "# khk/du-an: mục lục KB".to_owned(),
        String::new(),
        TU_DONG.to_owned(),
        String::new(),
        "- Phạm vi: toàn bộ repo Khảo Huyền Kinh (các môn, sổ nguồn, kho tri thức, mã Rust, web, tài liệu)."
            .to_owned(),
        "- Đường dẫn: tính từ gốc repo.".to_owned(),
        String::new(),
        "## Tìm ở đâu".to_owned(),
        String::new(),
    ];
    ra.extend(bang(&["Câu hỏi về", "Trang", "Nguồn"]));
    for t in trang {
        ra.push(hang(&[
            t.tieu_de(),
            &format!("[`{0}`]({0})", t.duong),
            &t.nguon
                .iter()
                .map(|x| link_nguon(x))
                .collect::<Vec<_>>()
                .join(", "),
        ]));
    }
    for t in tay {
        let md = doc_chu(&format!("{}/{t}", duong::KB))?;
        ra.push(hang(&[tieu_de(&md), &format!("[`{t}`]({t})"), "viết tay"]));
    }
    Ok(ghep_dong(&ra))
}

/// Mọi trang tự động của KB, `INDEX.md` và số phiên bản hiện ở câu báo đầu phiên.
pub(crate) fn cac_tep() -> Result<Vec<Tep>, Loi> {
    let n = Nguon {
        works: doc(duong::WORKS)?,
        thu_muc: doc(duong::THU_MUC)?,
        doi_chieu: doc(duong::DOI_CHIEU)?,
    };
    let mut trang = Vec::new();
    for s in trong_thu_muc("skills")? {
        if goc().join(format!("skills/{s}/SKILL.md")).is_file() {
            trang.push(trang_skill(&s, &n)?);
        }
    }
    trang.extend([
        trang_so_nguon(&n)?,
        trang_doi_chieu(&n),
        trang_the()?,
        trang_van_khan()?,
        trang_kho(
            "phong-thuy",
            "Phong thủy",
            "phong_thuy",
            &["phong_thuy"],
            &n,
        )?,
        trang_kho(
            "luc-hao",
            "Lục Hào: bảng quẻ, luật, quẻ mẫu",
            "luc_hao",
            &[],
            &n,
        )?,
        trang_kho("luc-nham", "Đại Lục Nhâm", "luc_nham", &["luc_nham"], &n)?,
        trang_kho("tap-chiem", "Tạp chiêm", "tap_chiem", &[], &n)?,
        trang_kho(
            "tuong-phap",
            "Tướng pháp: bản đồ khuôn mặt",
            "tuong_phap",
            &["tuong_phap"],
            &n,
        )?,
        trang_kho(
            "khoa-hoc",
            "Khoa học: nắng gió, phiếu xem nhà, nghiên cứu, thử mù",
            "khoa_hoc",
            &[],
            &n,
        )?,
        trang_web()?,
        trang_tai_lieu()?,
    ]);
    trang.extend(trang_ma()?);
    let kb = |ten: &str| format!("{}/{ten}", duong::KB);
    let mut ra = vec![
        Tep {
            duong: kb("INDEX.md"),
            noi_dung: muc_luc(&trang)?,
        },
        Tep {
            duong: "kb/VERSION".to_owned(),
            noi_dung: doc_chu(duong::VERSION)?,
        },
    ];
    ra.extend(trang.into_iter().map(|t| Tep {
        duong: kb(&t.duong),
        noi_dung: ghep_dong(&t.dong),
    }));
    Ok(ra)
}

/// Trang trong `modules/` mà không còn nguồn nào sinh ra.
pub(crate) fn trang_thua(tep: &[Tep]) -> Result<Vec<String>, Loi> {
    let thu_muc = format!("{}/modules", duong::KB);
    Ok(trong_thu_muc(&thu_muc)?
        .into_iter()
        .map(|t| format!("{thu_muc}/{t}"))
        .filter(|d| tep.iter().all(|t| t.duong != *d))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{cac_muc, chu_thich_dau, dan_y, o_bang, tieu_de};

    #[test]
    fn doc_markdown() {
        let md = "# A\n\n## B | x\n```\n## trong mã\n```\n### C\n#khong\n";
        assert_eq!(cac_muc(md), [(1, "A"), (2, "B | x"), (3, "C")]);
        assert_eq!(tieu_de(md), "A");
        assert_eq!(dan_y(md, 3), ["- B | x", "  - C"]);
        assert_eq!(dan_y("# A\n", 3), ["- (không có mục con)"]);
        assert_eq!(o_bang(" a\n b|c "), "a b\\|c");
    }

    #[test]
    fn doc_chu_thich() {
        assert_eq!(
            chu_thich_dau("//! Một\n//! hai.\n//!\n//! Ba.\nuse x;\n"),
            "Một hai."
        );
        assert_eq!(chu_thich_dau("use x;\n"), "");
    }
}
