//! Đối chiếu phép an quẻ và phần xét sâu với sách: bảng 64 quẻ, 274 quẻ chép trong Tăng San Bốc Dịch và
//! Bốc Phệ Chính Tông, 14 quẻ mẫu có lời đoán.

use khk_dich::luc_hao_sau::{quai_than_an, que_ten_gon, xet};
use khk_dich::{Que, branch_han, branch_hanh, branch_index, kin, que_thuan, stem_han};
use serde_json::Value;

const KIEM: &str = include_str!("../../khk-tri-thuc/du_lieu/luc_hao_kiem.json");
const LUC_HAO: &str = include_str!("../../khk-tri-thuc/du_lieu/luc_hao.json");

fn doc(s: &str) -> Value {
    serde_json::from_str(s).expect("JSON nhúng đọc được")
}

fn que(v: &Value) -> Que {
    let ten = v.as_str().expect("tên quẻ là chữ");
    que_ten_gon(ten).unwrap_or_else(|| panic!("không có quẻ {ten}"))
}

fn chi(q: &Que) -> String {
    q.lines.iter().map(|l| branch_han(l.branch)).collect()
}

/// Lục thân của quẻ `q` tính theo hành của cung quẻ `chu`.
fn than(q: &Que, chu: &Que) -> Vec<&'static str> {
    q.lines
        .iter()
        .map(|l| kin(chu.cung().hanh, branch_hanh(l.branch)).han())
        .collect()
}

fn chu_ds(v: &Value) -> Vec<&str> {
    v.as_array()
        .map_or_default(|a| a.iter().filter_map(Value::as_str).collect())
}

fn so_ds(v: &Value) -> Vec<u64> {
    v.as_array()
        .map_or_default(|a| a.iter().filter_map(Value::as_u64).collect())
}

/// Thân nào quẻ thiếu thì lấy ở quẻ đầu cung.
fn phuc(q: &Que) -> serde_json::Map<String, Value> {
    que_thuan(q.palace)
        .lines
        .iter()
        .filter(|d| q.lines.iter().all(|l| l.kin != d.kin))
        .map(|d| (d.line.to_string(), branch_han(d.branch).into()))
        .collect()
}

#[test]
fn bang_64_que_khop_sach() {
    let kiem = doc(KIEM);
    let mut so = 0;
    for (cung, ds) in kiem["bang_64_que"]["cung"].as_object().expect("có cung") {
        for (ten, o) in ds.as_object().expect("có quẻ") {
            so += 1;
            let q = que(&Value::from(ten.as_str()));
            assert_eq!(q.cung().han, cung, "{ten}");
            assert_eq!(Value::Object(phuc(&q)), o["phuc"], "phục thần {ten}");
            let the = usize::from(q.world_line);
            let c = ((if q.lines[the - 1].yang { 0 } else { 6 }) + the - 1) % 12;
            let mut tinh: Vec<u64> = q
                .lines
                .iter()
                .filter(|l| l.branch == c)
                .map(|l| u64::from(l.line))
                .collect();
            let an: Vec<u64> = quai_than_an(&q).into_iter().map(u64::from).collect();
            if o.get("than_an").is_some() {
                assert_eq!(so_ds(&o["than_an"]), an, "quái thân ẩn {ten}");
            }
            tinh.extend(an);
            tinh.sort_unstable();
            let mut sach: Vec<u64> = ["than", "than_an", "sot"]
                .iter()
                .flat_map(|k| so_ds(&o[*k]))
                .collect();
            sach.sort_unstable();
            assert_eq!(tinh, sach, "quái thân {ten}");
        }
    }
    assert_eq!(so, 64);
}

#[test]
fn que_trong_sach_an_dung() {
    let kiem = doc(KIEM);
    let ds = kiem["que_sach"].as_array().expect("có danh sách");
    assert_eq!(ds.len(), 274);
    for r in ds {
        let q = que(&r["que"]);
        let cau = &r["cau"];
        assert_eq!(Some(u64::from(q.world_line)), r["the"].as_u64(), "{cau}");
        assert_eq!(Some(chi(&q).as_str()), r["chi"].as_str(), "{cau}");
        assert_eq!(than(&q, &q), chu_ds(&r["than"]), "{cau}");
        if r["bien"].is_string() {
            let b = que(&r["bien"]);
            assert_eq!(Some(chi(&b).as_str()), r["bien_chi"].as_str(), "{cau}");
            assert_eq!(than(&b, &q), chu_ds(&r["bien_than"]), "{cau}");
        }
    }
}

#[test]
fn que_mau_co_du_dau_hieu_sach_noi() {
    let d = doc(LUC_HAO);
    let ds = d["que_mau"]["que"].as_array().expect("có quẻ mẫu");
    assert_eq!(ds.len(), 14);
    for r in ds {
        let id = &r["id"];
        let chu = que(&r["que"]);
        let bien = r["bien"].is_string().then(|| que(&r["bien"]));
        let thang = branch_index(r["thang"].as_str().expect("có tháng")).expect("chi");
        let ngay = r["ngay"].as_str().expect("có ngày");
        let ngay60 = (0..60)
            .find(|i| format!("{}{}", stem_han(i % 10), branch_han(i % 12)) == ngay)
            .expect("can chi ngày");
        let kq = xet(&chu, bien.as_ref(), thang, ngay60);
        for (hao, sach) in r["sach_noi"].as_object().into_iter().flatten() {
            let i: usize = hao.parse().expect("số hào");
            let tinh: Vec<&str> = kq.hao[i - 1].iter().map(|k| k.ma()).collect();
            for k in chu_ds(sach) {
                assert!(tinh.contains(&k), "{id} hào {hao}: sách {k}, tính {tinh:?}");
            }
        }
        let phan_phuc: Vec<&str> = kq.ngam.iter().map(|n| n.ma()).collect();
        assert_eq!(phan_phuc, chu_ds(&r["ngam"]), "{id}");
        for (hao, c) in r["phuc"].as_object().into_iter().flatten() {
            assert_eq!(phuc(&chu).get(hao), Some(c), "{id}");
        }
    }
}
