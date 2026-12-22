//! Sổ nguồn cổ thư: kiểm `works.yaml`, `thu_muc.yaml`, bằng chứng của từng nguồn, và dựng
//! `nguon.json` cho trang `Về QMystic`.

use std::collections::{HashMap, HashSet};

use serde_yaml_ng::Value;

use crate::duong;
use crate::gia::{Gia, Loi, chu_cua, chu_hoac_rong, doc, doc_chu, json_thut, vat};

/// Thứ tự và tên môn trên trang (môn hay dùng đứng trước).
const MON: [(&str, &str); 13] = [
    ("tu_vi", "Tử Vi"),
    ("bat_tu", "Bát Tự"),
    ("trach_nhat", "Chọn ngày và lịch"),
    ("phong_thuy", "Phong thủy, hướng nhà"),
    ("mai_hoa", "Mai Hoa"),
    ("luc_hao", "Lục Hào"),
    ("ky_mon", "Kỳ Môn"),
    ("luc_nham", "Lục Nhâm"),
    ("thai_at", "Thái Ất"),
    ("that_chinh", "Thất Chính, thiên văn"),
    ("tuong_phap", "Tướng pháp"),
    ("nen_tang", "Dịch học, tượng số"),
    ("kinh_su", "Kinh sử, loại thư, bút ký"),
];
/// Hai nhóm chỉ có trong thư mục, không có trong sổ nguồn.
const MON_CHI_THU_MUC: [&str; 2] = ["nen_tang", "kinh_su"];
/// Lớp sách theo thứ tự hiện: đang trích, đã vào sổ, thư mục kinh điển.
const LOP: [&str; 3] = ["trich", "so", "thu_muc"];
/// Trạng thái bản công khai và mã trên trang.
const TRANG_THAI: [(&str, &str); 5] = [
    ("PUBLIC_TRANSCRIPTION_LOCATED", "co"),
    ("PUBLIC_FACSIMILE_LOCATED", "co"),
    ("PUBLIC_TRANSCRIPTION_PARTIAL", "mot_phan"),
    ("SOURCE_LOCATED_ACCESS_RESTRICTED", "chua_lay_duoc"),
    ("SOURCE_NOT_LOCATED_PUBLIC", "chua_tim_duoc"),
];
const DO_CHAC: [&str; 3] = ["established", "traditional", "uncertain"];
const LO_TRINH: [&str; 5] = ["GD1", "GD2", "GD3", "GD5", "GD6"];
const WS: &str = "https://zh.wikisource.org/wiki/";
const WP: &str = "https://zh.wikipedia.org/wiki/";

/// Sách theo mã, giữ nguyên bản ghi trong `works.yaml`.
pub(crate) fn theo_ma(works: &Value) -> HashMap<&str, &Value> {
    works
        .o("works")
        .ds()
        .iter()
        .map(|w| (w.o("id").chu(), w))
        .collect()
}

/// Sách đã định vị được bản công khai.
pub(crate) fn cong_khai(w: &Value) -> bool {
    w.o("status").chu().starts_with("PUBLIC_")
}

fn mon_co(mon: &str) -> bool {
    MON.iter().any(|(k, _)| *k == mon)
}

/// Lỗi của `works.yaml`.
pub(crate) fn kiem_works(so: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    let mut da_co = HashSet::new();
    for w in so.o("works").ds() {
        let ma = w.o("id").chu();
        if !da_co.insert(ma) {
            loi.push(format!("{ma}: id trùng"));
        }
        for k in [
            "han",
            "vi",
            "mon",
            "attribution",
            "roadmap",
            "match",
            "editions",
            "status",
        ] {
            if w.get(k).is_none() {
                loi.push(format!("{ma}: thiếu {k}"));
            }
        }
        let tt = w.o("status").chu();
        if !TRANG_THAI.iter().any(|(k, _)| *k == tt) {
            loi.push(format!("{ma}: status lạ {tt}"));
        }
        let mon = w.o("mon").chu();
        if !mon_co(mon) || MON_CHI_THU_MUC.contains(&mon) {
            loi.push(format!("{ma}: mon lạ {mon}"));
        }
        if !LO_TRINH.contains(&w.o("roadmap").chu()) {
            loi.push(format!("{ma}: roadmap lạ {}", w.o("roadmap").chu()));
        }
        if !DO_CHAC.contains(&w.o("attribution").o("confidence").chu()) {
            loi.push(format!(
                "{ma}: attribution.confidence phải là một trong {DO_CHAC:?}"
            ));
        }
        let ban = w.o("editions").ds();
        if cong_khai(w) && ban.is_empty() {
            loi.push(format!("{ma}: status {tt} mà không có bản nào"));
        }
        if !cong_khai(w) && ban.iter().any(|e| e.o("url").co()) {
            loi.push(format!("{ma}: có url nhưng status chưa ghi đã định vị"));
        }
        for e in ban {
            if !["transcription", "facsimile"].contains(&e.o("kind").chu()) {
                loi.push(format!("{ma}: kind lạ {}", e.o("kind").chu()));
            }
            if e.o("site").chu() == "zh.wikisource" {
                let can = format!("{WS}{}", e.o("title").chu().replace(' ', "_"));
                if e.o("url").chu() != can {
                    loi.push(format!(
                        "{ma}: url không khớp title ({} khác {can})",
                        e.o("url").chu()
                    ));
                }
            }
        }
        if !w.o("match").co() {
            loi.push(format!("{ma}: match rỗng"));
        }
    }
    loi
}

/// Lỗi của `thu_muc.yaml`.
pub(crate) fn kiem_thu_muc(thu_muc: &Value, works: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    let trong_so: HashSet<&str> = works
        .o("works")
        .ds()
        .iter()
        .map(|w| w.o("han").chu())
        .collect();
    let mut da_co = HashSet::new();
    for w in thu_muc.o("works").ds() {
        let han = w.o("han").chu();
        for k in ["han", "vi", "mon", "soan"] {
            if w.o(k).chu().trim().is_empty() {
                loi.push(format!("{han}: thiếu {k}"));
            }
        }
        if !mon_co(w.o("mon").chu()) {
            loi.push(format!("{han}: mon lạ {}", w.o("mon").chu()));
        }
        if !da_co.insert(han) {
            loi.push(format!("{han}: trùng trong thư mục"));
        }
        if trong_so.contains(han) {
            loi.push(format!("{han}: đã có trong works.yaml"));
        }
        if w.o("url").co() && !w.o("url").chu().starts_with("https://") {
            loi.push(format!("{han}: url phải là đường dẫn https"));
        }
        if !["ws", "wp", "url"].iter().any(|k| w.o(k).co()) {
            loi.push(format!("{han}: chưa có trang công khai nào đã kiểm"));
        }
        for k in ["ws", "wp"] {
            let v = w.o(k);
            let dau = v.chu().split('/').next().unwrap_or_default();
            if !v.is_null() && (v.as_str().is_none() || dau.contains(':') || v.chu().contains("//"))
            {
                loi.push(format!(
                    "{han}: {k} phải là tên trang ở không gian chính, không phải URL"
                ));
            }
        }
    }
    loi
}

/// `[tệp, đoạn chữ]`: tệp trong repo phải có đoạn chữ đó.
fn co_bang_chung(ten: &str, chung: &Value) -> Option<String> {
    let [tep, chu] = chung.cac_chu()[..] else {
        return Some(format!("{ten}: bằng chứng phải là [tệp, đoạn chữ]"));
    };
    match doc_chu(tep) {
        Ok(nd) if !chu.is_empty() && nd.contains(chu) => None,
        Ok(_) => Some(format!("{ten}: {tep} không có «{chu}»")),
        Err(e) => Some(format!("{ten}: {e}")),
    }
}

/// Mỗi nguồn nói là đang dùng phải có chỗ dùng thật trong repo.
pub(crate) fn kiem_bang_chung() -> Result<Vec<String>, Loi> {
    let khac = doc(duong::NGUON_KHAC)?;
    let mut loi = Vec::new();
    for (ma, chung) in khac.o("dang_dung").cap() {
        loi.extend(co_bang_chung(&ma, chung));
    }
    let mut nhom = HashSet::new();
    for g in khac.o("nhom").ds() {
        let k = g.o("key").chu();
        if !nhom.insert(k) || g.o("muc").ds().is_empty() {
            loi.push(format!("nguon_khac: nhóm {k} trùng hoặc rỗng"));
        }
        for m in g.o("muc").ds() {
            loi.extend(co_bang_chung(m.o("ten").chu(), m.o("chung")));
            if m.o("url").co() && !m.o("url").chu().starts_with("https://") {
                loi.push(format!("{}: url phải là https", m.o("ten").chu()));
            }
        }
    }
    for b in doc(duong::DOC_TAY)?.o("bo").ds() {
        loi.extend(co_bang_chung(b.o("han").chu(), b.o("chung")));
    }
    Ok(loi)
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "một cờ ghi thẳng ra cột cùng tên"
)]
fn sach_trong_so(w: &Value, dang_dung: bool) -> Value {
    let url = w
        .o("editions")
        .ds()
        .iter()
        .map(|e| e.o("url").chu())
        .find(|u| !u.is_empty());
    let ban = TRANG_THAI
        .iter()
        .find(|(k, _)| *k == w.o("status").chu())
        .map(|(_, v)| *v);
    vat([
        ("han", w.o("han").clone()),
        ("vi", w.o("vi").clone()),
        ("mon", w.o("mon").clone()),
        ("soan", w.o("attribution").o("text").clone()),
        ("lop", if dang_dung { "trich" } else { "so" }.into()),
        ("ban", chu_hoac_rong(ban)),
        ("url", chu_hoac_rong(url)),
        (
            "noi",
            chu_hoac_rong(url.map(|u| {
                if u.starts_with("https://zh.wikisource") {
                    "ws"
                } else {
                    "khac"
                }
            })),
        ),
    ])
}

fn sach_thu_muc(w: &Value) -> Value {
    let (noi, url) = if w.o("ws").co() {
        ("ws", format!("{WS}{}", w.o("ws").chu().replace(' ', "_")))
    } else if w.o("wp").co() {
        ("wp", format!("{WP}{}", w.o("wp").chu().replace(' ', "_")))
    } else {
        ("khac", w.o("url").chu().to_owned())
    };
    vat([
        ("han", w.o("han").clone()),
        ("vi", w.o("vi").clone()),
        ("mon", w.o("mon").clone()),
        ("soan", w.o("soan").clone()),
        ("lop", "thu_muc".into()),
        ("ban", Value::Null),
        ("url", url.into()),
        ("noi", noi.into()),
    ])
}

fn dat(v: &mut Value, khoa: &str, gt: Value) {
    if let Some(m) = v.as_mapping_mut() {
        m.insert(khoa.into(), gt);
    }
}

/// Gắn dấu đã đọc vào từng sách (sổ chính có phiếu, sổ phụ đọc tay); trả các ngày đọc.
fn gan_da_doc(sach: &mut [Value], so_doc: &Value) -> Result<Vec<String>, Loi> {
    let co: HashSet<String> = sach.iter().map(|s| s.o("han").chu().to_owned()).collect();
    let doc_theo_ten: HashMap<&str, &Value> = so_doc
        .o("bo")
        .ds()
        .iter()
        .map(|b| (b.o("han").chu(), b))
        .collect();
    if let Some(la) = doc_theo_ten.keys().find(|h| !co.contains(**h)) {
        return Err(Loi(format!(
            "{}: {la} không nằm trong thư tịch",
            duong::DOC_SACH
        )));
    }
    for s in &mut *sach {
        let ghi = doc_theo_ten.get(s.o("han").chu()).and_then(|b| {
            let cach = match b.o("cach_doc").chu() {
                "toan_bo" => "toan_bo",
                "doan_tim_trung" => "doan",
                _ => return None, // chưa đọc
            };
            Some(vat([
                ("cach", cach.into()),
                ("chu", b.o("chu_da_doc").clone()),
                ("phieu", b.o("so_phieu").clone()),
            ]))
        });
        dat(s, "doc", ghi.unwrap_or(Value::Null));
    }
    let mut ngay = vec![so_doc.o("ngay_doc").chu().to_owned()];
    for b in doc(duong::DOC_TAY)?.o("bo").ds() {
        let han = b.o("han").chu();
        let Some(s) = sach.iter_mut().find(|s| s.o("han").chu() == han) else {
            return Err(Loi(format!(
                "{}: {han} không nằm trong thư tịch",
                duong::DOC_TAY
            )));
        };
        if s.o("doc").co() {
            return Err(Loi(format!("{}: {han} trùng sổ chính", duong::DOC_TAY)));
        }
        let cach = if b.o("tron").as_bool() == Some(true) {
            "toan_bo"
        } else {
            "tay"
        };
        let ghi = vat([
            ("cach", cach.into()),
            ("chu", 0.into()),
            ("phieu", 0.into()),
            ("phan", b.o("phan").clone()),
        ]);
        dat(s, "doc", ghi);
        ngay.push(chu_cua(b.o("ngay_doc")));
    }
    Ok(ngay)
}

/// Nội dung `nguon.json`.
pub(crate) fn nguon_json() -> Result<String, Loi> {
    let works = doc(duong::WORKS)?;
    let thu_muc = doc(duong::THU_MUC)?;
    let khac = doc(duong::NGUON_KHAC)?;
    let dung = khac.o("dang_dung").cac_khoa();
    let theo = theo_ma(&works);
    if let Some(la) = dung.iter().find(|k| !theo.contains_key(k.as_str())) {
        return Err(Loi(format!(
            "dang_dung: {la} không nằm trong {}",
            duong::WORKS
        )));
    }
    let mut sach: Vec<Value> = works
        .o("works")
        .ds()
        .iter()
        .map(|w| sach_trong_so(w, dung.iter().any(|d| d == w.o("id").chu())))
        .chain(thu_muc.o("works").ds().iter().map(sach_thu_muc))
        .collect();

    let so_doc = doc(duong::DOC_SACH)?;
    let ngay = gan_da_doc(&mut sach, &so_doc)?;
    let dem = |f: &dyn Fn(&Value) -> bool| sach.iter().filter(|s| f(s.o("doc"))).count();
    let da_doc = dem(&|d| d.co());
    let toan_bo = dem(&|d| d.o("cach").chu() == "toan_bo");
    let chu: i64 = sach.iter().map(|s| s.o("doc").o("chu").so()).sum();
    let so_diem = doc(duong::DOI_CHIEU)?.o("items").ds().len();
    let tong = vat([
        ("ngay", chu_hoac_rong(ngay.into_iter().max().as_deref())),
        ("bo", da_doc.into()),
        ("toan_bo", toan_bo.into()),
        ("mot_phan", (da_doc - toan_bo).into()),
        ("chua_doc", (sach.len() - da_doc).into()),
        ("chu", chu.into()),
        ("phieu", so_doc.o("tong").o("so_phieu").clone()),
        ("ty_le_khop", so_doc.o("tong").o("ty_le_khop").clone()),
        ("diem", so_diem.into()),
    ]);

    let vi_tri = |ds: &[&str], k: &str| ds.iter().position(|x| *x == k);
    let mon_thu_tu = MON.map(|(k, _)| k);
    sach.sort_by_key(|s| {
        (
            vi_tri(&mon_thu_tu, s.o("mon").chu()),
            vi_tri(&LOP, s.o("lop").chu()),
        )
    });
    let mon: Vec<Value> = MON
        .iter()
        .filter(|(k, _)| sach.iter().any(|s| s.o("mon").chu() == *k))
        .map(|(k, t)| vat([("key", (*k).into()), ("ten", (*t).into())]))
        .collect();
    let nhom: Vec<Value> = khac
        .o("nhom")
        .ds()
        .iter()
        .map(|g| {
            let muc: Vec<Value> = g
                .o("muc")
                .ds()
                .iter()
                .map(|m| vat(["ten", "phu", "ghi", "url"].map(|k| (k, m.o(k).clone()))))
                .collect();
            vat([
                ("key", g.o("key").clone()),
                ("ten", g.o("ten").clone()),
                ("glyph", g.o("glyph").clone()),
                ("ghi", g.o("ghi").clone()),
                ("muc", muc.into()),
            ])
        })
        .collect();
    let cap_nhat = [&works, &thu_muc]
        .map(|d| chu_cua(d.o("access_date")))
        .into_iter()
        .max();
    json_thut(&vat([
        ("cap_nhat", chu_hoac_rong(cap_nhat.as_deref())),
        ("mon", mon.into()),
        ("doc", tong),
        ("sach", sach.into()),
        ("nhom", nhom.into()),
    ]))
}

#[cfg(test)]
mod tests {
    use super::{kiem_bang_chung, kiem_thu_muc, kiem_works};
    use crate::duong;
    use crate::gia::{Gia, doc};

    #[test]
    fn so_nguon_hop_le() {
        let (works, thu_muc) = (doc(duong::WORKS).unwrap(), doc(duong::THU_MUC).unwrap());
        assert_eq!(kiem_works(&works), Vec::<String>::new());
        assert_eq!(kiem_thu_muc(&thu_muc, &works), Vec::<String>::new());
        assert_eq!(kiem_bang_chung().unwrap(), Vec::<String>::new());
        assert!(thu_muc.o("works").ds().len() >= 50);
    }

    #[test]
    fn bat_so_nguon_sai() {
        let sai = serde_yaml_ng::from_str(
            "works: [{id: a, han: 甲, vi: A, mon: nen_tang, attribution: {confidence: x}, roadmap: GD1, \
             match: [], editions: [], status: PUBLIC_TRANSCRIPTION_LOCATED}, {id: a}]",
        )
        .unwrap();
        let loi = kiem_works(&sai).join("\n");
        for can in [
            "mon lạ nen_tang",
            "confidence",
            "không có bản nào",
            "match rỗng",
            "id trùng",
            "thiếu han",
        ] {
            assert!(loi.contains(can), "{can}: {loi}");
        }
        let sai =
            serde_yaml_ng::from_str("works: [{han: 甲, vi: A, mon: x, soan: b, ws: \"File:a\"}]")
                .unwrap();
        let loi = kiem_thu_muc(
            &sai,
            &serde_yaml_ng::from_str("works: [{han: 甲}]").unwrap(),
        )
        .join("\n");
        for can in ["mon lạ", "đã có trong works.yaml", "không gian chính"] {
            assert!(loi.contains(can), "{can}: {loi}");
        }
    }
}
