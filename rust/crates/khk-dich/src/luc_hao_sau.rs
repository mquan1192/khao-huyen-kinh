//! Lục Hào, phần xét sâu theo Tăng San Bốc Dịch (增刪卜易) và Bốc Phệ Chính Tông (卜筮正宗): tiến thoái
//! thần, ám động, nhật phá, phản ngâm, phục ngâm, quái thân ở hào ẩn, các ngày có thể ứng.
//!
//! Chỉ ghi dấu hiệu, không luận tốt xấu. Hào đánh số 1 (dưới cùng) tới 6. Lời giải nghĩa của từng dấu
//! hiệu nằm ở `du-lieu/tri-thuc/luc_hao/quy_tac.yaml`; mã ở [`DauHieu::ma`] và [`Ngam::ma`] khớp khóa `may` ở đó.

use crate::{Hanh, Que, branch_hanh, clash, combine, hexagram, palace_sequence, que_thuan};

/// Dấu hiệu của một hào.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DauHieu {
    /// Chi của hào vắng trong tuần của ngày.
    TuanKhong,
    /// Tháng xung hào.
    NguyetPha,
    /// Hào động gặp ngày xung.
    DongGapXung,
    /// Hào tĩnh, vượng hoặc tướng theo tháng, bị ngày xung.
    AmDong,
    /// Hào tĩnh, không vượng tướng, bị ngày xung.
    NhatPha,
    /// Ngày hợp hào.
    NhatHop,
    /// Động hóa ra chi đứng kế sau, cùng hành.
    TienThan,
    /// Động hóa ra chi đứng kế trước, cùng hành.
    ThoaiThan,
    /// Hào biến sinh lại hào động.
    HoiDauSinh,
    /// Hào biến khắc lại hào động.
    HoiDauKhac,
    /// Hào biến xung hào động.
    HoaXung,
    /// Hào biến hợp hào động.
    HoaHop,
}

impl DauHieu {
    /// Mã trong dữ liệu.
    pub fn ma(self) -> &'static str {
        match self {
            Self::TuanKhong => "tuan_khong",
            Self::NguyetPha => "nguyet_pha",
            Self::DongGapXung => "dong_gap_xung",
            Self::AmDong => "am_dong",
            Self::NhatPha => "nhat_pha",
            Self::NhatHop => "nhat_hop",
            Self::TienThan => "tien_than",
            Self::ThoaiThan => "thoai_than",
            Self::HoiDauSinh => "hoi_dau_sinh",
            Self::HoiDauKhac => "hoi_dau_khac",
            Self::HoaXung => "hoa_xung",
            Self::HoaHop => "hoa_hop",
        }
    }
}

/// Phản ngâm hoặc phục ngâm giữa quẻ chủ và quẻ biến.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ngam {
    /// Cả hai quái đều hóa sang quái đối cung.
    QuaiPhanNgam,
    /// Hào phản ngâm (Khôn và Tốn đổi nhau).
    HaoPhanNgam(Cho),
    /// Phục ngâm (Càn và Chấn đổi nhau).
    PhucNgam(Cho),
}

/// Chỗ bị phản ngâm, phục ngâm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cho {
    /// Quẻ trong (hào 1 tới 3).
    Trong,
    /// Quẻ ngoài (hào 4 tới 6).
    Ngoai,
    /// Cả trong và ngoài.
    CaHai,
}

impl Ngam {
    /// Mã trong dữ liệu.
    pub fn ma(self) -> &'static str {
        match self {
            Self::QuaiPhanNgam => "quai_phan_ngam",
            Self::HaoPhanNgam(Cho::Trong) => "hao_phan_ngam_trong",
            Self::HaoPhanNgam(Cho::Ngoai) => "hao_phan_ngam_ngoai",
            Self::HaoPhanNgam(Cho::CaHai) => "hao_phan_ngam_ca_hai",
            Self::PhucNgam(Cho::Trong) => "phuc_ngam_trong",
            Self::PhucNgam(Cho::Ngoai) => "phuc_ngam_ngoai",
            Self::PhucNgam(Cho::CaHai) => "phuc_ngam_ca_hai",
        }
    }

    /// Chỗ xảy ra.
    pub fn cho(self) -> Cho {
        match self {
            Self::QuaiPhanNgam => Cho::CaHai,
            Self::HaoPhanNgam(c) | Self::PhucNgam(c) => c,
        }
    }
}

/// Kết quả xét một quẻ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Xet {
    /// Dấu hiệu của sáu hào, từ hào 1.
    pub hao: [Vec<DauHieu>; 6],
    /// Phản ngâm, phục ngâm.
    pub ngam: Vec<Ngam>,
}

/// Chi mà `chi` tiến tới (bảy cặp cả hai sách cùng chép); Tuất không có.
fn tien(chi: usize) -> Option<usize> {
    match chi {
        11 => Some(0),
        1 => Some(4),
        2 => Some(3),
        4 => Some(7),
        5 => Some(6),
        7 => Some(10),
        8 => Some(9),
        _ => None,
    }
}

/// Vượng (cùng hành với tháng) hoặc tướng (tháng sinh hào).
fn vuong_tuong(chi: usize, thang: usize) -> bool {
    let (h, t) = (branch_hanh(chi), branch_hanh(thang));
    h == t || t.sinh() == h
}

/// Hai chi vắng trong tuần của ngày thứ `ngay60` (0 là Giáp Tý).
fn tuan_khong(ngay60: usize) -> [usize; 2] {
    let dau = ngay60 - ngay60 % 10;
    [(dau + 10) % 12, (dau + 11) % 12]
}

/// Hai quái khác nhau và đúng là cặp `doi`, không kể thứ tự.
fn la_cap(a: &str, b: &str, doi: (&str, &str)) -> bool {
    (a, b) == doi || (b, a) == doi
}

fn phan_phuc(chu: &Que, bien: &Que) -> Vec<Ngam> {
    const DOI_CUNG: [(&str, &str); 4] = [("乾", "巽"), ("坎", "離"), ("艮", "坤"), ("震", "兌")];
    let trong = (chu.lower.han, bien.lower.han);
    let ngoai = (chu.upper.han, bien.upper.han);
    let cho =
        |doi: (&str, &str)| match (la_cap(trong.0, trong.1, doi), la_cap(ngoai.0, ngoai.1, doi)) {
            (true, true) => Some(Cho::CaHai),
            (true, false) => Some(Cho::Trong),
            (false, true) => Some(Cho::Ngoai),
            (false, false) => None,
        };
    let doi_cung = |c: (&str, &str)| DOI_CUNG.iter().any(|&d| la_cap(c.0, c.1, d));
    let mut r = Vec::new();
    if doi_cung(trong) && doi_cung(ngoai) {
        r.push(Ngam::QuaiPhanNgam);
    }
    r.extend(cho(("坤", "巽")).map(Ngam::HaoPhanNgam));
    r.extend(cho(("乾", "震")).map(Ngam::PhucNgam));
    r
}

/// Xét quẻ `chu`, quẻ biến `bien` (nếu có hào động), tháng `thang` (chỉ số chi) và ngày `ngay60`.
pub fn xet(chu: &Que, bien: Option<&Que>, thang: usize, ngay60: usize) -> Xet {
    let ngay = ngay60 % 12;
    let khong = tuan_khong(ngay60);
    let mut hao: [Vec<DauHieu>; 6] = Default::default();
    for (i, l) in chu.lines.iter().enumerate() {
        let chi = l.branch;
        let hoa = bien
            .map(|b| &b.lines[i])
            .filter(|b| b.yang != l.yang)
            .map(|b| b.branch);
        let d = &mut hao[i];
        if khong.contains(&chi) {
            d.push(DauHieu::TuanKhong);
        }
        if clash(chi) == thang {
            d.push(DauHieu::NguyetPha);
        }
        if clash(chi) == ngay {
            d.push(if hoa.is_some() {
                DauHieu::DongGapXung
            } else if vuong_tuong(chi, thang) {
                DauHieu::AmDong
            } else {
                DauHieu::NhatPha
            });
        }
        if combine(chi) == ngay {
            d.push(DauHieu::NhatHop);
        }
        let Some(c) = hoa else { continue };
        let (h, hc): (Hanh, Hanh) = (branch_hanh(chi), branch_hanh(c));
        d.extend(
            [
                (DauHieu::TienThan, tien(chi) == Some(c)),
                (DauHieu::ThoaiThan, tien(c) == Some(chi)),
                (DauHieu::HoiDauSinh, hc.sinh() == h),
                (DauHieu::HoiDauKhac, hc.khac() == h),
                (DauHieu::HoaXung, clash(chi) == c),
                (DauHieu::HoaHop, combine(chi) == c),
            ]
            .into_iter()
            .filter_map(|(k, dung)| dung.then_some(k)),
        );
    }
    Xet {
        hao,
        ngam: bien.map_or_else(Vec::new, |b| phan_phuc(chu, b)),
    }
}

/// Các hào ẩn mang quái thân: hào cùng vị trí của quẻ đầu cung. Rỗng khi quái thân đã hiện trong quẻ.
pub fn quai_than_an(q: &Que) -> Vec<u8> {
    let the = usize::from(q.world_line);
    let dau = if q.lines[the - 1].yang { 0 } else { 6 };
    let chi = (dau + the - 1) % 12;
    if q.lines.iter().any(|l| l.branch == chi) {
        return Vec::new();
    }
    que_thuan(q.palace)
        .lines
        .iter()
        .filter(|l| l.branch == chi)
        .map(|l| l.line)
        .collect()
}

/// Vì sao một ngày có thể là lúc việc ứng (應期).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LyDo {
    /// Hào tĩnh gặp ngày cùng chi hoặc ngày xung.
    Tinh,
    /// Hào động gặp ngày cùng chi hoặc ngày hợp.
    Dong,
    /// Hào hóa tiến thần: ngày cùng chi hoặc ngày hợp.
    HoaTien,
    /// Hào hóa thoái thần: ngày cùng chi hoặc ngày xung.
    HoaThoai,
    /// Đang tuần không: ngày cùng chi (ra khỏi tuần) hoặc ngày xung.
    TuanKhong,
    /// Đang nguyệt phá: ngày cùng chi hoặc ngày hợp.
    NguyetPha,
    /// Đang bị hợp: ngày xung mở.
    BiHop,
}

/// Các chi ngày có thể ứng của hào thứ `i` (đếm từ 0), kèm lý do, theo thứ tự chi trong ngày cùng chi trước.
pub fn ung_ky(chu: &Que, x: &Xet, bien: Option<&Que>, i: usize) -> Vec<(usize, Vec<LyDo>)> {
    let hao = &chu.lines[i];
    let co = |d: DauHieu| x.hao[i].contains(&d);
    let dong = bien.is_some_and(|b| b.lines[i].yang != hao.yang);
    let (tri, xung, hop) = (hao.branch, clash(hao.branch), combine(hao.branch));
    let mut kq: Vec<(usize, Vec<LyDo>)> = Vec::new();
    let mut them = |ds: &[usize], ly: LyDo| {
        for &chi in ds {
            match kq.iter_mut().find(|(c, _)| *c == chi) {
                Some((_, cu)) => cu.push(ly),
                None => kq.push((chi, vec![ly])),
            }
        }
    };
    if co(DauHieu::TienThan) {
        them(&[tri, hop], LyDo::HoaTien);
    } else if co(DauHieu::ThoaiThan) {
        them(&[tri, xung], LyDo::HoaThoai);
    } else if dong {
        them(&[tri, hop], LyDo::Dong);
    } else {
        them(&[tri, xung], LyDo::Tinh);
    }
    if co(DauHieu::TuanKhong) {
        them(&[tri, xung], LyDo::TuanKhong);
    }
    if co(DauHieu::NguyetPha) {
        them(&[tri, hop], LyDo::NguyetPha);
    }
    if co(DauHieu::NhatHop) || co(DauHieu::HoaHop) {
        them(&[xung], LyDo::BiHop);
    }
    kq
}

/// Tìm quẻ theo tên gọn trong sách (恆, 噬嗑, 乾); `None` nếu không có.
pub fn que_ten_gon(ten: &str) -> Option<Que> {
    let ten = match ten {
        "遯" => "遁",
        "既濟" => "旣濟",
        "无妄" => "無妄",
        _ => ten,
    };
    (0..8).flat_map(palace_sequence).map(hexagram).find(|q| {
        // Quẻ thuần tên "乾爲天" gọi theo chữ đầu; quẻ khác bỏ hai chữ tượng đầu ("雷風恆").
        if q.lower.han == q.upper.han {
            q.lower.han == ten
        } else {
            q.name
                .char_indices()
                .nth(2)
                .is_some_and(|(p, _)| &q.name[p..] == ten)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tien_thoai_nguoc_chieu() {
        // Bảy cặp, mỗi cặp cùng hành; riêng 亥子 cũng cùng Thủy.
        let cap: Vec<(usize, usize)> = (0..12).filter_map(|c| tien(c).map(|t| (c, t))).collect();
        assert_eq!(cap.len(), 7);
        assert!(cap.iter().all(|&(a, b)| branch_hanh(a) == branch_hanh(b)));
    }

    #[test]
    fn du_64_ten_gon() {
        for ten in ["乾", "坤", "遯", "恆", "大過", "噬嗑", "既濟", "无妄"] {
            assert!(que_ten_gon(ten).is_some(), "{ten}");
        }
        assert!(que_ten_gon("天").is_none() && que_ten_gon("").is_none());
    }

    #[test]
    fn ung_ky_gop_ly_do_cung_chi() {
        // 比 tháng Thìn, ngày Giáp Tý: hào 3 (Mão) tĩnh, không dính ngày tháng.
        let q = que_ten_gon("比").expect("có quẻ Tỷ");
        let x = xet(&q, None, 4, 0);
        assert_eq!(
            ung_ky(&q, &x, None, 2),
            [(3, vec![LyDo::Tinh]), (9, vec![LyDo::Tinh])]
        );
        // Hào 5 (Tuất) vừa tuần không vừa nguyệt phá: ngày Tuất gom ba lý do.
        assert_eq!(x.hao[4], [DauHieu::TuanKhong, DauHieu::NguyetPha]);
        assert_eq!(
            ung_ky(&q, &x, None, 4)[0],
            (10, vec![LyDo::Tinh, LyDo::TuanKhong, LyDo::NguyetPha])
        );
    }
}
