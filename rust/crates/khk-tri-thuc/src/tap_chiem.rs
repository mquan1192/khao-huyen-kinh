//! Điềm mộng (周公解夢), điềm lạ theo giờ và Tiểu Lục Nhâm (玉匣記). Chỉ tra và đếm, không luận thêm.

use std::sync::OnceLock;

use serde_json::Value;

use crate::du_lieu::tap_chiem as goc;

/// Câu tương ứng ở 夢解全書 (Mộng Giải Toàn Thư) khi khác câu của 周公解夢.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoiChieu {
    /// Bản chép 周公解夢 sai chữ; lời Việt đã dịch theo câu này.
    ChepSai(&'static str),
    /// Hai sách nói ngược nhau.
    NoiNguoc {
        /// Câu Hán của sách kia.
        han: &'static str,
        /// Lời điềm của sách kia.
        vi: &'static str,
    },
}

/// Một điềm mộng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Diem {
    /// Tên mục của sách chứa điềm.
    pub muc: &'static str,
    /// Câu Hán.
    pub han: &'static str,
    /// Lời Việt, dạng "thấy gì: điềm gì".
    pub vi: &'static str,
    /// Chỗ khác với 夢解全書, nếu có.
    pub doi_chieu: Option<DoiChieu>,
}

/// Một trong 27 mục của 周公解夢.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Muc {
    /// Số thứ tự trong sách, từ 1.
    pub stt: usize,
    /// Tên Việt.
    pub vi: &'static str,
    /// Số điềm hiện ra (đã bỏ các điềm nên ẩn).
    pub so: usize,
}

struct Dong {
    stt: usize,
    diem: Diem,
    thuong: String,
    khong_dau: String,
}

fn chuoi(v: &'static Value) -> &'static str {
    v.as_str().unwrap_or_default()
}

fn mang(v: &'static Value) -> &'static [Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn doi_chieu(d: &'static Value, han: &str) -> Option<DoiChieu> {
    if let Some(dung) = d["chep_sai"][han].as_str() {
        return Some(DoiChieu::ChepSai(dung));
    }
    let n = &d["noi_nguoc"][han];
    n["han"].as_str().map(|han| DoiChieu::NoiNguoc {
        han,
        vi: chuoi(&n["vi"]),
    })
}

/// Mọi điềm được hiện, theo thứ tự của sách.
fn dong() -> &'static [Dong] {
    static O: OnceLock<Vec<Dong>> = OnceLock::new();
    O.get_or_init(|| {
        let d = &goc()["giai_mong"];
        let an: Vec<&str> = mang(&d["nen_an"]).iter().map(chuoi).collect();
        mang(&d["muc"])
            .iter()
            .enumerate()
            .flat_map(|(i, m)| mang(&m["diem"]).iter().map(move |x| (i + 1, m, x)))
            .filter(|(_, _, x)| !an.contains(&chuoi(&x[0])))
            .map(|(stt, m, x)| {
                let vi = chuoi(&x[1]);
                // Chỉ tìm ở phần thấy trong mộng, không tìm ở lời điềm đứng sau dấu hai chấm.
                let thuong = vi
                    .split_once(':')
                    .map_or(vi, |(thay, _)| thay)
                    .to_lowercase();
                Dong {
                    stt,
                    diem: Diem {
                        muc: chuoi(&m["vi"]),
                        han: chuoi(&x[0]),
                        vi,
                        doi_chieu: doi_chieu(&d["doi_chieu"], chuoi(&x[0])),
                    },
                    khong_dau: bo_dau(&thuong),
                    thuong,
                }
            })
            .collect()
    })
}

/// Bỏ dấu tiếng Việt của chữ thường, kể cả dấu rời (Unicode tổ hợp).
fn bo_dau(s: &str) -> String {
    s.chars()
        .filter(|c| !la_dau_roi(*c))
        .map(|c| match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'đ' => 'd',
            c => c,
        })
        .collect()
}

fn la_dau_roi(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

/// `cum` có trong `cau`, trọn từ ở hai đầu.
fn co_tron_tu(cau: &str, cum: &str) -> bool {
    cau.match_indices(cum).any(|(i, _)| {
        let truoc = cau[..i].chars().next_back();
        let sau = cau[i + cum.len()..].chars().next();
        !truoc.is_some_and(char::is_alphanumeric) && !sau.is_some_and(char::is_alphanumeric)
    })
}

/// Tên Bắc và Nam của cùng một con vật; tìm tên này thì tìm luôn tên kia.
const CUNG_NGHIA: [(&str, &str); 2] = [("lợn", "heo"), ("hổ", "cọp")];

/// Tìm điềm theo thứ thấy trong mộng (lời Việt, trọn từ) hoặc theo câu Hán.
///
/// Gõ có dấu thì khớp đúng dấu, gõ không dấu thì bỏ dấu cả hai bên. Phần "nằm mơ thấy" ở đầu được bỏ.
/// Cả cụm không có thì lấy các điềm chứa đủ mọi từ. Từ rỗng trả danh sách rỗng.
pub fn tim(tu: &str) -> Vec<Diem> {
    let mut tu = tu.trim().to_lowercase();
    for dau in ["nằm ", "ngủ ", "mơ ", "chiêm bao ", "mộng ", "thấy "] {
        if let Some(con) = tu.strip_prefix(dau) {
            tu = con.trim_start().to_owned();
        }
    }
    if tu.is_empty() {
        return Vec::new();
    }
    // Dấu rời (bàn phím gõ kiểu tổ hợp): so theo lối không dấu.
    let khong_dau = bo_dau(&tu) == tu || tu.chars().any(la_dau_roi);
    let cung_nghia = CUNG_NGHIA.iter().find_map(|(a, b)| match tu.as_str() {
        t if t == *a => Some(*b),
        t if t == *b => Some(*a),
        _ => None,
    });
    let tu_khong_dau = bo_dau(&tu);
    let dung = |d: &Dong| {
        d.diem.han.contains(tu.as_str())
            || matches!(d.diem.doi_chieu, Some(DoiChieu::ChepSai(h)) if h.contains(tu.as_str()))
            || co_tron_tu(&d.thuong, &tu)
            || cung_nghia.is_some_and(|t| co_tron_tu(&d.thuong, t))
    };
    let gan = |d: &Dong| khong_dau && co_tron_tu(&d.khong_dau, &tu_khong_dau);
    // Đúng chữ đã gõ đứng trước, bỏ dấu mới khớp đứng sau ("heo" trước "héo").
    let (truoc, sau): (Vec<&Dong>, Vec<&Dong>) = dong()
        .iter()
        .filter(|d| dung(d) || gan(d))
        .partition(|d| dung(d));
    if !truoc.is_empty() || !sau.is_empty() {
        return truoc.into_iter().chain(sau).map(|d| d.diem).collect();
    }
    dong()
        .iter()
        .filter(|d| {
            if khong_dau {
                tu_khong_dau
                    .split_whitespace()
                    .all(|t| co_tron_tu(&d.khong_dau, t))
            } else {
                tu.split_whitespace().all(|t| co_tron_tu(&d.thuong, t))
            }
        })
        .map(|d| d.diem)
        .collect()
}

/// 27 mục của sách.
pub fn cac_muc() -> Vec<Muc> {
    mang(&goc()["giai_mong"]["muc"])
        .iter()
        .enumerate()
        .map(|(i, m)| Muc {
            stt: i + 1,
            vi: chuoi(&m["vi"]),
            so: dong().iter().filter(|d| d.stt == i + 1).count(),
        })
        .collect()
}

/// Các điềm của mục `stt` (rỗng khi không có mục đó).
pub fn theo_muc(stt: usize) -> Vec<Diem> {
    dong()
        .iter()
        .filter(|d| d.stt == stt)
        .map(|d| d.diem)
        .collect()
}

/// 12 loại điềm lạ: `[{id, vi, han, gio: {子: {han, vi, nghi?}, ...}}]`; `vi` là chuỗi hoặc `{trai, phai}`.
pub fn loai_diem() -> &'static [Value] {
    mang(&goc()["diem_theo_gio"]["loai"])
}

/// Kết quả bấm Tiểu Lục Nhâm: vị trí 0..6 trong [`sau_cung`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bam {
    /// Cung của tháng.
    pub thang: usize,
    /// Cung của ngày.
    pub ngay: usize,
    /// Cung của giờ, là kết quả.
    pub gio: usize,
}

/// Bấm từ tháng (1..=12), ngày (1..=30) âm lịch và giờ (0 là Tý, 11 là Hợi).
///
/// Mỗi lần đếm, cung khởi tính là một. `None` khi số ngoài khoảng.
pub fn bam(thang: usize, ngay: usize, gio: usize) -> Option<Bam> {
    if !(1..=12).contains(&thang) || !(1..=30).contains(&ngay) || gio > 11 {
        return None;
    }
    let cung_thang = (thang - 1) % 6;
    let cung_ngay = (cung_thang + ngay - 1) % 6;
    Some(Bam {
        thang: cung_thang,
        ngay: cung_ngay,
        gio: (cung_ngay + gio) % 6,
    })
}

/// Sáu cung theo thứ tự đếm: `{han, vi, hanh, than, so, muc, dan, tho, dich, nghi?}`.
pub fn sau_cung() -> &'static [Value] {
    mang(&goc()["tieu_luc_nham"]["cung"])
}

/// Cách bấm theo sách: `{han, vi, chua_noi, vi_du}`.
pub fn cach_bam() -> &'static Value {
    &goc()["tieu_luc_nham"]["cach_tinh"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn du_muc_va_an_diem_nen_an() {
        let muc = cac_muc();
        assert_eq!(muc.len(), 27);
        assert_eq!(muc.iter().map(|m| m.so).sum::<usize>(), 988 - 10);
        assert_eq!(tim("持刀自殺").len(), 0);
        assert!(theo_muc(0).is_empty() && theo_muc(28).is_empty());
        assert_eq!(theo_muc(27).len(), muc[26].so);
    }

    #[test]
    fn tim_theo_dau_va_tron_tu() {
        let ran = tim("rắn");
        assert!(ran.len() > 10, "{}", ran.len());
        assert!(ran.iter().all(|d| d.vi.to_lowercase().contains("rắn")));
        // "răng" không dấu là "rang", không lẫn với "ran".
        assert!(tim("ran").iter().all(|d| !d.vi.contains("răng")));
        assert_eq!(tim("Nằm mơ thấy rắn"), ran);
        assert_eq!(tim("ra\u{306}\u{301}n").len(), tim("ran").len());
        // "được tiền" ở lời điềm không tính là mơ thấy tiền.
        assert!(tim("tiền").iter().all(|d| {
            d.vi.split(':')
                .next()
                .is_some_and(|t| t.to_lowercase().contains("tiền"))
        }));
        assert_ne!(tim("蛇").len(), 0);
        assert!(tim("lợn").len() > 5);
        assert_eq!(tim("lợn")[..], tim("heo")[..tim("lợn").len()]);
        assert!(tim("  ").is_empty() && tim("(").is_empty());
        assert_eq!(tim("xe máy điện").len(), 0);
    }

    #[test]
    fn doi_chieu_voi_mong_giai_toan_thu() {
        let d = &goc()["giai_mong"]["doi_chieu"];
        let so = |k: &str| d[k].as_object().expect("bảng").len();
        let (mut sai, mut nguoc) = (0, 0);
        for x in dong() {
            match x.diem.doi_chieu {
                Some(DoiChieu::ChepSai(h)) => {
                    assert_ne!(h, x.diem.han);
                    sai += 1;
                }
                Some(DoiChieu::NoiNguoc { han, vi }) => {
                    assert!(han != x.diem.han && !vi.is_empty(), "{han}");
                    nguoc += 1;
                }
                None => {}
            }
        }
        // Khóa gõ sai sẽ không gắn được vào điềm nào.
        assert_eq!((sai, nguoc), (so("chep_sai"), so("noi_nguoc")));
        assert_eq!((sai, nguoc), (39, 17));
        // Chữ 剔 chỉ có ở câu đã sửa (bản chép ghi 刷).
        assert!(tim("剔牙").iter().any(|d| d.vi.starts_with("Xỉa răng")));
    }

    #[test]
    fn diem_du_12_gio() {
        assert_eq!(loai_diem().len(), 12);
        for l in loai_diem() {
            for c in "子丑寅卯辰巳午未申酉戌亥".chars().map(String::from) {
                let v = &l["gio"][&c]["vi"];
                assert!(
                    v.is_string() || (v["trai"].is_string() && v["phai"].is_string()),
                    "{} {c}",
                    l["id"]
                );
            }
        }
    }

    #[test]
    fn bam_dung_vi_du_cua_sach() {
        // 三月初五日辰時: tháng ở 速喜, ngày ở 大安, giờ ở 小吉.
        let b = bam(3, 5, 4).expect("trong khoảng");
        let ten = |i: usize| sau_cung()[i]["han"].as_str();
        assert_eq!(
            [ten(b.thang), ten(b.ngay), ten(b.gio)],
            [Some("速喜"), Some("大安"), Some("小吉")]
        );
        assert_eq!(cach_bam()["vi_du"]["cung"], "小吉");
        assert!(bam(13, 1, 0).is_none() && bam(1, 31, 0).is_none() && bam(1, 1, 12).is_none());
    }
}
