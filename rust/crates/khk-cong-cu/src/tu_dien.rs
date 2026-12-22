//! Từ điển và bảng chữ Hán: kiểm hai tệp YAML ở `du-lieu/tu-dien`, dựng JSON cho giao diện.

use std::collections::{HashMap, HashSet};

use serde_yaml_ng::Value;

use crate::duong;
use crate::gia::{Gia, Loi, doc, json_gon, vat};

/// Lời KHK không dùng khi nói với người xem.
const TU_CAM: [&str; 7] = [
    "chắc chắn",
    "định mệnh",
    "không tránh được",
    "sẽ gặp",
    "sẽ bị",
    "số anh",
    "số chị",
];
/// Tên có ở hai nhóm (trang chọn theo nhóm), đã duyệt.
const TRUNG_DA_DUYET: [&str; 3] = ["hạ nguyên", "thượng nguyên", "trung nguyên"];

fn tep(ten: &str) -> String {
    format!("{}/{ten}.yaml", duong::TU_DIEN)
}

fn do_dai(s: &str) -> usize {
    s.chars().count()
}

/// `tu-dien.json`: mỗi mục là `[nhóm, thuật ngữ, lời thường, nghĩa theo sách, nguồn, [tên khác]]`.
pub(crate) fn tu_dien_json() -> Result<String, Loi> {
    let muc: Vec<Value> = doc(&tep("tu_dien"))?
        .o("muc")
        .ds()
        .iter()
        .map(|m| {
            let khac = m.o("ten_khac").ds().to_vec();
            let mut o = ["nhom", "ten", "loi_thuong", "nghia", "nguon"]
                .map(|k| m.o(k).clone())
                .to_vec();
            o.push(khac.into());
            o.into()
        })
        .collect();
    json_gon(&vat([("muc", muc.into())]))
}

/// `chu-han.json`: `chu` và `cum` tra ra `[âm, nghĩa]`, `nhom` là chữ của từng nhóm.
pub(crate) fn chu_han_json() -> Result<String, Loi> {
    let d = doc(&tep("chu_han"))?;
    let am_nghia = |x: &Value| -> (Value, Value) {
        let o = x.ds();
        (
            o.first().cloned().unwrap_or_default(),
            o.iter().skip(1).cloned().collect::<Vec<_>>().into(),
        )
    };
    let nhom = d.o("nhom").ds();
    let chu = nhom.iter().flat_map(|n| n.o("chu").ds()).map(am_nghia);
    let cum = d.o("cum").ds().iter().map(am_nghia);
    let ten_nhom: Vec<Value> = nhom
        .iter()
        .map(|n| {
            let cac: String = n
                .o("chu")
                .ds()
                .iter()
                .map(|x| x.cac_chu().first().copied().unwrap_or_default())
                .collect();
            vec![n.o("ten").clone(), cac.into()].into()
        })
        .collect();
    json_gon(&vat([
        ("chu", Value::Mapping(chu.collect())),
        ("cum", Value::Mapping(cum.collect())),
        ("nhom", ten_nhom.into()),
    ]))
}

fn kiem_tu_dien(d: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    let mut trong_nhom = HashSet::new();
    let mut nhom_cua: HashMap<String, &str> = HashMap::new();
    for m in d.o("muc").ds() {
        let (nhom, ten) = (m.o("nhom").chu(), m.o("ten").chu());
        if !m.du(&["nhom", "ten", "loi_thuong", "nghia", "nguon"]) {
            loi.push(format!("tu_dien: {ten} thiếu trường"));
        }
        if !(10..=260).contains(&do_dai(m.o("nghia").chu())) {
            loi.push(format!("tu_dien: {ten}: nghĩa phải dài 10 đến 260 chữ"));
        }
        let thuong = m.o("loi_thuong").chu();
        if !(10..=180).contains(&do_dai(thuong)) {
            loi.push(format!(
                "tu_dien: {ten}: lời thường phải dài 10 đến 180 chữ"
            ));
        }
        if let Some(t) = TU_CAM.iter().find(|t| thuong.to_lowercase().contains(**t)) {
            loi.push(format!("tu_dien: {ten}: lời thường không dùng «{t}»"));
        }
        for k in std::iter::once(ten).chain(m.o("ten_khac").cac_chu()) {
            let k = k.to_lowercase();
            if !trong_nhom.insert((nhom, k.clone())) {
                loi.push(format!("tu_dien: {k} trùng trong nhóm {nhom}"));
            }
            if nhom_cua.insert(k.clone(), nhom).is_some_and(|n| n != nhom)
                && !TRUNG_DA_DUYET.contains(&k.as_str())
            {
                loi.push(format!("tu_dien: {k} có ở hai nhóm, chưa duyệt"));
            }
        }
    }
    loi
}

fn la_chu_han(c: char) -> bool {
    ('\u{3400}'..='\u{9fff}').contains(&c)
}

fn kiem_chu_han(d: &Value) -> Vec<String> {
    let mut loi = Vec::new();
    let mut chu = HashSet::new();
    let mut kiem_dong = |x: &Value, dai: usize| -> String {
        let o = x.cac_chu();
        let [han, am, nghia] = o[..] else {
            loi.push(format!("chu_han: dòng phải có chữ, âm, nghĩa: {o:?}"));
            return String::new();
        };
        if !am.chars().next().is_some_and(char::is_uppercase)
            || !(1..=dai).contains(&do_dai(nghia))
            || !chu.insert(han.to_owned())
        {
            loi.push(format!(
                "chu_han: {han} trùng, âm không viết hoa hoặc nghĩa dài quá {dai} chữ"
            ));
        }
        han.to_owned()
    };
    let don: Vec<String> = d
        .o("nhom")
        .ds()
        .iter()
        .flat_map(|n| n.o("chu").ds())
        .map(|x| kiem_dong(x, 60))
        .collect();
    let cum: Vec<String> = d.o("cum").ds().iter().map(|x| kiem_dong(x, 70)).collect();
    for c in &don {
        if do_dai(c) != 1 || !c.chars().all(la_chu_han) {
            loi.push(format!("chu_han: {c} phải là một chữ Hán"));
        }
    }
    for c in &cum {
        if do_dai(c) < 2 || !c.chars().all(|x| don.iter().any(|d| d.starts_with(x))) {
            loi.push(format!(
                "chu_han: cụm {c} phải có từ hai chữ, chữ nào cũng có trong bảng chữ"
            ));
        }
    }
    loi
}

/// Lỗi của hai tệp.
pub(crate) fn kiem() -> Result<Vec<String>, Loi> {
    let mut loi = kiem_tu_dien(&doc(&tep("tu_dien"))?);
    loi.extend(kiem_chu_han(&doc(&tep("chu_han"))?));
    Ok(loi)
}

#[cfg(test)]
mod tests {
    use super::{kiem, kiem_chu_han, kiem_tu_dien};

    #[test]
    fn hai_bang_hop_le() {
        assert_eq!(kiem().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn bat_dong_sai() {
        let d = serde_yaml_ng::from_str(
            "muc: [{nhom: A, ten: x, loi_thuong: chắc chắn sẽ giàu, nghia: ngắn, nguon: s}, {nhom: B, ten: X}]",
        )
        .unwrap();
        let loi = kiem_tu_dien(&d).join("\n");
        for can in [
            "10 đến 260",
            "«chắc chắn»",
            "x có ở hai nhóm",
            "X thiếu trường",
        ] {
            assert!(loi.contains(can), "{can}: {loi}");
        }
        let d = serde_yaml_ng::from_str(
            "{nhom: [{ten: n, chu: [[甲, giáp, a]]}], cum: [[甲乙, Giáp Ất, b]]}",
        )
        .unwrap();
        let loi = kiem_chu_han(&d).join("\n");
        assert!(
            loi.contains("không viết hoa") && loi.contains("cụm 甲乙"),
            "{loi}"
        );
    }
}
