//! Thoát chữ trong các hàm dựng của màn Phong thủy.

use serde_json::{Value, json};

use super::vao::{Thuoc, Vao};
use super::{DanhMuc, KetQua, NgayLap, doan, doan_thuoc, trang};
use crate::BoiCanh;

/// Chữ thử: thẻ HTML, dấu nháy và `&`.
const AC: &str = "<img src=x onerror=alert(1)>\"'&";

fn bm(cap: &[(&str, &str)]) -> Vec<(String, String)> {
    cap.iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn sach(html: &str) {
    // Tìm đúng thẻ của `AC`: đầu trang có `<img class="logo">` hợp lệ.
    assert!(!html.contains("<img src=x"), "thẻ lọt ra HTML: {html}");
    assert!(!html.contains("onerror=alert(1)>"), "{html}");
}

const NGAY: NgayLap = NgayLap {
    ngay: 19,
    thang: 12,
    nam: 2026,
};

#[test]
fn o_bieu_mau_la_khong_lot_ra() {
    let mut cap = vec![
        ("che_do", AC),
        ("nam1", "1990"),
        ("gioi1", AC),
        ("nam2", AC),
        ("so_can", AC),
        ("can", AC),
        ("nam_xem", AC),
        ("thang", AC),
    ];
    for k in [
        "c1_kieu",
        "c1_lay",
        "c1_huong",
        "c1_ban_cong",
        "c1_cua",
        "c1_bep",
        "c1_phong",
        "c1_xay",
        "c1_dat",
        "c1_noi",
        "c1_nuoc",
    ] {
        cap.push((k, AC));
    }
    let vao = Vao::doc(&bm(&cap), 2026);
    // Mã lạ của thế đất, trong nhà, sông rạch không được nhận.
    let c = vao.can_dang();
    assert!(c.the_dat.is_empty() && c.noi_hinh.is_empty() && c.the_nuoc.is_empty());
    let do_duoc = json!({"nang_gio": {"cach_che": {"離": AC}, "noi": [{"ten": AC, "huong": [
        {"que": "離", "phuong": AC, "nang_chieu": 1, "gio_nong": 2, "nang_theo_gio": [130]}]}]}});
    let kq = KetQua {
        vao: &vao,
        nguoi: vec![None, None],
        loi_nguoi: vec![AC.to_owned()],
        ngu_hanh: None,
        toa: Err(AC.to_owned()),
        van: Some(Err(AC.to_owned())),
        phi: Some(Err(AC.to_owned())),
        xem: Some(Err(AC.to_owned())),
        ngay: NGAY,
        do_duoc: (&do_duoc, AC.to_owned()),
    };
    assert!(kq.co_loi());
    let html = doan(&kq);
    sach(&html);
    assert!(
        html.contains("&lt;img src=x onerror=alert(1)&gt;"),
        "lời báo lỗi vẫn hiện, đã thoát"
    );
}

#[test]
fn chu_trong_ket_qua_da_thoat() {
    let vao = Vao::doc(
        &bm(&[
            ("nam1", "1990"),
            ("gioi1", "nam"),
            ("c1_huong", "183"),
            ("c1_xay", "2015"),
        ]),
        2026,
    );
    let bat_trach = json!({
        "menh": {"gua": "坎", "vi": AC, "group": AC, "ganzhi_vi": AC, "element": AC},
        "directions": [{"gua": "離", "gua_vi": AC, "direction_vi": AC,
                        "star": {"vi": AC, "han": AC, "tot": true, "star_vi": AC}}],
    });
    let toa = json!({
        "goi": AC,
        "huong": {"do": 183.0, "han": AC, "vi": AC, "phuong": AC, "que": "離", "que_vi": AC,
                  "lech": 3.0, "ke": {"han": AC, "vi": AC}},
        "toa": {"han": AC, "vi": AC, "phuong": AC, "que": "坎", "que_vi": AC,
                "lech": 3.0, "ke": {"han": AC, "vi": AC}},
        "ghi_chu": [AC],
    });
    let van = json!({
        "van": {"so": 9, "sao": AC, "tu": 2024, "den": 2043},
        "nguyen": {"vi": AC, "tu": 1984, "den": 2043},
        "nam": 2026,
        "nien": {"cung": [{"cung": "中", "phuong": AC, "sao": AC, "so": 1, "vi": AC}]},
        "linh_chinh": {"linh": {"cung": "坎", "phuong": AC}, "chinh": {"cung": "離", "phuong": AC},
                       "ghi": AC},
        "ghi_chu": [AC],
    });
    let phi = json!({
        "van": 8,
        "cung": [{"cung": "中", "huong": 2, "la": null, "phuong": AC, "so": 5, "son": 6, "van": 8, "vi": AC}],
        "cach": [{"id": "x", "loai": "ghi", "ten": AC, "dich": AC, "giai": AC, "han": AC,
                  "muc": AC, "nguon_vi": AC}],
        "toa_huong": {"goi": AC},
        "thuy_phap": {"nuoc": {"cung": "兌", "phuong": AC}, "cao": {"cung": "艮", "phuong": AC}, "ghi": AC},
        "ghi_chu": [AC],
    });
    let xem = json!({
        "dem": {"ky": 1, "hop": 1, "ghi": 1},
        "toa_huong": {"goi": AC},
        "muc": [
            {"nhom": "sao", "cho": "cua", "loai": "hop", "cung": "離", "phuong": AC,
             "sao": {"vi": AC, "han": AC, "tot": true}, "vai": "chu", "ngu_hanh": {"vi": AC}},
            {"nhom": "the_dat", "loai": "ky", "ten": AC, "dich": AC, "han": AC},
        ],
        "cai_tao": [{"id": "x", "ten": AC, "dich": AC, "han": AC, "muc_sach": AC, "nay": AC,
                     "khop": [AC], "vi_sao": [AC]}],
        "boi_mach": [{"id": "y", "ten": AC, "dich": AC, "han": AC, "goc": "am", "nay": AC}],
        "tuc_le": {"nhan": AC, "muc": [{"ten": AC, "han": AC, "ke": AC, "sach": AC, "luu_y": AC}]},
        "doi_chieu": {"la": "cua", "phuong": AC, "sao": {"vi": AC, "tot": false}},
        "ghi_chu": [AC],
    });
    let do_duoc = json!({"nang_gio": {"cach_che": {"離": AC}, "noi": [{"ten": AC, "huong": [
        {"que": "離", "phuong": AC, "nang_chieu": 1, "gio_nong": 2, "nang_theo_gio": [130]}]}]}});
    let kq = KetQua {
        vao: &vao,
        nguoi: vec![Some(bat_trach)],
        loi_nguoi: Vec::new(),
        ngu_hanh: Some(
            json!({"phuong": [{"cung": "離", "sao": {"vi": AC, "tot": true},
                                          "phuong": AC, "hanh": AC, "ghi": AC}]}),
        ),
        toa: Ok(toa),
        van: Some(Ok(van)),
        phi: Some(Ok(phi)),
        xem: Some(Ok(vec![xem])),
        ngay: NGAY,
        do_duoc: (&do_duoc, AC.to_owned()),
    };
    assert!(!kq.co_loi());
    let html = doan(&kq);
    sach(&html);
    assert!(html.contains("&lt;img"), "chữ thử có hiện ra, đã thoát");
}

#[test]
fn thuoc_lo_ban_da_thoat() {
    let vao = Thuoc::doc(&bm(&[("don", "tac"), ("so", "17,5")]));
    assert_eq!(vao, Thuoc::Tac(17.5));
    sach(&doan_thuoc(vao, Some(Err(AC))));
    let kq = json!({
        "cung": {"vi": AC, "han": AC, "nghia": AC, "so": 1, "tot": true, "vi_tri_phan": 1.0},
        "mat_sau": {"vi": AC, "han": AC, "tot": false},
        "ap_bach": {"bach": true, "sao": AC, "tac_thu": 1},
        "khoang": [{"tu": 1.0, "den": 2.0, "vi": AC}],
        "thuoc_nay": {"nhan": AC, "muc": [{"ten": AC, "cung": [AC]}]},
        "ghi_chu": [AC],
        "cm": 81.0,
        "tac": 28.1,
    });
    let html = doan_thuoc(vao, Some(Ok(&kq)));
    sach(&html);
    assert!(html.contains("&lt;img"));
    sach(&doan_thuoc(
        Thuoc::doc(&bm(&[("so", AC), ("tho", AC)])),
        None,
    ));
}

#[test]
fn danh_muc_va_ket_qua_trong_trang_da_thoat() {
    let son: Vec<Value> = (0..24)
        .map(|i| json!({"han": AC, "vi": AC, "que": "坎", "tam": f64::from(i) * 15.0}))
        .collect();
    let son = json!({ "son": son });
    let ds = |ten: &str| {
        json!({
            "nhom": [{"key": "k", "ten": AC, "ghi": AC}],
            "muc": [{"nhom": "k", "id": format!("{ten}_1"), "loai": "tot", "viec": AC, "han": AC,
                     "dich": AC}],
            "loai": {"tot": AC},
        })
    };
    let (the_dat, noi_hinh, the_nuoc) = (ds("dat"), ds("noi"), ds("nuoc"));
    let boi = json!({
        "nhom": [{"key": "k", "ten": AC, "ghi": AC}],
        "muc": [{"nhom": "k", "id": "b", "goc": "am", "ten": AC, "dich": AC, "han": AC, "nay": AC,
                 "muc_sach": AC, "the_dat": [AC], "the_nuoc": [AC]}],
        "truyen_thuyet": {"nhan": AC, "muc": [{"ten": AC, "han": AC, "ke": AC, "sach": AC, "luu_y": AC}]},
        "ghi_chu": [AC],
    });
    let thuoc = json!({
        "sach": [AC],
        "do_dai": {"dich": AC, "nguon": AC},
        "cung": [{"so": 1, "vi": AC, "han": AC, "nghia": AC, "lbk": AC, "slqj": AC}],
        "mat_sau": [{"vi": AC, "han": AC}],
        "doi_chieu": [{"chu_de": AC, "chon": AC, "ly_do": AC}],
        "thuoc_nay": {"nhan": AC, "muc": [{"cm": 52.2, "cung": [AC], "so_sach": AC}]},
    });
    let bang = [("css/nen.css", "nen.0123456789.css")];
    let html = trang(
        &BoiCanh::new("", &bang),
        &DanhMuc {
            son: &son,
            the_dat: &the_dat,
            noi_hinh: &noi_hinh,
            the_nuoc: &the_nuoc,
            boi_mach: &boi,
            thuoc: &thuoc,
            the_nha: &json!([{"viec": AC, "han": AC, "ghi": AC}]),
            nam_nay: 2026,
        },
        None,
    );
    sach(&html);
    assert!(html.contains("&lt;img"));
}
