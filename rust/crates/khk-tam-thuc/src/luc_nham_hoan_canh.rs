//! Các khóa thể Đại Lục Nhâm cần thêm mùa, năm, tháng, bản mệnh hoặc hành niên (六壬大全 quyển 7 đến 10).
//!
//! Điều kiện ghi bằng lời ở `du-lieu/tri-thuc/luc_nham/khoa_the.yaml`; chỗ sách nói gộp thì lấy cách hẹp hơn, miễn
//! ví dụ in ngay dưới định nghĩa vẫn trúng. Sáu khóa không xét: 繁昌, 解離 (cần tuổi của cả hai vợ chồng),
//! 二煩, 天寇 (cần vị trí mặt trăng, cách đếm trong sách không nhất quán), 迍福 (mười ba điều kiện), 災厄 (tám
//! bảng sát, gần như bàn nào cũng trúng).

use khk_lich::all_terms;
use khk_lich::thoi_gian::Moc;

use crate::luc_nham::{BanKhoa, HANH_CAN, HANH_CHI, HINH, KY_CUNG, TUONG, ThienTuong, khac, sinh};

/// Lộc của mười can.
const LOC: [usize; 10] = [2, 3, 5, 6, 5, 6, 8, 9, 11, 0];
/// Đức của mười can.
const DUC_CAN: [usize; 10] = [2, 8, 5, 11, 5, 2, 8, 5, 11, 5];
/// Thiên đức theo nguyệt kiến, từ tháng Tý.
const THIEN_DUC: [usize; 12] = [5, 8, 7, 8, 11, 10, 11, 2, 1, 2, 5, 4];
/// Nguyệt đức theo nguyệt kiến, từ tháng Tý.
const NGUYET_DUC: [usize; 12] = [11, 8, 5, 2, 11, 8, 5, 2, 11, 8, 5, 2];
/// Cung mộ của năm hành.
const MO: [usize; 5] = [7, 10, 4, 1, 4];
/// Cung trường sinh của năm hành.
const TRUONG_SINH: [usize; 5] = [11, 2, 8, 5, 8];
/// Cung đế vượng của năm hành; bài 亨通 không xét hành Thổ.
const DE_VUONG: [Option<usize>; 5] = [Some(3), Some(6), None, Some(9), Some(0)];

/// Điều ngoài bàn mà khóa thể cần: năm, tháng, tiết khí của giờ hỏi và tuổi của người hỏi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoanCanh {
    /// Chi của năm hỏi (thái tuế).
    pub thai_tue: usize,
    /// Chi của tháng hỏi (nguyệt kiến).
    pub nguyet_kien: usize,
    /// Giờ hỏi nằm trong 18 ngày cuối mùa, lúc Thổ vượng.
    pub cuoi_mua: bool,
    /// Ngày hỏi là ngày Lập Xuân, Lập Hạ, Lập Thu hoặc Lập Đông.
    pub tu_lap: bool,
    /// Chi năm sinh của người hỏi.
    pub menh: Option<usize>,
    /// Hành niên của người hỏi.
    pub hanh_nien: Option<usize>,
}

/// Thời điểm UTC của tiết Lập (Xuân, Hạ, Thu, Đông) gần nhất, tính từ `utc` trở đi.
pub fn lap_ke(utc: Moc) -> Option<Moc> {
    all_terms()
        .iter()
        .find(|t| t.longitude % 90 == 45 && t.utc >= utc)
        .map(|t| t.utc)
}

/// Giới tính của người hỏi, chỉ dùng để tính hành niên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GioiTinh {
    /// Khởi từ Dần, mỗi năm tiến một cung.
    Nam,
    /// Khởi từ Thân, mỗi năm lùi một cung.
    Nu,
}

/// Hành niên theo tuổi mụ; `None` khi người hỏi chưa sinh ở năm hỏi.
pub fn hanh_nien(tuoi_mu: i64, gioi: GioiTinh) -> Option<usize> {
    let da_qua = tuoi_mu.checked_sub(1).filter(|n| *n >= 0)?;
    let cung = match gioi {
        GioiTinh::Nam => 2 + da_qua % 12,
        GioiTinh::Nu => 8 - da_qua % 12,
    };
    usize::try_from(cung.rem_euclid(12)).ok()
}

/// Dịch mã của một chi: chi xung với đầu tam hợp cục.
const fn dich_ma(chi: usize) -> usize {
    [2, 11, 8, 5][chi % 4]
}

const fn luc_hop(a: usize, b: usize) -> bool {
    (a + b) % 12 == 1
}

const fn luc_hai(a: usize, b: usize) -> bool {
    (a + b) % 12 == 7
}

const fn pha(chi: usize) -> usize {
    if chi.is_multiple_of(2) {
        (chi + 9) % 12
    } else {
        (chi + 3) % 12
    }
}

/// Bàn cùng hoàn cảnh, với các phép hỏi hay dùng.
struct Xet<'a> {
    truyen: [usize; 3],
    can: usize,
    chi: usize,
    cung_can: usize,
    gio: usize,
    lech: usize,
    dau_tuan: usize,
    tren_can: usize,
    tren_chi: usize,
    co_khac: bool,
    tt: &'a ThienTuong,
    hc: &'a HoanCanh,
}

impl Xet<'_> {
    fn tren(&self, cung: usize) -> usize {
        (cung + self.lech) % 12
    }

    fn cung(&self, than: usize) -> usize {
        (than + 12 - self.lech) % 12
    }

    fn tuong(&self, than: usize) -> &'static str {
        TUONG[self.tt.cuoi[than]]
    }

    fn tuong_tot(&self, than: usize) -> bool {
        matches!(self.tuong(than), "貴" | "合" | "龍" | "常" | "陰" | "后")
    }

    fn mua(&self) -> usize {
        [4, 4, 0, 0, 0, 1, 1, 1, 3, 3, 3, 4][self.hc.nguyet_kien]
    }

    /// Vượng hoặc tướng: cùng hành với mùa, hoặc được mùa sinh. Cuối mùa thêm Thổ vượng, Kim tướng.
    fn vuong_tuong(&self, hanh: usize) -> bool {
        hanh == self.mua() || sinh(self.mua(), hanh) || (self.hc.cuoi_mua && matches!(hanh, 2 | 3))
    }

    /// Tù hoặc tử: khắc hành của mùa, hoặc bị nó khắc.
    fn tu_tu(&self, hanh: usize) -> bool {
        !self.vuong_tuong(hanh) && (khac(hanh, self.mua()) || khac(self.mua(), hanh))
    }

    /// Thần khắc can ngày và cùng âm dương với can (quỷ).
    fn la_quy(&self, than: usize) -> bool {
        khac(HANH_CHI[than], HANH_CAN[self.can]) && than % 2 == self.can % 2
    }

    /// Cung ở trước quý nhân, theo chiều xếp tướng.
    fn truoc_quy(&self, cung: usize) -> bool {
        let q = self.tt.cung_quy;
        let cach = if self.tt.thuan {
            (cung + 12 - q) % 12
        } else {
            (q + 12 - cung) % 12
        };
        (1..=5).contains(&cach)
    }

    fn sau_quy(&self, cung: usize) -> bool {
        !self.truoc_quy(cung) && !matches!((cung + 12 - self.tt.cung_quy) % 12, 0 | 6)
    }

    /// Cung của can, chi ngày và của người hỏi (khi biết).
    fn noi_than(&self) -> impl Iterator<Item = usize> {
        [
            Some(self.cung_can),
            Some(self.chi),
            self.hc.menh,
            self.hc.hanh_nien,
        ]
        .into_iter()
        .flatten()
    }

    /// Ba truyền rồi can ngày nối nhau bằng `f`, xuôi hoặc ngược.
    fn noi_ve_can(&self, f: fn(usize, usize) -> bool) -> bool {
        let [so, trung, mat] = self.truyen.map(|x| HANH_CHI[x]);
        let can = HANH_CAN[self.can];
        (f(so, trung) && f(trung, mat) && f(mat, can))
            || (f(mat, trung) && f(trung, so) && f(so, can))
    }
}

/// Các khóa có quý nhân, đức, lộc, mã, vượng khí.
fn khoa_lanh(x: &Xet<'_>) -> [(&'static str, bool); 10] {
    let so = x.truyen[0];
    let (hanh_so, hanh_can, hanh_chi) = (HANH_CHI[so], HANH_CAN[x.can], HANH_CHI[x.chi]);
    let (htc, hth) = (HANH_CHI[x.tren_can], HANH_CHI[x.tren_chi]);
    let hc = x.hc;
    let co_tuong = |t: &str| x.truyen.iter().any(|v| x.tuong(*v) == t);
    let la_ma = |v: usize| {
        [
            Some(hc.thai_tue),
            Some(hc.nguyet_kien),
            Some(x.chi),
            hc.menh,
        ]
        .into_iter()
        .flatten()
        .any(|c| dich_ma(c) == v)
    };
    let lanh = |v: usize| v == LOC[x.can] || v == dich_ma(x.chi) || x.tuong(v) == "貴";
    let dan_tong = |g: usize| x.cung(so) == (g + 1) % 12 && x.cung(x.truyen[2]) == (g + 11) % 12;
    let (vuong_can, vuong_chi) = (DE_VUONG[hanh_can], DE_VUONG[hanh_chi]);
    let (tc, th) = (Some(x.tren_can), Some(x.tren_chi));
    [
        (
            "三光",
            [hanh_can, hanh_chi, hanh_so]
                .into_iter()
                .all(|h| x.vuong_tuong(h))
                && x.tuong_tot(so),
        ),
        (
            "三陽",
            x.tt.thuan && x.truoc_quy(x.cung_can) && x.truoc_quy(x.chi) && x.vuong_tuong(hanh_so),
        ),
        (
            "時泰",
            (so == hc.thai_tue || so == hc.nguyet_kien)
                && matches!(x.tuong(so), "龍" | "合")
                && co_tuong("龍")
                && co_tuong("合")
                && (khac(hanh_can, hanh_so) || so == DUC_CAN[x.can]),
        ),
        (
            "龍德",
            x.tuong(so) == "貴" && (so == hc.thai_tue || so == x.tren(x.gio)),
        ),
        (
            "官爵",
            la_ma(so) && x.truyen.contains(&10) && co_tuong("常"),
        ),
        (
            "富貴",
            x.tuong(so) == "貴" && x.vuong_tuong(hanh_so) && {
                let cung = x.cung(so);
                (sinh(hanh_so, HANH_CHI[cung]) || sinh(HANH_CHI[cung], hanh_so))
                    && x.noi_than().any(|c| c == cung)
            },
        ),
        ("引從", dan_tong(x.cung_can) || dan_tong(x.chi)),
        (
            "亨通",
            x.noi_ve_can(sinh)
                || (sinh(htc, hanh_can) && sinh(hth, hanh_chi))
                || (sinh(htc, hanh_chi) && sinh(hth, hanh_can))
                || (tc == vuong_can && th == vuong_chi)
                || (tc == vuong_chi && th == vuong_can),
        ),
        (
            "榮華",
            lanh(x.tren_can)
                && lanh(x.tren_chi)
                && (so == x.tren_can || so == x.tren_chi)
                && x.vuong_tuong(hanh_so),
        ),
        (
            "德慶",
            [
                DUC_CAN[x.can],
                (x.chi + 5) % 12,
                THIEN_DUC[hc.nguyet_kien],
                NGUYET_DUC[hc.nguyet_kien],
            ]
            .contains(&so)
                && x.tuong_tot(so),
        ),
    ]
}

/// Các khóa có can hợp, tam hợp, lục hợp.
fn khoa_hop(x: &Xet<'_>) -> [(&'static str, bool); 2] {
    let (so, hc) = (x.truyen[0], x.hc);
    let hop_can = |than: usize| {
        // Can độn của thần trong tuần; hai thần không vong không có can.
        let don = (than + 12 - x.dau_tuan) % 12;
        don < 10 && don % 5 == x.can % 5 && don != x.can
    };
    let co_hop = |v: usize, w: usize| luc_hop(v, w) || (v != w && v % 4 == w % 4);
    let tam_hop = {
        let [a, b, c] = x.truyen;
        a != b && b != c && a != c && a % 4 == b % 4 && b % 4 == c % 4
    };
    let nguoi_tot = |cung: Option<usize>| cung.is_some_and(|c| x.tuong_tot(x.tren(c)));
    [
        (
            "合歡",
            hop_can(x.tren_can)
                && (co_hop(so, x.chi) || co_hop(so, x.tren_can))
                && nguoi_tot(hc.menh)
                && nguoi_tot(hc.hanh_nien),
        ),
        (
            "和美",
            tam_hop
                && (luc_hop(x.tren_can, x.tren_chi)
                    || x.truyen
                        .iter()
                        .any(|v| luc_hop(*v, x.tren_can) || luc_hop(*v, x.tren_chi))),
        ),
    ]
}

/// Các khóa có hình, xung, phá, hại, mộ, quỷ, và 盤珠.
fn khoa_du(x: &Xet<'_>) -> [(&'static str, bool); 13] {
    let so = x.truyen[0];
    let (hanh_so, hanh_can, hanh_chi) = (HANH_CHI[so], HANH_CAN[x.can], HANH_CHI[x.chi]);
    let (htc, hth) = (HANH_CHI[x.tren_can], HANH_CHI[x.tren_chi]);
    let hc = x.hc;
    // Tính theo tháng giêng (Dần) là 0.
    let thang = (hc.nguyet_kien + 10) % 12;
    let thien_ma = (6 + 2 * thang) % 12;
    let tu_khi = [(5 + thang) % 12, (6 + thang) % 12];
    let bon_tren = [
        x.tren_can,
        x.tren(x.tren_can),
        x.tren_chi,
        x.tren(x.tren_chi),
    ];
    let mao_dau = |v: usize| matches!(v, 3 | 9);
    let (mo_can, mo_chi) = (MO[hanh_can], MO[hanh_chi]);
    let hom_qua = (KY_CUNG[(x.can + 9) % 10], (x.chi + 11) % 12);
    [
        (
            "遊子",
            x.truyen.iter().all(|v| HANH_CHI[*v] == 2)
                && (x.truyen.contains(&((x.dau_tuan + 3) % 12)) || x.truyen.contains(&thien_ma)),
        ),
        (
            "沖破",
            [x.chi, x.cung_can].iter().any(|c| (c + 6) % 12 == so) && x.cung(so) == pha(so),
        ),
        (
            "蕪淫",
            x.co_khac && khac(hth, hanh_can) && khac(htc, hanh_chi),
        ),
        (
            "侵害",
            (luc_hai(x.tren_can, x.cung_can) && (so == x.tren_can || so == x.cung_can))
                || (luc_hai(x.tren_chi, x.chi) && (so == x.tren_chi || so == x.chi)),
        ),
        (
            "刑傷",
            (so == HINH[x.chi] || so == HINH[x.cung_can])
                && (x.cung(so) == x.cung_can || x.cung(so) == x.chi),
        ),
        (
            "天禍",
            hc.tu_lap
                && (x.tren(hom_qua.0) == x.cung_can
                    || x.tren_can == hom_qua.0
                    || x.tren(hom_qua.1) == x.chi
                    || x.tren_chi == hom_qua.1),
        ),
        (
            "天獄",
            (x.tu_tu(hanh_so) || so == mo_can) && x.tren(TRUONG_SINH[hanh_can]) == 4,
        ),
        (
            "魄化",
            x.tuong(so) == "虎"
                && tu_khi.contains(&so)
                && [Some(x.cung_can), Some(x.chi), hc.hanh_nien].contains(&Some(x.cung(so))),
        ),
        (
            "三陰",
            !x.tt.thuan
                && x.sau_quy(x.cung_can)
                && x.sau_quy(x.chi)
                && x.tu_tu(hanh_so)
                && matches!(x.tuong(so), "玄" | "虎")
                && hc
                    .hanh_nien
                    .is_some_and(|n| khac(HANH_CHI[x.gio], HANH_CHI[n])),
        ),
        (
            "龍戰",
            mao_dau(x.chi) && mao_dau(so) && hc.hanh_nien.is_some_and(mao_dau),
        ),
        (
            "殃咎",
            x.noi_ve_can(khac)
                || (x.tren_can == mo_can && x.tren_chi == mo_chi)
                || (x.tren(mo_can) == x.cung_can && x.tren(mo_chi) == x.chi),
        ),
        (
            "鬼墓",
            (so == x.tren_can || so == x.tren_chi)
                && (so == mo_can || so == mo_chi || x.la_quy(so)),
        ),
        (
            "盤珠",
            [hc.thai_tue, hc.nguyet_kien, x.chi, x.gio]
                .iter()
                .chain(&x.truyen)
                .all(|v| bon_tren.contains(v)),
        ),
    ]
}

/// Tên (chữ Hán, như `du-lieu/tri-thuc/luc_nham/khoa_the.yaml`) các khóa trúng khi xét thêm hoàn cảnh. Khóa cần bản
/// mệnh hoặc hành niên thì chỉ xét khi biết.
pub fn khoa_the_theo_luc(
    ban: &BanKhoa,
    ngay: usize,
    gio: usize,
    lech: usize,
    tt: &ThienTuong,
    hc: &HoanCanh,
) -> Vec<&'static str> {
    let (can, chi) = (ngay % 10, ngay % 12);
    let x = Xet {
        truyen: ban.truyen,
        can,
        chi,
        cung_can: KY_CUNG[can],
        gio,
        lech,
        dau_tuan: (ngay - ngay % 10) % 12,
        tren_can: ban.tu_khoa[0].tren,
        tren_chi: ban.tu_khoa[2].tren,
        co_khac: ban
            .tu_khoa
            .iter()
            .any(|k| k.duoi_khac_tren() || k.tren_khac_duoi()),
        tt,
        hc,
    };
    khoa_lanh(&x)
        .into_iter()
        .chain(khoa_hop(&x))
        .chain(khoa_du(&x))
        .filter(|k| k.1)
        .map(|k| k.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use khk_lich::thoi_gian::Moc;

    use super::{GioiTinh, HoanCanh, hanh_nien, khoa_the_theo_luc, lap_ke};
    use crate::luc_nham::{Buoi, CAN, CHI, ThiepHai, lap_khoa, thien_tuong};

    fn chi(c: &str) -> usize {
        CHI.iter()
            .position(|b| *b == c)
            .unwrap_or_else(|| panic!("chi lạ {c}"))
    }

    /// Các khóa trúng của một dòng "ngày giờ tướng buổi; năm 子 tháng 戌 mệnh 亥 niên 午 cuối-mùa tứ-lập".
    fn trung(bang: &str) -> Vec<&'static str> {
        let (ban, them) = bang.split_once(';').unwrap_or((bang, ""));
        let o: Vec<&str> = ban.split_whitespace().collect();
        let them: Vec<&str> = them.split_whitespace().collect();
        let sau = |k: &str| them.iter().position(|x| *x == k).map(|i| chi(them[i + 1]));
        let ngay = (0..60)
            .find(|i| format!("{}{}", CAN[i % 10], CHI[i % 12]) == o[0])
            .unwrap();
        let (gio, tuong) = (chi(o[1]), chi(o[2]));
        let lech = (tuong + 12 - gio) % 12;
        let buoi = if o[3] == "dem" { Buoi::Dem } else { Buoi::Ngay };
        // Ví dụ của 刑傷 lấy sơ truyền theo dị bản xét mạnh trước (điểm `ln_thiep_hai`).
        let cach = if them.contains(&"mạnh-trước") {
            ThiepHai::ManhTruoc
        } else {
            ThiepHai::DoSau
        };
        let hc = HoanCanh {
            // Ví dụ không ghi năm thì lấy năm Thìn, không ghi tháng thì lấy tháng Tý.
            thai_tue: sau("năm").unwrap_or(4),
            nguyet_kien: sau("tháng").unwrap_or(0),
            cuoi_mua: them.contains(&"cuối-mùa"),
            tu_lap: them.contains(&"tứ-lập"),
            menh: sau("mệnh"),
            hanh_nien: sau("niên"),
        };
        khoa_the_theo_luc(
            &lap_khoa(ngay, lech, cach),
            ngay,
            gio,
            lech,
            &thien_tuong(ngay % 10, lech, buoi),
            &hc,
        )
    }

    /// Ví dụ in ngay dưới định nghĩa từng khóa, kèm năm, tháng, mệnh, hành niên mà ví dụ nói tới.
    #[test]
    fn nhu_vi_du_trong_sach() {
        for (ten, bang) in [
            ("三光", "甲午 未 酉 ngay; tháng 辰 cuối-mùa"),
            ("三陽", "乙丑 酉 戌 ngay; tháng 卯"),
            ("時泰", "戊寅 戌 卯 dem; năm 子 tháng 戌"),
            ("龍德", "癸酉 酉 巳 ngay; năm 巳 tháng 申"),
            ("官爵", "丁亥 巳 戌 ngay; năm 未 tháng 卯 mệnh 亥 niên 午"),
            ("富貴", "辛巳 丑 戌 dem; tháng 卯 mệnh 寅 niên 巳"),
            ("引從", "壬子 巳 戌 ngay"),
            ("亨通", "丙戌 申 亥 ngay"),
            ("榮華", "丙申 卯 子 ngay; tháng 寅"),
            ("德慶", "戊子 戌 卯 dem"),
            ("合歡", "戊申 子 申 dem; mệnh 亥 niên 辰"),
            ("和美", "壬午 巳 丑 ngay"),
            ("遊子", "乙巳 午 酉 ngay; tháng 辰"),
            ("沖破", "庚子 未 戌 ngay"),
            ("蕪淫", "甲子 卯 亥 ngay"),
            ("侵害", "丙子 申 卯 ngay"),
            ("刑傷", "庚午 寅 子 ngay; mạnh-trước"),
            ("天禍", "甲申 子 丑 ngay; tứ-lập"),
            ("天獄", "乙酉 午 亥 ngay; tháng 寅"),
            ("魄化", "壬戌 子 亥 ngay; tháng 未"),
            ("三陰", "癸丑 卯 子 ngay; tháng 寅 niên 丑"),
            ("龍戰", "丁卯 辰 戌 ngay; niên 卯"),
            ("殃咎", "辛酉 午 亥 ngay"),
            ("鬼墓", "壬申 丑 午 ngay"),
            ("盤珠", "甲子 丑 子 ngay; năm 戌 tháng 丑"),
        ] {
            let co = trung(bang);
            assert!(co.contains(&ten), "{ten} {bang}: {co:?}");
        }
    }

    /// Thiếu tuổi người hỏi thì không đoán: các khóa cần hành niên không trúng.
    #[test]
    fn thieu_tuoi_thi_khong_xet() {
        for (ten, bang) in [
            ("合歡", "戊申 子 申 dem"),
            ("三陰", "癸丑 卯 子 ngay; tháng 寅"),
            ("龍戰", "丁卯 辰 戌 ngay"),
            ("天禍", "甲申 子 丑 ngay"),
        ] {
            assert!(!trung(bang).contains(&ten), "{ten} {bang}");
        }
    }

    #[test]
    fn lap_xuan_2027() {
        // Lập Xuân 2027: 04/02 01:46 UTC.
        let luc = |thang, ngay| Moc::tu_ngay_gio(2027, thang, ngay, 0, 0, 0).unwrap();
        let lap = lap_ke(luc(1, 10)).unwrap();
        assert_eq!(lap, lap_ke(luc(2, 4)).unwrap());
        assert_eq!(lap.ngay(), luc(2, 4).ngay());
        assert_eq!(lap_ke(luc(2, 5)).unwrap().ngay().thang, 5);
    }

    #[test]
    fn hanh_nien_khoi_dan_va_than() {
        assert_eq!(hanh_nien(1, GioiTinh::Nam), Some(2));
        assert_eq!(hanh_nien(1, GioiTinh::Nu), Some(8));
        assert_eq!(hanh_nien(35, GioiTinh::Nam), Some(0));
        assert_eq!(hanh_nien(35, GioiTinh::Nu), Some(10));
        assert_eq!(hanh_nien(0, GioiTinh::Nam), None);
    }

    /// Không khóa nào trúng quá nhiều bàn, và khóa nào cũng có bàn trúng. Chạy với `--nocapture` để xem số.
    #[test]
    fn ti_le_trung() {
        let mut dem = std::collections::BTreeMap::<&str, usize>::new();
        let mut tong = 0;
        for ngay in 0..60 {
            for lech in 0..12 {
                let ban = lap_khoa(ngay, lech, ThiepHai::DoSau);
                for thang in 0..12 {
                    for gio in [3, 9, 0, 6] {
                        let hc = HoanCanh {
                            thai_tue: 6,
                            nguyet_kien: thang,
                            cuoi_mua: false,
                            tu_lap: gio == 3 && ngay % 15 == 0,
                            menh: Some(ngay % 12),
                            hanh_nien: Some((ngay / 12 + lech) % 12),
                        };
                        let buoi = if gio == 0 { Buoi::Dem } else { Buoi::Ngay };
                        let tt = thien_tuong(ngay % 10, lech, buoi);
                        tong += 1;
                        for k in khoa_the_theo_luc(&ban, ngay, gio, lech, &tt, &hc) {
                            *dem.entry(k).or_default() += 1;
                        }
                    }
                }
            }
        }
        println!("{tong} {dem:?}");
        assert_eq!(dem.len(), 25, "{dem:?}");
        assert!(dem.values().all(|n| n * 4 < tong), "{dem:?}");
    }
}
