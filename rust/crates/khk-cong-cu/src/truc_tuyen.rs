//! Tải lại trang Wikisource, kiểm từng câu trích trong kho dữ liệu còn đúng nguyên văn.

use std::collections::BTreeMap;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use serde_yaml_ng::Value;

use crate::doi_chieu::ANH;
use crate::duong;
use crate::gia::{Gia, Loi, cac_tep_yaml, doc};

/// Wikisource chặn khi hỏi dồn, nên nghỉ giữa hai trang.
const NGHI: Duration = Duration::from_millis(1500);
const SO_LAN: u64 = 5;

/// Một câu trích: ở tệp nào, của trang nào.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cau {
    pub(crate) tep: String,
    pub(crate) trang: String,
    pub(crate) han: String,
}

/// Mọi `han_van`, `phu` trong một tệp; `trang` ghi ở mục ngoài thì mục trong dùng theo.
pub(crate) fn cau_trong(tep: &str, v: &Value, trang: &str, ra: &mut Vec<Cau>) {
    if let Value::Sequence(ds) = v {
        for x in ds {
            cau_trong(tep, x, trang, ra);
        }
    }
    if !matches!(v, Value::Mapping(_)) {
        return;
    }
    let trang = v.o("trang").as_str().unwrap_or(trang);
    for k in ["han_van", "phu"] {
        if let Some(han) = v.o(k).as_str().filter(|h| !h.is_empty()) {
            ra.push(cau(tep, trang, han));
        }
    }
    for (_, x) in v.cap() {
        cau_trong(tep, x, trang, ra);
    }
}

fn cau(tep: &str, trang: &str, han: &str) -> Cau {
    Cau {
        tep: tep.to_owned(),
        trang: trang.to_owned(),
        han: han.to_owned(),
    }
}

fn moi_cau() -> Result<Vec<Cau>, Loi> {
    let mut ra = Vec::new();
    for it in doc(duong::DOI_CHIEU)?.o("items").ds() {
        let phieu = it.o("readings").ds().iter().flat_map(|r| r.o("votes").ds());
        ra.extend(phieu.map(|v| cau("doi_chieu", v.o("page").chu(), v.o("quote").chu())));
    }
    let goc = duong::TRI_THUC;
    for c in doc(&format!("{goc}/cards.yaml"))?.o("cards").ds() {
        ra.push(cau("cards", c.o("page").chu(), c.o("quote").chu()));
    }
    for tm in ["luc_nham", "luc_hao"] {
        for t in cac_tep_yaml(&format!("{goc}/{tm}"))? {
            let tep = format!("{tm}/{t}");
            cau_trong(&tep, &doc(&format!("{goc}/{tep}.yaml"))?, "", &mut ra);
        }
    }
    for q in doc(&format!("{goc}/luc_hao/que_sach.json"))?.ds() {
        ra.push(cau(
            "luc_hao/que_sach",
            q.o("trang").chu(),
            q.o("cau").chu(),
        ));
    }
    let tap = |t: &str| doc(&format!("{goc}/tap_chiem/{t}.yaml"));
    let (mong, gio, bam) = (
        tap("giai_mong")?,
        tap("diem_theo_gio")?,
        tap("tieu_luc_nham")?,
    );
    let trang = |d: &Value| d.o("nguon").o("page").chu().to_owned();
    for x in mong.o("muc").ds().iter().flat_map(|m| m.o("diem").ds()) {
        let han = x.cac_chu().first().copied().unwrap_or_default();
        ra.push(cau("tap_chiem/giai_mong", &trang(&mong), han));
    }
    for (_, v) in gio.o("loai").ds().iter().flat_map(|l| l.o("gio").cap()) {
        ra.push(cau(
            "tap_chiem/diem_theo_gio",
            &trang(&gio),
            v.o("han").chu(),
        ));
    }
    let cach = bam.o("cach_tinh");
    let tho = bam.o("cung").ds().iter().map(|c| c.o("tho").chu());
    for han in tho.chain([cach.o("han").chu(), cach.o("vi_du").o("han").chu()]) {
        ra.push(cau("tap_chiem/tieu_luc_nham", &trang(&bam), han));
    }
    ra.retain(|c| !c.han.is_empty() && !c.trang.starts_with(ANH));
    Ok(ra)
}

fn tai_mot_lan(trang: &str, kieu: &str) -> Result<String, Loi> {
    let ra = Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "60",
            "-A",
            "khk-source-check/1.0 (research)",
        ])
        .args(["-G", "https://zh.wikisource.org/w/index.php"])
        .args(["--data-urlencode", &format!("title={trang}")])
        .args(["--data-urlencode", &format!("action={kieu}")])
        .output()
        .map_err(|e| Loi(format!("không chạy được curl: {e}")))?;
    Ok(String::from_utf8_lossy(&ra.stdout).into_owned())
}

/// Trang mà bản này chuyển hướng tới, nếu là trang chuyển hướng.
fn chuyen_huong(chu: &str) -> Option<&str> {
    let dau = chu.trim_start().strip_prefix('#')?;
    let (lenh, sau) = dau.split_once("[[")?;
    let lenh = lenh.trim().to_uppercase();
    (lenh == "REDIRECT" || lenh == "重定向")
        .then(|| sau.split([']', '|']).next().unwrap_or_default().trim())
}

/// Chữ của một trang. Trang ghép từ ảnh (`<pages index=`) chỉ có chữ ở bản dựng.
fn tai(trang: &str) -> Result<String, Loi> {
    let mut trang = trang.to_owned();
    for lan in 1..=SO_LAN {
        let chu = tai_mot_lan(&trang, "raw")?;
        if chu.is_empty() || chu.trim_start().starts_with("<!DOCTYPE") {
            sleep(NGHI * 2 * u32::try_from(lan).unwrap_or(1));
            continue;
        }
        if chu.contains("<pages index=") {
            sleep(NGHI);
            return tai_mot_lan(&trang, "render");
        }
        match chuyen_huong(&chu) {
            Some(moi) => trang = String::from(moi),
            None => return Ok(chu),
        }
    }
    Err(Loi(format!("không tải được trang {trang}")))
}

/// Bỏ các đoạn nằm giữa `mo` và `dong` (không lồng nhau), `giu` quyết định chữ thay vào.
fn thay_doan(s: &str, mo: &str, dong: &str, giu: impl Fn(&str) -> String) -> String {
    let mut ra = String::with_capacity(s.len());
    let mut con = s;
    while let Some(d) = con.find(dong) {
        let (truoc, sau) = con.split_at(d);
        if let Some(m) = truoc.rfind(mo) {
            ra.push_str(&truoc[..m]);
            ra.push_str(&giu(&truoc[m + mo.len()..]));
        } else {
            ra.push_str(truoc);
            ra.push_str(dong);
        }
        con = &sau[dong.len()..];
    }
    ra.push_str(con);
    ra
}

/// Chú nhỏ `{{SKnotes|x}}`, `{{YL|x}}` thành `〔x〕`; bản mẫu khác bỏ đi.
fn chu_nho(trong: &str) -> String {
    let (ten, chu) = trong.split_once('|').unwrap_or((trong, ""));
    let ten: String = ten.split_whitespace().collect::<String>().to_lowercase();
    if ["sknote", "sknotes", "skcomment", "yl"].contains(&ten.as_str()) {
        format!("〔{chu}〕")
    } else {
        String::new()
    }
}

/// Bỏ thẻ HTML, dấu in đậm, ký hiệu bảng, dấu thụt dòng và khoảng trắng.
fn gon(s: &str) -> String {
    let s = thay_doan(s, "<", ">", |_| String::new());
    let s = thay_doan(&s, "-{", "}-", str::to_owned);
    s.lines()
        .flat_map(|d| d.trim_start_matches([':', ';']).chars())
        .filter(|c| !c.is_whitespace() && *c != '|')
        .collect::<String>()
        .replace("'''", "")
}

/// Các dạng của trang để so: chú nhỏ để trong `〔〕`, bỏ hẳn chú nhỏ, và giữ nguyên mã wiki.
fn cac_dang(trang: &str) -> [String; 3] {
    [
        gon(&thay_doan(trang, "{{", "}}", chu_nho)),
        gon(&thay_doan(trang, "{{", "}}", |_| String::new())),
        gon(trang),
    ]
}

/// Kiểm các câu có tên trang hoặc tên tệp chứa `loc`; trả các dòng để in và có đạt hay không.
pub(crate) fn kiem(loc: &str) -> Result<(Vec<String>, bool), Loi> {
    let mut theo_trang: BTreeMap<String, Vec<Cau>> = BTreeMap::new();
    for c in moi_cau()? {
        if c.trang.contains(loc) || c.tep.contains(loc) {
            theo_trang.entry(c.trang.clone()).or_default().push(c);
        }
    }
    let (mut dong, mut so_cau, so_trang) = (Vec::new(), 0, theo_trang.len());
    for (trang, cau) in theo_trang {
        let ban = match tai(&trang) {
            Ok(chu) => cac_dang(&chu),
            Err(e) => {
                dong.push(e.to_string());
                continue;
            }
        };
        so_cau += cau.len();
        for c in cau {
            if !ban.iter().any(|d| d.contains(&gon(&c.han))) {
                dong.push(format!(
                    "{}: không thấy trong trang {trang}: {}",
                    c.tep, c.han
                ));
            }
        }
        sleep(NGHI);
    }
    let dat = dong.is_empty() && so_cau > 0;
    dong.push(format!("Đã kiểm {so_cau} câu ở {so_trang} trang."));
    Ok((dong, dat))
}

#[cfg(test)]
mod tests {
    use super::{cac_dang, cau_trong, chuyen_huong, moi_cau};

    #[test]
    fn dua_ma_wiki_ve_cau_trich() {
        let [co, bo, _] = cac_dang(":甲{{SK notes|乙}} 丙<ref>x</ref>\n'''丁'''-{戊}-{{!}}|己");
        assert_eq!(co, "甲〔乙〕丙x丁戊己");
        assert_eq!(bo, "甲丙x丁戊己");
    }

    #[test]
    fn trang_chuyen_huong() {
        assert_eq!(chuyen_huong("#REDIRECT [[甲/乙|丙]]"), Some("甲/乙"));
        assert_eq!(chuyen_huong("#重定向 [[甲]]"), Some("甲"));
        assert_eq!(chuyen_huong("甲 [[乙]]"), None);
    }

    #[test]
    fn cau_ke_thua_trang() {
        let v =
            serde_yaml_ng::from_str("{trang: A, x: [{han_van: 一}, {trang: B, phu: 二}]}").unwrap();
        let mut ra = Vec::new();
        cau_trong("t", &v, "", &mut ra);
        let gon: Vec<(&str, &str)> = ra.iter().map(|c| (&*c.trang, &*c.han)).collect();
        assert_eq!(gon, [("A", "一"), ("B", "二")]);
    }

    #[test]
    fn cau_nao_cung_co_trang() {
        let thieu: Vec<_> = moi_cau()
            .unwrap()
            .into_iter()
            .filter(|c| c.trang.is_empty())
            .collect();
        assert_eq!(thieu, []);
    }
}
