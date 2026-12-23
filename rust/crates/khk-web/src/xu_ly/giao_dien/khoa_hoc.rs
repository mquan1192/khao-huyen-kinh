//! Trang Khoa học và hai đoạn của phần Thử mù lá số: `POST /phan/thu-mu` ra đề, `POST /phan/thu-mu-cham`
//! chấm.
//!
//! Không giữ trạng thái: đề dựng lại được từ ngày giờ sinh và số `hat` của biểu mẫu. Bốn lời mồi của mỗi câu
//! lấy từ lá số thật của những ngày sinh ngẫu nhiên (cùng giới), tính bằng cùng `run_mon` với lá số người làm.

use khk_giao_dien::khoa_hoc::{self as trang_kh, Cau, DauVao, KetQuaCau, SachPhieu};
use khk_giao_dien::la_so::Nhap;
use khk_giao_dien::{BoiCanh, Man};
use khk_lich::thoi_gian::Ngay;
use serde_json::{Value, json};

use super::{BieuMau, Doan, Phan};
use crate::api::{self, ApiError, Loi};

pub(super) const PHAN: &[Phan] = &[
    Phan {
        ten: "thu-mu",
        man: Man::KhoaHoc,
        tinh: |f, bc, n| ra_de(f, bc, n).map(Doan::ok),
    },
    Phan {
        ten: "thu-mu-cham",
        man: Man::KhoaHoc,
        tinh: |f, _, n| cham(f, n).map(Doan::ok),
    },
];

/// Thứ tự mười bốn chính tinh trong sách: cung có hai chính tinh thì lấy sao đứng trước.
const CHINH_TINH: [&str; 14] = [
    "紫微", "天機", "太陽", "武曲", "天同", "廉貞", "天府", "太陰", "貪狼", "巨門", "天相", "天梁",
    "七殺", "破軍",
];
/// Từ bậc này trở đi (不得地, 落陷) dùng lời của chỗ hãm khi sách tách riêng.
const BAC_HAM: i64 = 6;
/// Số lá số mồi tối đa cho một đề, để một yêu cầu không tính quá lâu.
const MOI_TOI_DA: usize = 40;

/// Cả trang; `ten_phan` khác rỗng khi biểu mẫu Thử mù gửi không có JavaScript.
pub(super) fn trang(bc: &BoiCanh<'_>, ten_phan: &str, ket_qua: Option<&str>) -> String {
    let sach: Vec<SachPhieu<'_>> = khk_tri_thuc::sach_phieu_nha()
        .into_iter()
        .map(|(ma, dich)| SachPhieu { ma, dich })
        .collect();
    let vao = DauVao {
        du_lieu: khk_tri_thuc::khoa_hoc(),
        sach: &sach,
    };
    let mo = if ten_phan.starts_with("thu-mu") {
        "thu-mu"
    } else {
        "nang-gio"
    };
    trang_kh::trang(bc, &vao, mo, ket_qua)
}

/// Bộ sinh số `SplitMix64`: chỉ để trộn đề, không dùng cho bảo mật.
struct Tron(u64);

impl Tron {
    /// Hạt lấy từ mọi ô của người làm (FNV-1a), nên cùng ngày sinh và cùng `hat` thì ra cùng một đề.
    fn moi(chu: &str) -> Self {
        Self(chu.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        }))
    }

    /// Một số trong `0..n`.
    fn duoi(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        u32::try_from(z % u64::from(n)).unwrap_or_default()
    }
}

/// Lá số Tử Vi từ dữ liệu của `POST /api/tu-vi`.
fn la_so(vao: &Value) -> Result<Value, Loi> {
    let kq = Value::Object(api::run_mon("tu-vi", vao, "json", None)?);
    if api::dung_py(kq.get("ok")) {
        return Ok(kq);
    }
    let tb = kq["error"]["message"].as_str().unwrap_or("lỗi không rõ");
    Err(ApiError::new(422, "INPUT_INVALID", format!("Chưa lập được lá số: {tb}")).into())
}

/// Chính tinh của một cung: (chữ Hán, tên Việt, có ở chỗ hãm không); cung trống mượn cung đối diện.
fn sao_cung<'a>(ls: &'a Value, cung: &str) -> Option<(&'a str, &'a str, bool)> {
    let tim = |ten: &str| {
        let ds = ls["chart"]["palaces"].as_array()?;
        ds.iter().find(|p| p["name_vi"] == ten)
    };
    let dung_dau = |p: &'a Value| {
        let ds = p["main_stars"].as_array()?;
        CHINH_TINH
            .iter()
            .find_map(|c| ds.iter().find(|s| s["han"] == *c))
    };
    let p = tim(cung)?;
    let s =
        dung_dau(p).or_else(|| dung_dau(tim(p["tam_phuong_tu_chinh"]["doi_cung"].as_str()?)?))?;
    let ham = s["brightness"]["rank"]
        .as_i64()
        .is_some_and(|b| b >= BAC_HAM);
    Some((s["han"].as_str()?, s["vi"].as_str()?, ham))
}

/// Lời của lá số cho một câu, kèm tên sao đã dùng.
fn loi_cua<'a>(cau: &'a Value, ls: &'a Value) -> Option<(&'a str, &'a str)> {
    let (han, vi, ham) = sao_cung(ls, cau["cung"].as_str()?)?;
    let loi = cau["ham"][han]
        .as_str()
        .filter(|_| ham)
        .or_else(|| cau["loi"][han].as_str())?;
    Some((loi, vi))
}

/// Một câu đã trộn: câu, chỗ của lời thật, tên cung và tên sao.
struct CauDe {
    cau: Cau<'static>,
    dung: usize,
    cung: &'static str,
    sao: String,
}

fn o<'a>(f: &'a BieuMau, ten: &str) -> &'a str {
    f.iter()
        .find(|(k, _)| k == ten)
        .map_or("", |(_, v)| v.trim())
}

/// `hat` của biểu mẫu: tối đa mười hai chữ số.
fn hat(f: &BieuMau) -> String {
    o(f, "hat")
        .chars()
        .filter(char::is_ascii_digit)
        .take(12)
        .collect()
}

fn lap_de(nhap: &Nhap, hat: &str) -> Result<Vec<CauDe>, Loi> {
    let cac_cau = khk_tri_thuc::khoa_hoc()["thu_mu"]["cau"]
        .as_array()
        .ok_or(Loi::NoiBo("thu_mu"))?;
    let vao = nhap.tu_vi();
    let that = la_so(&vao)?;
    let mut tron = Tron::moi(&format!("{hat}|{vao}"));
    let mut de = Vec::with_capacity(cac_cau.len());
    for c in cac_cau {
        let (loi, sao) = loi_cua(c, &that).ok_or(Loi::NoiBo("thu_mu sao"))?;
        // Lời lấy ra là của dữ liệu nhúng; tên sao là của lá số nên phải chép.
        let loi = tinh_cua(c, loi).ok_or(Loi::NoiBo("thu_mu loi"))?;
        de.push((c, vec![loi], sao.to_owned()));
    }
    for _ in 0..MOI_TOI_DA {
        if de.iter().all(|(_, l, _)| l.len() == 5) {
            break;
        }
        let ngay = format!(
            // Lịch Việt Nam của QMystic bắt đầu từ năm 1968.
            "{}-{:02}-{:02} {:02}:30",
            1970 + tron.duoi(40),
            1 + tron.duoi(12),
            1 + tron.duoi(28),
            tron.duoi(23)
        );
        let moi = la_so(&json!({
            "gender": vao["gender"], "query_year": vao["query_year"], "utc_offset": 7,
            "calendar_type": "solar", "birth_time": ngay,
        }))?;
        for (c, l, _) in &mut de {
            if l.len() < 5
                && let Some(x) = loi_cua(c, &moi).and_then(|(x, _)| tinh_cua(c, x))
                && !l.contains(&x)
            {
                l.push(x);
            }
        }
    }
    de.into_iter()
        .map(|(c, mut l, sao)| {
            // Hết trần lá số mồi (rất hiếm): lấy thêm lời của các sao còn lại.
            for s in CHINH_TINH {
                if l.len() < 5
                    && let Some(x) = c["loi"][s].as_str()
                    && !l.contains(&x)
                {
                    l.push(x);
                }
            }
            let that = l[0];
            for i in (1..l.len()).rev() {
                let n = u32::try_from(i + 1).unwrap_or(1);
                l.swap(i, usize::try_from(tron.duoi(n)).unwrap_or_default());
            }
            let dung = l.iter().position(|x| *x == that).unwrap_or_default();
            Ok(CauDe {
                cau: Cau {
                    ten: c["ten"].as_str().unwrap_or_default(),
                    loi: l.try_into().map_err(|_| Loi::NoiBo("thu_mu thiếu lời"))?,
                },
                dung,
                cung: c["cung"].as_str().unwrap_or_default(),
                sao,
            })
        })
        .collect()
}

/// Cùng lời đó trong dữ liệu nhúng (sống suốt chương trình).
fn tinh_cua(cau: &'static Value, loi: &str) -> Option<&'static str> {
    ["loi", "ham"].iter().find_map(|k| {
        let o = cau[*k].as_object()?;
        o.values().filter_map(Value::as_str).find(|x| *x == loi)
    })
}

fn doc(f: &BieuMau, hom_nay: Ngay) -> Result<Nhap, Loi> {
    Nhap::doc(f, hom_nay.nam).map_err(|m| ApiError::new(422, "INPUT_INVALID", m).into())
}

fn ra_de(f: &BieuMau, bc: &BoiCanh<'_>, hom_nay: Ngay) -> Result<String, Loi> {
    let nhap = doc(f, hom_nay)?;
    let hat = hat(f);
    let de = lap_de(&nhap, &hat)?;
    let cau: Vec<Cau<'_>> = de.iter().map(|c| c.cau).collect();
    Ok(trang_kh::de(bc, &cau, &nhap, &hat))
}

fn cham(f: &BieuMau, hom_nay: Ngay) -> Result<String, Loi> {
    let de = lap_de(&doc(f, hom_nay)?, &hat(f))?;
    let kq = de
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let chon = o(f, &format!("c{i}")).parse().ok().filter(|x| *x < 5);
            Ok(KetQuaCau {
                cau: c.cau,
                chon: chon.ok_or_else(|| {
                    ApiError::new(422, "INPUT_INVALID", format!("Câu {} chưa chọn", i + 1))
                })?,
                dung: c.dung,
                tu: (c.cung, &c.sao),
            })
        })
        .collect::<Result<Vec<_>, Loi>>()?;
    Ok(trang_kh::ket_qua(&kq))
}

#[cfg(test)]
mod tests {
    use khk_giao_dien::khoa_hoc::doan_mo_khop;
    use khk_giao_dien::la_so::Nhap;

    use super::{CauDe, lap_de};

    fn nhap(ngay: &str, thang: &str) -> Nhap {
        let f = [
            ("cal", "solar"),
            ("d", ngay),
            ("m", thang),
            ("y", "1991"),
            ("t", "08:30"),
            ("g", "nam"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()));
        Nhap::doc(&f, 2026).unwrap()
    }

    fn vet(de: &[CauDe]) -> Vec<(usize, [&str; 5])> {
        de.iter().map(|c| (c.dung, c.cau.loi)).collect()
    }

    #[test]
    fn de_dung_lai_duoc_va_doi_theo_hat() {
        let n = nhap("12", "5");
        let de = lap_de(&n, "7").unwrap();
        assert_eq!(de.len(), 12);
        assert_eq!(vet(&de), vet(&lap_de(&n, "7").unwrap()));
        assert_ne!(vet(&de), vet(&lap_de(&n, "8").unwrap()));
        for c in &de {
            let mut l = c.cau.loi.to_vec();
            l.sort_unstable();
            l.dedup();
            assert_eq!(l.len(), 5, "{}", c.cau.ten);
        }
        // Mệnh có Thiên Lương; Điền Trạch trống, mượn Tử Vi ở cung Tử Tức đối diện.
        assert_eq!(de[0].sao, "Thiên Lương");
        assert_eq!(
            de.iter().find(|c| c.cung == "Điền Trạch").unwrap().sao,
            "Tử Vi"
        );
    }

    /// Chọn bừa (luôn ô thứ nhất) phải trúng khoảng một phần năm: chỗ của lời thật được trộn đều.
    #[test]
    fn cho_cua_loi_that_tron_deu() {
        let mut dem = [0_u32; 5];
        for d in 1..=28 {
            for c in lap_de(&nhap(&d.to_string(), "3"), "1").unwrap() {
                dem[c.dung] += 1;
            }
        }
        // 336 câu, mong đợi 67 mỗi chỗ, độ lệch chuẩn 7,3.
        assert!(dem.iter().all(|x| (40..=95).contains(x)), "{dem:?}");
    }

    #[test]
    fn so_doan_mo_cua_bieu_do_dung_cong_thuc() {
        assert!(doan_mo_khop(khk_tri_thuc::khoa_hoc()));
    }
}
