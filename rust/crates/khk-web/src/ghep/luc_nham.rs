//! Hỏi một việc bằng Đại Lục Nhâm (`POST /phan/luc-nham`): lập bàn theo giờ hỏi rồi soạn sáu bước đọc.
//!
//! Phép tính ở [`khk_tam_thuc::luc_nham`]; nghĩa của khóa, thần, tướng và câu sách lấy từ
//! `du-lieu/tri-thuc/luc_nham/`. Mỗi bước chỉ nói điều sách nói về thứ đang có trên bàn, không kết luận việc
//! thành hay hỏng.

use khk_bat_tu::can_chi::{CAN_VI, CHI_VI};
use khk_lich::thoi_gian::Moc;
use khk_lich::{LateZiRule, four_pillars, to_utc};
use khk_tam_thuc::luc_nham::{
    BanKhoa, Buoi, CAN, CHI, Duoi, HANH_CAN, HANH_CHI, KY_CUNG, TUONG, ThienTuong, ThiepHai, khac,
    khoa_the, lap_khoa, mat_troi, nguyet_tuong, thien_tuong,
};
use khk_tam_thuc::luc_nham_hoan_canh::{GioiTinh, HoanCanh, hanh_nien, khoa_the_theo_luc, lap_ke};
use khk_tri_thuc::luc_nham as du_lieu;
use serde_json::{Value, json};

use crate::api::ApiError;

/// Nơi hỏi: quyết định múi giờ và giờ mặt trời mọc, lặn.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Noi {
    /// Mã trong biểu mẫu.
    pub(crate) ma: &'static str,
    ten: &'static str,
    vi_do: f64,
    kinh_do: f64,
    mui_gio: f64,
}

/// Các nơi chọn được; nơi đầu là mặc định.
pub(crate) const NOI: [Noi; 4] = [
    Noi {
        ma: "hcm",
        ten: "TP.HCM",
        vi_do: 10.78,
        kinh_do: 106.70,
        mui_gio: 7.0,
    },
    Noi {
        ma: "da-nang",
        ten: "Đà Nẵng",
        vi_do: 16.05,
        kinh_do: 108.21,
        mui_gio: 7.0,
    },
    Noi {
        ma: "ha-noi",
        ten: "Hà Nội",
        vi_do: 21.03,
        kinh_do: 105.85,
        mui_gio: 7.0,
    },
    Noi {
        ma: "tokyo",
        ten: "Tokyo",
        vi_do: 35.68,
        kinh_do: 139.69,
        mui_gio: 9.0,
    },
];

/// Câu hỏi đã đọc từ biểu mẫu.
#[derive(Debug, Clone)]
pub(crate) struct CauHoi {
    /// Việc đang hỏi (chữ của người dùng).
    pub(crate) viec: String,
    /// Giờ hỏi, theo giờ của nơi hỏi.
    pub(crate) luc: Moc,
    /// Nơi hỏi.
    pub(crate) noi: Noi,
    /// Quý nhân ngày hoặc đêm khi người dùng tự chọn; `None` thì xét theo mặt trời.
    pub(crate) buoi: Option<Buoi>,
    /// Từ 23 giờ tính sang ngày hôm sau hay giữ ngày cũ.
    pub(crate) gio_ty: LateZiRule,
    /// Năm sinh của người hỏi.
    pub(crate) nam_sinh: Option<i64>,
    /// Giới tính của người hỏi, để tính hành niên.
    pub(crate) gioi: Option<GioiTinh>,
}

/// Người hỏi, khi có năm sinh.
#[derive(Debug, Clone, Copy)]
struct NguoiHoi {
    nam_sinh: i64,
    menh: usize,
    tuoi_mu: i64,
    /// Chỉ có khi biết giới tính và đã sinh ở năm hỏi.
    hanh_nien: Option<usize>,
}

impl NguoiHoi {
    /// `nam_hoi` là năm dương lịch của trụ năm (đổi ở Lập Xuân).
    fn moi(nam_sinh: i64, gioi: Option<GioiTinh>, nam_hoi: i64) -> Self {
        let tuoi_mu = nam_hoi - nam_sinh + 1;
        Self {
            nam_sinh,
            menh: usize::try_from((nam_sinh - 4).rem_euclid(12)).unwrap_or(0),
            tuoi_mu,
            hanh_nien: gioi.and_then(|g| hanh_nien(tuoi_mu, g)),
        }
    }
}

const TEN_HANH: [&str; 5] = ["Mộc", "Hỏa", "Thổ", "Kim", "Thủy"];
const TEN_TRUYEN: [&str; 3] = ["Sơ truyền", "Trung truyền", "Mạt truyền"];
const LUC_THAN: [&str; 5] = [
    "cùng hành với can ngày",
    "can ngày sinh nó",
    "can ngày khắc nó",
    "nó khắc can ngày",
    "nó sinh can ngày",
];

/// Quan hệ của thần với một hành gốc: 0 cùng hành, 1 gốc sinh thần, 2 gốc khắc thần, 3 thần khắc gốc,
/// 4 thần sinh gốc.
fn quan_he(than: usize, goc: usize) -> usize {
    (HANH_CHI[than] + 5 - goc) % 5
}

fn s<'v>(v: &'v Value, k: &str) -> &'v str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

fn mang(v: &'static Value) -> &'static [Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn tim(v: &'static Value, khoa: &str, gt: &str) -> &'static Value {
    static TRONG: Value = Value::Null;
    mang(v).iter().find(|x| s(x, khoa) == gt).unwrap_or(&TRONG)
}

fn tuong_du_lieu(han: &str) -> &'static Value {
    tim(&du_lieu()["thien_tuong"]["tuong"], "chu", han)
}

fn than_du_lieu(chi: usize) -> &'static Value {
    tim(&du_lieu()["nguyet_tuong"]["than"], "chi", CHI[chi])
}

fn chi(i: usize) -> Value {
    json!({"han": CHI[i], "vi": CHI_VI[i]})
}

/// Bàn đã lập, dùng chung khi soạn các bước.
struct Ban {
    can: usize,
    chi: usize,
    gio: usize,
    lech: usize,
    khoa: BanKhoa,
    tuong: ThienTuong,
    khong: [usize; 2],
}

impl Ban {
    fn cung_cua(&self, than: usize) -> usize {
        (than + 12 - self.lech) % 12
    }

    fn la_khong(&self, than: usize) -> bool {
        self.khong.contains(&than)
    }

    /// Tướng cưỡi thần: chữ, tên, tốt hay xấu, việc nó chủ, nghĩa ở cung đang đứng.
    fn tuong_cua(&self, than: usize) -> Value {
        let d = tuong_du_lieu(TUONG[self.tuong.cuoi[than]]);
        json!({
            "han": s(d, "han"), "vi": s(d, "ten"), "tinh": s(d, "tinh"),
            "chu_viec": s(&d["chu_viec"], "dich"),
            "o_cung": s(&d["cung"], CHI[self.cung_cua(than)]),
        })
    }

    /// "Ngọ (Hỏa) có Thanh Long".
    fn ta(&self, than: usize) -> String {
        format!(
            "{} ({}) có {} cưỡi{}",
            CHI_VI[than],
            TEN_HANH[HANH_CHI[than]],
            s(tuong_du_lieu(TUONG[self.tuong.cuoi[than]]), "ten"),
            if self.la_khong(than) {
                ", rơi vào không vong"
            } else {
                ""
            }
        )
    }
}

/// Một bước đọc: mã (trùng `cach_doc.yaml`), các ô cần sáng, các câu nói về bàn này.
fn buoc(ma: &str, o: &[String], loi: &[String]) -> Value {
    let d = tim(&du_lieu()["cach_doc"]["buoc"], "id", ma);
    json!({
        "ma": ma, "ten": s(d, "ten"), "o": o.join(" "), "loi": loi,
        "sach": mang(&d["cau"]).iter().map(|c| json!({
            "han": s(c, "han_van"), "vi": s(c, "dich"),
            "nguon": nguon(if s(c, "trang").is_empty() { s(d, "trang") } else { s(c, "trang") }),
        })).collect::<Vec<_>>(),
    })
}

/// `六壬大全/3` thành "Lục Nhâm Đại Toàn, quyển 3".
fn nguon(trang: &str) -> String {
    trang.split_once('/').map_or_else(
        || trang.to_owned(),
        |(_, q)| format!("Lục Nhâm Đại Toàn, quyển {q}"),
    )
}

fn buoc_khoa(b: &Ban, cac: &[Value]) -> Value {
    let mut loi = Vec::new();
    if let Some(k) = cac.first() {
        loi.push(format!(
            "Bàn này là khóa {}. {}",
            s(k, "ten"),
            s(k, "dieu_kien")
        ));
        loi.push(format!("Sách nói: {}", s(k, "y")));
    }
    if cac.len() > 1 {
        let ten: Vec<&str> = cac[1..].iter().map(|k| s(k, "ten")).collect();
        loi.push(format!(
            "Bàn còn trúng {}: {}. Nghĩa từng khóa ở mục Các khóa của bàn.",
            if ten.len() == 1 {
                "một khóa nữa".to_owned()
            } else {
                format!("{} khóa nữa", ten.len())
            },
            ten.join(", ")
        ));
    }
    let o: Vec<String> = (1..=4)
        .filter(|i| {
            let k = &b.khoa.tu_khoa[i - 1];
            k.duoi_khac_tren() || k.tren_khac_duoi()
        })
        .map(|i| format!("ln-k{i}"))
        .collect();
    let o = if o.is_empty() {
        vec!["ln-khoa".to_owned()]
    } else {
        o
    };
    buoc("khoa_the", &o, &loi)
}

fn buoc_can_chi(b: &Ban) -> Value {
    let (tren_can, tren_chi) = (b.khoa.tu_khoa[0].tren, b.khoa.tu_khoa[2].tren);
    let (hanh_can, hanh_chi) = (HANH_CAN[b.can], HANH_CHI[b.chi]);
    let (qa, qb) = (quan_he(tren_can, hanh_can), quan_he(tren_chi, hanh_chi));
    let mut loi = vec![
        format!(
            "Can ngày {} ({}) là mình. Thần trên can là {}: {}",
            CAN_VI[b.can],
            TEN_HANH[hanh_can],
            b.ta(tren_can),
            [
                "cùng hành với can. Mấy câu sách ở bước này không nói tới trường hợp ấy.",
                "can ngày sinh nó, sách nói mình tốn hao.",
                "can ngày khắc nó, sách nói việc bị tắc.",
                "nó khắc can ngày, sách nói trăm việc không lợi.",
                "nó sinh can ngày, sách nói trăm việc tốt.",
            ][qa]
        ),
        format!(
            "Chi ngày {} ({}) là việc hoặc bên kia. Thần trên chi là {}: {}",
            CHI_VI[b.chi],
            TEN_HANH[hanh_chi],
            b.ta(tren_chi),
            [
                "cùng hành với chi.",
                "chi ngày sinh nó, bên kia hao.",
                "chi ngày khắc nó.",
                "nó khắc chi ngày, bên kia bị thương tổn.",
                "nó sinh chi ngày, bên kia được giúp.",
            ][qb]
        ),
    ];
    match (qa, qb) {
        (4, 4) => loi.push("Hai bên đều được sinh: sách nói cùng thuận.".to_owned()),
        (3, 3) => loi.push("Hai bên đều bị khắc: sách nói cùng thiệt.".to_owned()),
        (1, 1) => loi.push("Hai bên đều hao: sách dặn cùng phải ngừa hao hụt.".to_owned()),
        _ => {}
    }
    buoc("can_chi", &["ln-k1".into(), "ln-k3".into()], &loi)
}

fn buoc_phat_dung(b: &Ban) -> Value {
    let so = b.khoa.truyen[0];
    let mut loi = vec![format!("Sơ truyền là {}.", b.ta(so))];
    let mut o = vec!["ln-t1".to_owned()];
    // Khóa có khắc được ưu tiên vì sơ truyền thường lấy từ đó.
    let co_khac = |i: &usize| {
        let k = &b.khoa.tu_khoa[*i];
        k.duoi_khac_tren() || k.tren_khac_duoi()
    };
    let trung: Vec<usize> = (0..4).filter(|i| b.khoa.tu_khoa[*i].tren == so).collect();
    if let Some(i) = trung
        .iter()
        .copied()
        .find(co_khac)
        .or(trung.first().copied())
    {
        o.push(format!("ln-k{}", i + 1));
        let k = &b.khoa.tu_khoa[i];
        loi.push(if i < 2 {
            format!("Thần này ở khóa {}, bên can: việc ở ngoài.", i + 1)
        } else {
            format!("Thần này ở khóa {}, bên chi: việc ở trong nhà.", i + 1)
        });
        if k.tren_khac_duoi() {
            loi.push("Trên khắc dưới: việc từ ngoài tới, lợi người đi trước.".to_owned());
        } else if k.duoi_khac_tren() {
            loi.push("Dưới khắc trên: việc từ trong ra, lợi người đi sau.".to_owned());
        }
    } else {
        loi.push(
            "Thần này không có trong bốn khóa, nên không xét được trong hay ngoài.".to_owned(),
        );
    }
    if b.la_khong(so) {
        loi.push("Sơ truyền rơi vào không vong: sách nói lo hay mừng đều không thật.".to_owned());
    }
    buoc("phat_dung", &o, &loi)
}

fn buoc_tam_truyen(b: &Ban) -> Value {
    let [so, _, mat] = b.khoa.truyen;
    let mut loi: Vec<String> = b
        .khoa
        .truyen
        .iter()
        .zip(["Đầu việc", "Giữa việc", "Kết việc"])
        .map(|(t, ten)| {
            format!(
                "{ten}: {}, {}.",
                b.ta(*t),
                LUC_THAN[quan_he(*t, HANH_CAN[b.can])]
            )
        })
        .collect();
    let hanh = |x: usize| HANH_CHI[x];
    if khac(hanh(so), hanh(b.gio)) {
        loi.push(format!(
            "Sơ truyền khắc giờ hỏi ({}): sách nói lòng xao động, sinh lo.",
            CHI_VI[b.gio]
        ));
    }
    if khac(hanh(so), hanh(mat)) {
        loi.push("Sơ truyền khắc mạt truyền: sách nói có đầu mà không có cuối.".to_owned());
    }
    buoc(
        "tam_truyen",
        &["ln-t1".into(), "ln-t2".into(), "ln-t3".into()],
        &loi,
    )
}

fn buoc_tuong(b: &Ban) -> Value {
    let tt = b.khoa.tu_khoa;
    let mut da_noi: Vec<usize> = Vec::new();
    let mut loi = Vec::new();
    let mut o = Vec::new();
    for (ten, than) in [
        ("Trên can", tt[0].tren),
        ("Trên chi", tt[2].tren),
        (TEN_TRUYEN[0], b.khoa.truyen[0]),
        (TEN_TRUYEN[1], b.khoa.truyen[1]),
        (TEN_TRUYEN[2], b.khoa.truyen[2]),
    ] {
        if da_noi.contains(&than) {
            continue;
        }
        da_noi.push(than);
        o.push(format!("ln-c{}", b.cung_cua(than)));
        let t = b.tuong_cua(than);
        let tot = s(&t, "tinh") == "tot";
        let cung = s(&t, "o_cung");
        let them = match (quan_he(than, HANH_CAN[b.can]), tot) {
            (4, false) => " Tướng xấu nhưng thần nó cưỡi sinh can ngày, sách vẫn coi là tốt.",
            (3, true) => " Tướng tốt nhưng thần nó cưỡi khắc can ngày, sách vẫn coi là xấu.",
            _ => "",
        };
        loi.push(format!(
            "{ten}: {} ({}). {}{}{them}",
            s(&t, "vi"),
            if tot {
                "tướng tốt"
            } else {
                "tướng xấu"
            },
            s(&t, "chu_viec"),
            if cung.is_empty() {
                String::new()
            } else {
                format!(
                    " Đứng ở cung {}: {}.",
                    CHI_VI[b.cung_cua(than)],
                    cung.trim_end_matches('.')
                )
            },
        ));
    }
    buoc("thien_tuong", &o, &loi)
}

fn buoc_nien_menh(b: &Ban, nguoi: Option<NguoiHoi>) -> Value {
    let Some(ng) = nguoi else {
        return buoc(
            "nien_menh",
            &[],
            &[
                "Chưa có năm sinh nên bỏ qua. Điền năm sinh và giới tính ở Tùy chọn để xem thêm bước này."
                    .to_owned(),
            ],
        );
    };
    let (nam, menh) = (ng.nam_sinh, ng.menh);
    let than = (menh + b.lech) % 12;
    let t = b.tuong_cua(than);
    let mut loi = vec![
        format!(
            "Sinh năm {nam}, bản mệnh là {}. Thần trên bản mệnh là {}, {}.",
            CHI_VI[menh],
            b.ta(than),
            LUC_THAN[quan_he(than, HANH_CAN[b.can])]
        ),
        format!("{}: {}", s(&t, "vi"), s(&t, "chu_viec")),
    ];
    if b.khoa.truyen.contains(&than) {
        loi.push(
            "Thần này cũng nằm trong ba truyền, tức là việc có dính tới người hỏi.".to_owned(),
        );
    }
    let mut o = vec![format!("ln-c{menh}")];
    if let Some(n) = ng.hanh_nien {
        let than = (n + b.lech) % 12;
        let t = b.tuong_cua(than);
        loi.push(format!(
            "Năm nay {} tuổi mụ, hành niên ở {}. Thần trên hành niên là {}, {}.",
            ng.tuoi_mu,
            CHI_VI[n],
            b.ta(than),
            LUC_THAN[quan_he(than, HANH_CAN[b.can])]
        ));
        if n != menh {
            loi.push(format!("{}: {}", s(&t, "vi"), s(&t, "chu_viec")));
            o.push(format!("ln-c{n}"));
        }
    } else if ng.tuoi_mu > 0 {
        loi.push("Chọn thêm giới tính ở Tùy chọn để xem hành niên.".to_owned());
    }
    buoc("nien_menh", &o, &loi)
}

const MICRO_NGAY: i64 = 86_400_000_000;

/// Chi (0 đến 11) của một chỉ số trong vòng 60, để so với phép tính theo năm.
fn chi_so(index60: usize) -> i32 {
    i32::try_from(index60 % 12).unwrap_or(0)
}

/// Ngày bắt đầu lúc `dau` (0 giờ ở nơi hỏi, tính theo UTC) có chứa tiết Lập nào không.
fn la_ngay_lap(dau: Moc) -> bool {
    lap_ke(dau).is_some_and(|l| l.micro() - dau.micro() < MICRO_NGAY)
}

/// Các khóa bàn trúng: khóa của phép lấy sơ truyền trước, các khóa khác theo thứ tự trong sách.
fn cac_khoa(b: &Ban, ngay: usize, hc: &HoanCanh) -> Vec<Value> {
    let mut ten = khoa_the(&b.khoa, ngay, b.gio, b.lech, &b.tuong);
    ten.extend(khoa_the_theo_luc(
        &b.khoa, ngay, b.gio, b.lech, &b.tuong, hc,
    ));
    let sach = mang(&du_lieu()["khoa_the"]["khoa"]);
    if let Some((_, sau)) = ten.split_first_mut() {
        sau.sort_by_key(|han| sach.iter().position(|d| s(d, "han") == *han));
    }
    ten.into_iter()
        .map(|han| {
            let d = tim(&du_lieu()["khoa_the"]["khoa"], "han", han);
            json!({
                "han": han, "ten": s(d, "ten"), "dieu_kien": s(d, "dieu_kien"), "y": s(d, "y"),
                "cau": s(&d["dinh"], "han_van"), "tuong": s(&d["tuong"], "han_van"),
                "nguon": nguon(s(d, "trang")),
            })
        })
        .collect()
}

/// Lập bàn và soạn kết quả.
///
/// # Errors
///
/// `YEAR_OUT_OF_RANGE` và các lỗi giờ của `khk-lich` (422) khi giờ hỏi ngoài bảng tiết khí.
pub(crate) fn build(q: &CauHoi) -> Result<Value, ApiError> {
    let loi = |e: khk_lich::LichError| ApiError::new(422, e.code, e.to_string());
    let (utc, _) = to_utc(q.luc, Some(q.noi.mui_gio)).map_err(loi)?;
    let tru = four_pillars(q.luc, Some(q.noi.mui_gio), Some(q.gio_ty)).map_err(loi)?;
    let (tuong, doi_luc) = nguyet_tuong(utc).ok_or_else(|| {
        ApiError::new(422, "YEAR_OUT_OF_RANGE", "Giờ hỏi nằm ngoài bảng tiết khí")
    })?;
    let ngay = tru.pillars.day.index60;
    let gio = tru.pillars.hour.index60 % 12;
    let lech = (tuong + 12 - gio) % 12;
    let (can, chi_ngay) = (ngay % 10, ngay % 12);

    let (moc, lan) = mat_troi(q.luc.ngay(), q.noi.vi_do, q.noi.kinh_do, q.noi.mui_gio);
    let phut_ngay = q.luc.micro().rem_euclid(86_400_000_000) / 60_000_000;
    let theo_troi = if (tron(moc)..tron(lan)).contains(&phut_ngay) {
        Buoi::Ngay
    } else {
        Buoi::Dem
    };
    let buoi = q.buoi.unwrap_or(theo_troi);

    let khoa = lap_khoa(ngay, lech, ThiepHai::DoSau);
    let khac_cach = lap_khoa(ngay, lech, ThiepHai::ManhTruoc);
    let dau_tuan = (ngay - ngay % 10) % 12;
    let b = Ban {
        can,
        chi: chi_ngay,
        gio,
        lech,
        tuong: thien_tuong(can, lech, buoi),
        khong: [(dau_tuan + 10) % 12, (dau_tuan + 11) % 12],
        khoa,
    };
    // Trụ năm đổi ở Lập Xuân, nên đầu năm dương lịch vẫn có thể là năm trước.
    let nam = q.luc.ngay().nam;
    let lech_nam = i64::from((nam - 4).rem_euclid(12) != chi_so(tru.pillars.year.index60));
    let nguoi = q
        .nam_sinh
        .map(|n| NguoiHoi::moi(n, q.gioi, i64::from(nam) - lech_nam));
    let sang_ngay = q.luc.gio() == 23 && q.gio_ty == LateZiRule::NextDay;
    let da_qua = q.luc.micro().rem_euclid(MICRO_NGAY);
    let dau_ngay = utc.cong_micro(if sang_ngay { MICRO_NGAY } else { 0 } - da_qua);
    let hc = HoanCanh {
        thai_tue: tru.pillars.year.index60 % 12,
        nguyet_kien: tru.pillars.month.index60 % 12,
        cuoi_mua: lap_ke(utc).is_some_and(|l| l.micro() - utc.micro() < 18 * MICRO_NGAY),
        tu_lap: la_ngay_lap(dau_ngay),
        menh: nguoi.map(|n| n.menh),
        hanh_nien: nguoi.and_then(|n| n.hanh_nien),
    };
    let cac = cac_khoa(&b, ngay, &hc);
    let than_tuong = than_du_lieu(tuong);
    let ten_truyen = |t: [usize; 3]| t.map(|x| CHI_VI[x]).join(", ");
    Ok(json!({
        "ok": true,
        "viec": q.viec,
        "luc": q.luc.ngay_gio_phut(),
        "noi": q.noi.ten,
        "tru": {"nam": tru.pillars.year.vi, "thang": tru.pillars.month.vi,
                "ngay": tru.pillars.day.vi, "gio": tru.pillars.hour.vi},
        "sang_ngay": sang_ngay,
        "nguyet_tuong": {"han": CHI[tuong], "vi": CHI_VI[tuong], "ten": s(than_tuong, "ten"),
                         "trung_khi": s(than_tuong, "trung_khi"),
                         "tu": doi_luc.cong_micro(micro_gio(q.noi.mui_gio)).ngay_gio_phut()},
        "buoi": {"ten": if buoi == Buoi::Ngay { "ngày" } else { "đêm" }, "tu_chon": q.buoi.is_some(),
                 "moc": gio_phut(moc), "lan": gio_phut(lan)},
        "thuan": b.tuong.thuan,
        "khong": b.khong.map(|x| CHI_VI[x]),
        "cung": (0..12).map(|c| {
            let than = (c + lech) % 12;
            json!({
                "dia": chi(c), "than": chi(than), "ten_than": s(than_du_lieu(than), "ten"),
                "tuong": b.tuong_cua(than), "khong": b.la_khong(than),
                "la_can": c == KY_CUNG[can], "la_chi": c == chi_ngay,
                "truyen": b.khoa.truyen.iter().zip(["Sơ", "Trung", "Mạt"])
                    .filter(|(t, _)| **t == than).map(|(_, ten)| ten).collect::<Vec<_>>(),
            })
        }).collect::<Vec<_>>(),
        "tu_khoa": b.khoa.tu_khoa.iter().map(|k| json!({
            "tren": chi(k.tren), "tuong": b.tuong_cua(k.tren),
            "duoi": match k.duoi {
                Duoi::Can(c) => json!({"han": CAN[c], "vi": CAN_VI[c]}),
                Duoi::Chi(c) => chi(c),
            },
            "khac": if k.duoi_khac_tren() { "dưới khắc trên" }
                    else if k.tren_khac_duoi() { "trên khắc dưới" } else { "" },
        })).collect::<Vec<_>>(),
        "tam_truyen": b.khoa.truyen.iter().zip(TEN_TRUYEN).map(|(t, ten)| json!({
            "ten": ten, "than": chi(*t), "tuong": b.tuong_cua(*t), "khong": b.la_khong(*t),
        })).collect::<Vec<_>>(),
        "buoc": [buoc_khoa(&b, &cac), buoc_can_chi(&b), buoc_phat_dung(&b), buoc_tam_truyen(&b),
                 buoc_tuong(&b), buoc_nien_menh(&b, nguoi)],
        "khoa_the": cac,
        "di_ban": (khac_cach.truyen != b.khoa.truyen).then(|| format!(
            "Bàn này các sách lấy sơ truyền khác nhau. Ở đây lấy thần bị khắc nhiều nhất, theo năm trên sáu \
             sách đã đối chiếu. Xét mạnh, trọng, quý trước thì ba truyền là {}.",
            ten_truyen(khac_cach.truyen)
        )),
    }))
}

/// Phút trong ngày, làm tròn.
#[expect(
    clippy::cast_possible_truncation,
    reason = "phút trong ngày luôn trong khoảng vài nghìn"
)]
fn tron(phut: f64) -> i64 {
    phut.round() as i64
}

fn micro_gio(gio: f64) -> i64 {
    khk_lich::thoi_gian::micro_cua_gio(gio).unwrap_or(0)
}

fn gio_phut(phut: f64) -> String {
    let p = tron(phut).rem_euclid(1440);
    format!("{:02}:{:02}", p / 60, p % 60)
}

#[cfg(test)]
mod tests {
    use khk_lich::LateZiRule;
    use khk_lich::thoi_gian::Moc;
    use khk_tam_thuc::luc_nham::Buoi;
    use serde_json::Value;

    use super::{CauHoi, GioiTinh, NOI, build};

    fn hoi(gio: u32, phut: u32) -> CauHoi {
        CauHoi {
            viec: "Thử".into(),
            luc: Moc::tu_ngay_gio(2026, 12, 22, gio, phut, 0).unwrap(),
            noi: NOI[0],
            buoi: None,
            gio_ty: LateZiRule::NextDay,
            nam_sinh: None,
            gioi: None,
        }
    }

    fn co_khoa(r: &Value, han: &str) -> bool {
        r["khoa_the"]
            .as_array()
            .unwrap()
            .iter()
            .any(|k| k["han"] == han)
    }

    /// Năm hỏi đổi ở Lập Xuân (04/02/2027 08:46 giờ Việt Nam); tuổi mụ và hành niên đổi theo.
    #[test]
    fn hanh_nien_doi_o_lap_xuan() {
        let mut q = hoi(8, 0);
        (q.nam_sinh, q.gioi) = (Some(1992), Some(GioiTinh::Nam));
        let cau = |q: &CauHoi| build(q).unwrap()["buoc"][5]["loi"].to_string();
        q.luc = Moc::tu_ngay_gio(2027, 2, 4, 8, 0, 0).unwrap();
        assert!(
            cau(&q).contains("35 tuổi mụ, hành niên ở Tý"),
            "{}",
            cau(&q)
        );
        q.luc = Moc::tu_ngay_gio(2027, 2, 4, 10, 0, 0).unwrap();
        assert!(
            cau(&q).contains("36 tuổi mụ, hành niên ở Sửu"),
            "{}",
            cau(&q)
        );
        q.gioi = None;
        assert!(cau(&q).contains("Chọn thêm giới tính"));
    }

    /// 天禍 chỉ có trong ngày Lập, và tính theo ngày của nơi hỏi.
    #[test]
    fn thien_hoa_chi_o_ngay_lap() {
        let trung = |ngay: u32| {
            (0..12).any(|g| {
                let mut q = hoi(0, 0);
                q.luc = Moc::tu_ngay_gio(2027, 2, ngay, g * 2, 0, 0).unwrap();
                co_khoa(&build(&q).unwrap(), "天禍")
            })
        };
        assert_eq!([3, 4, 5].map(trung), [false, true, false]);
    }

    #[test]
    fn ngay_dem_theo_mat_troi() {
        // Mặt trời ở TP.HCM ngày 22/12/2026 mọc khoảng 06:07, lặn khoảng 17:35.
        assert_eq!(build(&hoi(5, 30)).unwrap()["buoi"]["ten"], "đêm");
        assert_eq!(build(&hoi(6, 30)).unwrap()["buoi"]["ten"], "ngày");
        assert_eq!(build(&hoi(18, 0)).unwrap()["buoi"]["ten"], "đêm");
        let mut q = hoi(18, 0);
        q.buoi = Some(Buoi::Ngay);
        assert_eq!(build(&q).unwrap()["buoi"]["ten"], "ngày");
    }

    #[test]
    fn nguyet_tuong_va_gio_ty() {
        // Đông Chí lúc 03:50 ngày 22/12/2026 (giờ Việt Nam): trước đó Dần tướng, sau đó Sửu tướng.
        assert_eq!(build(&hoi(3, 0)).unwrap()["nguyet_tuong"]["vi"], "Dần");
        assert_eq!(build(&hoi(8, 0)).unwrap()["nguyet_tuong"]["vi"], "Sửu");
        let mai = build(&hoi(23, 30)).unwrap();
        let mut q = hoi(23, 30);
        q.gio_ty = LateZiRule::SameDay;
        let nay = build(&q).unwrap();
        assert_ne!(mai["tru"]["ngay"], nay["tru"]["ngay"]);
        assert_eq!(mai["sang_ngay"], true);
    }

    /// Mọi khóa trong vòng 60 ngày × 12 giờ đều soạn đủ sáu bước, không câu nào thiếu dữ liệu.
    #[test]
    fn du_loi_cho_moi_ban() {
        for d in 0..60 {
            for g in 0..12 {
                let mut q = hoi(0, 0);
                q.luc = q.luc.cong_micro((d * 24 + g * 2) * 3_600_000_000);
                q.nam_sinh = Some(1990 + d);
                q.gioi = match d % 3 {
                    0 => None,
                    1 => Some(GioiTinh::Nam),
                    _ => Some(GioiTinh::Nu),
                };
                let r = build(&q).unwrap();
                let buoc = r["buoc"].as_array().unwrap();
                assert_eq!(buoc.len(), 6);
                for b in buoc {
                    assert_ne!(b["ten"].as_str().unwrap(), "");
                    assert!(!b["sach"].as_array().unwrap().is_empty(), "{b}");
                    for l in b["loi"].as_array().unwrap() {
                        let l = l.as_str().unwrap();
                        assert!(!l.contains("  ") && !l.contains("()"), "{l}");
                    }
                }
                for k in r["khoa_the"].as_array().unwrap() {
                    assert!(!k["ten"].as_str().unwrap().is_empty(), "{k}");
                    assert!(!k["y"].as_str().unwrap().is_empty(), "{k}");
                }
                for c in r["cung"].as_array().unwrap() {
                    assert_ne!(c["tuong"]["vi"].as_str().unwrap(), "");
                    assert_ne!(c["ten_than"], Value::from(""));
                }
            }
        }
    }
}
