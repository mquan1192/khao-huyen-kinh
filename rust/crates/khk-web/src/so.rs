//! "Sổ của tôi": dữ liệu mỗi người lưu theo tài khoản, mỗi người một tệp JSON trong thư mục trạng thái của
//! dịch vụ. Tên tệp là SHA-256 của mã tài khoản (`sub`); tệp không có email hay tên trong tài khoản.
//!
//! Ghi ra tệp tạm, `fsync` rồi đổi tên, nên mất điện giữa chừng vẫn còn bản cũ hoặc bản mới. Tệp hỏng thì
//! báo lỗi, không ghi đè. Mỗi ngày chép một bản vào `sao-luu/`, giữ bảy bản.

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use khk_giao_dien::Man;
use khk_giao_dien::la_so::{Nhap, NhapNgay};
use khk_lich::am_lich::{LunarDate, lunar_to_solar_1900};
use khk_lich::thoi_gian::Ngay;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest as _, Sha256};

use crate::api::{ApiError, Loi};
use crate::xu_ly::ngay_luc;

/// Số lá số một người được giữ.
pub(crate) const LA_SO_TOI_DA: usize = 30;
/// Số lần xem gần nhất được giữ.
const LICH_SU_TOI_DA: usize = 50;
/// Số dòng giỗ, và số dòng ngày tốt, của danh sách Nhắc ngày (bằng số dòng biểu mẫu cho thêm).
const NHAC_DONG_TOI_DA: usize = 20;
/// Độ dài tên người được giỗ, tên việc (ký tự), như biểu mẫu Nhắc ngày.
const NHAC_TEN_TOI_DA: usize = 60;
/// Độ dài tên gợi nhớ (ký tự).
const TEN_TOI_DA: usize = 40;
/// Người dưới tuổi này chỉ xem, không lưu (chủ dự án chốt ngày 30/12/2026).
const TUOI_LUU: i32 = 16;
/// Số bản sao hằng ngày được giữ.
const SO_BAN_SAO: usize = 7;
/// Cỡ tối đa của một tệp; lớn hơn là tệp hỏng.
const TEP_TOI_DA: u64 = 1024 * 1024;
const PHIEN_BAN: u32 = 1;

/// Một lá số đã lưu: các ô của biểu mẫu Lá số, đủ để mở lại.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct LaSo {
    id: u64,
    ten: String,
    nhap: Map<String, Value>,
}

/// Một lần xem: chỉ có mục nào, lá số nào trong sổ, lúc nào. Không có nội dung đã nhập hay đã hỏi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct LanXem {
    muc: String,
    la_so: Option<u64>,
    /// Mili giây từ 01/01/1970 UTC.
    luc: i64,
}

/// Danh sách Nhắc ngày đang đồng bộ: các ô của biểu mẫu, theo thứ tự (tên ô, giá trị).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Nhac {
    /// Số bản, tăng sau mỗi lần ghi và không dùng lại; máy gửi số bản cũ thì bị từ chối.
    ban: i64,
    o: Vec<(String, String)>,
}

/// Sổ của một người.
#[expect(clippy::struct_field_names, reason = "tên khóa trong tệp và trong API")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct So {
    /// Phiên bản của cách ghi tệp.
    v: u32,
    /// Tăng sau mỗi lần ghi.
    ban: u64,
    /// Mã cho lá số kế tiếp; không dùng lại mã đã xóa.
    ke: u64,
    la_so: Vec<LaSo>,
    /// Có ghi lịch sử xem không; tắt sẵn, người dùng tự bật.
    #[serde(default)]
    ghi_lich_su: bool,
    /// Mới nhất đứng đầu.
    #[serde(default)]
    lich_su: Vec<LanXem>,
    /// Trống khi người dùng chưa bật đồng bộ Nhắc ngày.
    #[serde(default)]
    nhac: Option<Nhac>,
}

impl Default for So {
    fn default() -> Self {
        Self {
            v: PHIEN_BAN,
            ban: 0,
            ke: 1,
            la_so: Vec::new(),
            ghi_lich_su: false,
            lich_su: Vec::new(),
            nhac: None,
        }
    }
}

/// Một thay đổi do người dùng gửi.
#[derive(Debug, Deserialize)]
#[serde(tag = "viec", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Viec {
    /// Thêm một lá số.
    Luu {
        ten: String,
        nhap: Map<String, Value>,
    },
    /// Đổi tên gợi nhớ.
    DoiTen { id: u64, ten: String },
    /// Bỏ một lá số.
    Xoa { id: u64 },
    /// Vừa mở một mục.
    Xem { muc: String, la_so: Option<u64> },
    /// Bật hoặc tắt ghi lịch sử xem.
    GhiLichSu { bat: bool },
    /// Xóa lịch sử xem.
    XoaLichSu {},
    /// Ghi danh sách Nhắc ngày; `ban` là số bản máy đang có, 0 khi mới bật đồng bộ.
    Nhac { ban: i64, o: Vec<(String, String)> },
    /// Ngừng đồng bộ Nhắc ngày và bỏ danh sách khỏi sổ.
    BoNhac {},
    /// Xóa cả sổ.
    XoaHet {},
}

fn sai(thong_bao: impl Into<String>) -> Loi {
    ApiError::new(422, "INPUT_INVALID", thong_bao).into()
}

fn khong_thay() -> Loi {
    ApiError::new(404, "NOT_FOUND", "lá số này không còn trong sổ").into()
}

/// Tên gợi nhớ: bỏ khoảng trắng hai đầu, không có ký tự điều khiển.
fn doc_ten(ten: &str) -> Result<String, Loi> {
    let ten = ten.trim();
    if ten.is_empty() || ten.chars().count() > TEN_TOI_DA || ten.chars().any(char::is_control) {
        return Err(sai(format!("tên gợi nhớ cần từ 1 đến {TEN_TOI_DA} ký tự")));
    }
    Ok(ten.to_owned())
}

/// Người sinh ngày dương lịch `sinh` đã đủ tuổi để lưu lá số vào ngày `hom_nay` chưa.
pub(crate) fn du_tuoi(sinh: Ngay, hom_nay: Ngay) -> bool {
    let chua_toi = (hom_nay.thang, hom_nay.ngay) < (sinh.thang, sinh.ngay);
    hom_nay.nam - sinh.nam - i32::from(chua_toi) >= TUOI_LUU
}

/// Các ô đã đọc của một lá số.
#[derive(Debug)]
pub(crate) struct DaDoc {
    /// Ngày sinh dương lịch.
    pub(crate) sinh: Ngay,
    /// Dữ liệu cho Tử Vi; trống khi không rõ giờ sinh.
    pub(crate) co_gio: Option<Nhap>,
    chuan: Map<String, Value>,
}

/// Đọc các ô như biểu mẫu Lá số; `nam_xem` là năm xem của Tử Vi.
pub(crate) fn doc_o(nhap: &Map<String, Value>, nam_xem: i32) -> Result<DaDoc, Loi> {
    let f: Vec<(String, String)> = nhap
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_owned()))
        .collect();
    let (ngay_sinh, chuan, co_gio) = if NhapNgay::da_chon(&f) {
        let n = NhapNgay::doc(&f, nam_xem).map_err(sai)?;
        ((n.ngay(), n.am_lich(), n.nhuan()), n.luu(), None)
    } else {
        let n = Nhap::doc(&f, nam_xem).map_err(sai)?;
        ((n.ngay_sinh(), n.am_lich, n.nhuan), n.luu(), Some(n))
    };
    let ((nam, thang, ngay), am, nhuan) = ngay_sinh;
    let duong = if am {
        let (d, m, y) = lunar_to_solar_1900(LunarDate {
            year: i64::from(nam),
            month: i64::from(thang),
            day: i64::from(ngay),
            is_leap: nhuan,
        })
        .map_err(|e| sai(e.to_string()))?;
        Ngay {
            nam: i32::try_from(y).map_err(|_| Loi::NoiBo("OverflowError"))?,
            thang: u32::try_from(m).map_err(|_| Loi::NoiBo("OverflowError"))?,
            ngay: u32::try_from(d).map_err(|_| Loi::NoiBo("OverflowError"))?,
        }
    } else {
        Ngay { nam, thang, ngay }
    };
    Ok(DaDoc {
        sinh: duong,
        co_gio,
        chuan,
    })
}

/// Kiểm các ô, trả bản chuẩn để lưu.
fn doc_nhap(nhap: &Map<String, Value>, hom_nay: Ngay) -> Result<Map<String, Value>, Loi> {
    let d = doc_o(nhap, hom_nay.nam)?;
    if !du_tuoi(d.sinh, hom_nay) {
        return Err(ApiError::new(
            422,
            "UNDER_AGE",
            format!("lá số của người dưới {TUOI_LUU} tuổi chỉ xem, không lưu vào sổ"),
        )
        .into());
    }
    Ok(d.chuan)
}

/// Kiểm các ô của biểu mẫu Nhắc ngày. Dòng đang gõ dở vẫn nhận, vì biểu mẫu tự lưu khi đang sửa.
fn doc_nhac(o: &[(String, String)]) -> Result<(), Loi> {
    let so = |v: &str| v.len() <= 2 && v.bytes().all(|b| b.is_ascii_digit());
    let ngay = |v: &str| v.is_empty() || khk_tri_thuc::van_khan::fromisoformat(v).is_some();
    let ten = |v: &str| v.chars().count() <= NHAC_TEN_TOI_DA && !v.chars().any(char::is_control);
    for (k, v) in o {
        let (dung, toi_da) = match k.as_str() {
            "mung1" | "ram" | "le" | "som" | "bai" => (v == "1", 1),
            "nhac" => (matches!(v.as_str(), "toi" | "sang" | "ca-hai"), 1),
            "nam" => (!v.is_empty() && so(v), 1),
            "gten" | "nten" => (ten(v), NHAC_DONG_TOI_DA),
            "gd" | "gm" => (so(v), NHAC_DONG_TOI_DA),
            "nngay" => (ngay(v), NHAC_DONG_TOI_DA),
            _ => (false, 0),
        };
        if !dung || o.iter().filter(|(k2, _)| k2 == k).count() > toi_da {
            return Err(sai("danh sách Nhắc ngày không đúng dạng"));
        }
    }
    Ok(())
}

impl So {
    /// Các lá số: mã, tên gợi nhớ, các ô của biểu mẫu.
    pub(crate) fn cac_la_so(&self) -> impl Iterator<Item = (u64, &str, &Map<String, Value>)> {
        self.la_so.iter().map(|l| (l.id, l.ten.as_str(), &l.nhap))
    }

    /// Các ô của biểu mẫu Nhắc ngày; trống khi chưa bật đồng bộ.
    pub(crate) fn o_nhac(&self) -> Option<&Vec<(String, String)>> {
        self.nhac.as_ref().map(|n| &n.o)
    }

    /// Ghi một lần xem. Mở lại đúng mục vừa xem thì chỉ đổi giờ; mở mục Lá số rồi chọn một lá số thì là
    /// một lần xem.
    fn xem(&mut self, muc: String, la_so: Option<u64>, us: i64) -> Result<(), Loi> {
        if !Man::TAT_CA.iter().any(|m| m.ma() == muc) {
            return Err(sai("không có mục này"));
        }
        if !self.ghi_lich_su {
            return Ok(());
        }
        let la_so = la_so.filter(|id| self.la_so.iter().any(|l| l.id == *id));
        if self
            .lich_su
            .first()
            .is_some_and(|x| x.muc == muc && (x.la_so.is_none() || x.la_so == la_so))
        {
            self.lich_su.remove(0);
        }
        let luc = us.div_euclid(1000);
        self.lich_su.insert(0, LanXem { muc, la_so, luc });
        self.lich_su.truncate(LICH_SU_TOI_DA);
        Ok(())
    }

    fn ghi_nhac(&mut self, ban: i64, o: Vec<(String, String)>, us: i64) -> Result<(), Loi> {
        doc_nhac(&o)?;
        let cu = self.nhac.as_ref().map_or(0, |n| n.ban);
        if ban != cu {
            return Err(ApiError::new(409, "STALE", "danh sách đã đổi trên máy khác").into());
        }
        if self.nhac.as_ref().is_none_or(|n| n.o != o) {
            // Số bản lấy theo giờ nên không trùng bản cũ, kể cả sau khi xóa hết rồi bật lại.
            let ban = us.max(cu + 1);
            self.nhac = Some(Nhac { ban, o });
        }
        Ok(())
    }

    /// `us`: micro giây từ 01/01/1970 UTC.
    fn lam(&mut self, viec: Viec, us: i64) -> Result<(), Loi> {
        match viec {
            Viec::Luu { ten, nhap } => {
                let ten = doc_ten(&ten)?;
                let nhap = doc_nhap(&nhap, ngay_luc(us))?;
                if self.la_so.iter().any(|l| l.ten == ten && l.nhap == nhap) {
                    return Ok(());
                }
                if self.la_so.len() >= LA_SO_TOI_DA {
                    return Err(ApiError::new(
                        409,
                        "FULL",
                        format!("sổ đã đủ {LA_SO_TOI_DA} lá số, xóa bớt rồi lưu lại"),
                    )
                    .into());
                }
                self.la_so.push(LaSo {
                    id: self.ke,
                    ten,
                    nhap,
                });
                self.ke += 1;
            }
            Viec::DoiTen { id, ten } => {
                let ten = doc_ten(&ten)?;
                self.la_so
                    .iter_mut()
                    .find(|l| l.id == id)
                    .ok_or_else(khong_thay)?
                    .ten = ten;
            }
            Viec::Xoa { id } => {
                let i = self
                    .la_so
                    .iter()
                    .position(|l| l.id == id)
                    .ok_or_else(khong_thay)?;
                self.la_so.remove(i);
                for x in &mut self.lich_su {
                    x.la_so = x.la_so.filter(|l| *l != id);
                }
            }
            Viec::Xem { muc, la_so } => self.xem(muc, la_so, us)?,
            Viec::GhiLichSu { bat } => self.ghi_lich_su = bat,
            Viec::XoaLichSu {} => self.lich_su.clear(),
            Viec::Nhac { ban, o } => self.ghi_nhac(ban, o, us)?,
            Viec::BoNhac {} => self.nhac = None,
            Viec::XoaHet {} => *self = Self::default(),
        }
        Ok(())
    }
}

/// Nơi giữ sổ của mọi người.
#[derive(Debug)]
pub(crate) struct KhoSo {
    goc: PathBuf,
    /// Một lần ghi hoặc sao lưu một lúc: tệp nhỏ, ít người.
    khoa: Mutex<()>,
}

fn loi_dia(viec: &'static str) -> impl Fn(io::Error) -> Loi {
    move |e| {
        // Chỉ ghi loại lỗi: không có nội dung sổ, không có tên tệp của ai.
        eprintln!("sổ: {viec}: {}", e.kind());
        Loi::NoiBo("OSError")
    }
}

fn thu_muc(p: &Path) -> io::Result<()> {
    let mut b = fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(p)
}

fn ghi_tep(p: &Path, than: &[u8]) -> io::Result<()> {
    let tam = p.with_extension("tam");
    let mut o = fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut t = o.open(&tam)?;
    t.write_all(than)?;
    t.sync_all()?;
    drop(t);
    fs::rename(&tam, p)?;
    dong_bo(p.parent())
}

/// Ghi việc đổi tên, xóa tệp trong thư mục xuống đĩa.
fn dong_bo(p: Option<&Path>) -> io::Result<()> {
    #[cfg(unix)]
    if let Some(p) = p {
        fs::File::open(p)?.sync_all()?;
    }
    Ok(())
}

impl KhoSo {
    /// Mở kho ở thư mục `goc`; thử tạo thư mục để báo lỗi ngay lúc khởi động.
    pub(crate) fn mo(goc: PathBuf) -> io::Result<Self> {
        thu_muc(&goc.join("so"))?;
        thu_muc(&goc.join("sao-luu"))?;
        Ok(Self {
            goc,
            khoa: Mutex::new(()),
        })
    }

    fn giu(&self) -> MutexGuard<'_, ()> {
        self.khoa.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tep(&self, sub: &str) -> PathBuf {
        let mut ten = String::with_capacity(69);
        for b in Sha256::digest(sub.as_bytes()) {
            let _ = write!(ten, "{b:02x}");
        }
        ten.push_str(".json");
        self.goc.join("so").join(ten)
    }

    fn doc_tep(p: &Path) -> Result<So, Loi> {
        let t = match fs::File::open(p) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(So::default()),
            Err(e) => return Err(loi_dia("không mở được tệp")(e)),
        };
        let mut than = Vec::new();
        t.take(TEP_TOI_DA)
            .read_to_end(&mut than)
            .map_err(loi_dia("không đọc được tệp"))?;
        let so: So = serde_json::from_slice(&than).map_err(|_| Loi::NoiBo("SoHong"))?;
        if so.v == PHIEN_BAN {
            Ok(so)
        } else {
            Err(Loi::NoiBo("SoPhienBan"))
        }
    }

    /// Sổ của một người; chưa lưu gì thì là sổ trống.
    pub(crate) fn doc(&self, sub: &str) -> Result<So, Loi> {
        Self::doc_tep(&self.tep(sub))
    }

    /// Làm một thay đổi rồi trả sổ sau khi đã ghi xong.
    pub(crate) fn lam(&self, sub: &str, viec: Viec, us: i64) -> Result<So, Loi> {
        let _giu = self.giu();
        let p = self.tep(sub);
        if matches!(viec, Viec::XoaHet {}) {
            // Không đọc trước: sổ hỏng vẫn xóa được.
            return match fs::remove_file(&p) {
                Ok(()) => dong_bo(p.parent())
                    .map(|()| So::default())
                    .map_err(loi_dia("không xóa được tệp")),
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(So::default()),
                Err(e) => Err(loi_dia("không xóa được tệp")(e)),
            };
        }
        let mut so = Self::doc_tep(&p)?;
        let cu = so.clone();
        so.lam(viec, us)?;
        if so != cu {
            so.ban += 1;
            let than = serde_json::to_vec(&so).map_err(|_| Loi::NoiBo("ValueError"))?;
            ghi_tep(&p, &than).map_err(loi_dia("không ghi được tệp"))?;
        }
        Ok(so)
    }

    /// Chép mọi sổ vào `sao-luu/<ngày>` nếu ngày này chưa có bản sao, rồi bỏ bản cũ quá bảy bản.
    pub(crate) fn sao_luu(&self, hom_nay: Ngay) -> io::Result<()> {
        let _giu = self.giu();
        let kho = self.goc.join("sao-luu");
        let ten = format!(
            "{:04}-{:02}-{:02}",
            hom_nay.nam, hom_nay.thang, hom_nay.ngay
        );
        let dich = kho.join(&ten);
        if !dich.exists() {
            // Chép vào thư mục tạm rồi mới đổi tên: có thư mục mang tên ngày là bản sao đủ.
            let tam = kho.join("dang-chep");
            if tam.exists() {
                fs::remove_dir_all(&tam)?;
            }
            thu_muc(&tam)?;
            for t in fs::read_dir(self.goc.join("so"))? {
                let t = t?;
                if t.path().extension().is_some_and(|d| d == "json") {
                    fs::copy(t.path(), tam.join(t.file_name()))?;
                }
            }
            fs::rename(&tam, &dich)?;
        }
        let mut ban: Vec<String> = fs::read_dir(&kho)?
            .filter_map(|t| t.ok()?.file_name().into_string().ok())
            .filter(|t| t.len() == 10 && t.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
            .collect();
        ban.sort_unstable();
        for cu in ban.iter().rev().skip(SO_BAN_SAO) {
            fs::remove_dir_all(kho.join(cu))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HOM_NAY: Ngay = Ngay {
        nam: 2026,
        thang: 12,
        ngay: 30,
    };

    /// 12:00 ngày `HOM_NAY`, giờ Việt Nam.
    const LUC: i64 = 1_798_606_800_000_000;

    struct ThuMuc(PathBuf);

    impl ThuMuc {
        fn moi(ten: &str) -> Self {
            let p = std::env::temp_dir().join(format!("khk-so-{}-{ten}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            Self(p)
        }

        fn kho(&self) -> KhoSo {
            KhoSo::mo(self.0.clone()).unwrap()
        }
    }

    impl Drop for ThuMuc {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn luu(ten: &str, y: &str) -> Viec {
        serde_json::from_value(json!({"viec": "luu", "ten": ten, "nhap":
            {"cal": "solar", "d": "21", "m": "4", "y": y, "t": "14:00", "g": "nam"}}))
        .unwrap()
    }

    fn ma_loi(r: Result<So, Loi>) -> u16 {
        match r {
            Err(Loi::Api(e)) => e.status,
            khac => panic!("{khac:?}"),
        }
    }

    #[test]
    fn luu_doi_ten_xoa_rieng_tung_nguoi() {
        let tm = ThuMuc::moi("rieng");
        let k = tm.kho();
        let a = k.lam("a", luu(" Mẹ ", "1960"), LUC).unwrap();
        assert_eq!((a.ban, a.la_so[0].ten.as_str()), (1, "Mẹ"));
        // Bấm Lưu hai lần: vẫn một lá số.
        assert_eq!(k.lam("a", luu("Mẹ", "1960"), LUC).unwrap(), a);
        assert_eq!(k.doc("b").unwrap(), So::default());
        assert_eq!(ma_loi(k.lam("b", Viec::Xoa { id: 1 }, LUC)), 404);
        let ten = "Mẹ yêu".to_owned();
        k.lam("a", Viec::DoiTen { id: 1, ten }, LUC).unwrap();
        // Mở lại từ đĩa.
        assert_eq!(tm.kho().doc("a").unwrap().la_so[0].ten, "Mẹ yêu");
        k.lam("a", Viec::Xoa { id: 1 }, LUC).unwrap();
        let sau = k.lam("a", luu("Ba", "1958"), LUC).unwrap();
        assert_eq!(sau.la_so[0].id, 2, "không dùng lại mã đã xóa");
        k.lam("a", Viec::XoaHet {}, LUC).unwrap();
        assert!(!k.tep("a").exists());
    }

    #[test]
    fn tep_chi_chu_dich_vu_doc_va_khong_lo_ma_tai_khoan() {
        let tm = ThuMuc::moi("quyen");
        let k = tm.kho();
        k.lam("tai-khoan-a", luu("Mẹ", "1960"), LUC).unwrap();
        let p = k.tep("tai-khoan-a");
        assert!(!p.to_string_lossy().contains("tai-khoan-a"));
        assert!(!fs::read_to_string(&p).unwrap().contains("tai-khoan-a"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(
                fs::metadata(&p).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }

    #[test]
    fn duoi_muoi_sau_tuoi_khong_luu() {
        let ngay = |nam, thang, ngay| Ngay { nam, thang, ngay };
        assert!(du_tuoi(ngay(2010, 12, 30), HOM_NAY));
        assert!(!du_tuoi(ngay(2010, 12, 31), HOM_NAY));
        assert!(!du_tuoi(ngay(2030, 1, 1), HOM_NAY));
        let tm = ThuMuc::moi("tuoi");
        let k = tm.kho();
        assert_eq!(ma_loi(k.lam("a", luu("Bé", "2015"), LUC)), 422);
        // Âm lịch: 26/11 Canh Dần là 31/12/2010, còn một ngày mới đủ 16 tuổi.
        let am = |d: &str| -> Viec {
            serde_json::from_value(json!({"viec": "luu", "ten": "Bé", "nhap":
                {"cal": "lunar", "d": d, "m": "11", "y": "2010", "kg": "1", "g": "nữ"}}))
            .unwrap()
        };
        assert_eq!(ma_loi(k.lam("a", am("26"), LUC)), 422);
        assert_eq!(k.lam("a", am("25"), LUC).unwrap().la_so.len(), 1);
    }

    #[test]
    fn kiem_dau_vao_va_gioi_han() {
        let tm = ThuMuc::moi("gioi-han");
        let k = tm.kho();
        for ten in ["", "  ", "a\nb", &"x".repeat(41)] {
            assert_eq!(ma_loi(k.lam("a", luu(ten, "1960"), LUC)), 422, "{ten:?}");
        }
        assert_eq!(ma_loi(k.lam("a", luu("Mẹ", "60"), LUC)), 422);
        for i in 0..LA_SO_TOI_DA {
            k.lam("a", luu(&format!("n{i}"), "1960"), LUC).unwrap();
        }
        assert_eq!(ma_loi(k.lam("a", luu("thêm", "1960"), LUC)), 409);
    }

    #[test]
    fn tep_hong_khong_bi_ghi_de() {
        let tm = ThuMuc::moi("hong");
        let k = tm.kho();
        fs::write(k.tep("a"), b"{hong").unwrap();
        assert!(matches!(k.doc("a"), Err(Loi::NoiBo("SoHong"))));
        assert!(k.lam("a", luu("Mẹ", "1960"), LUC).is_err());
        assert_eq!(fs::read(k.tep("a")).unwrap(), b"{hong");
        assert!(k.lam("a", Viec::XoaHet {}, LUC).is_ok());
    }

    fn viec(v: Value) -> Viec {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn so_ghi_truoc_khi_co_lich_su_van_doc_duoc() {
        let tm = ThuMuc::moi("cu");
        let k = tm.kho();
        fs::write(k.tep("a"), br#"{"v":1,"ban":3,"ke":2,"la_so":[]}"#).unwrap();
        let so = k.doc("a").unwrap();
        assert!(!so.ghi_lich_su && so.lich_su.is_empty() && so.nhac.is_none());
    }

    #[test]
    fn lich_su_gom_lan_xem_lien_nhau_va_tat_duoc() {
        let tm = ThuMuc::moi("lich-su");
        let k = tm.kho();
        let xem = |muc: &str, la_so: Option<u64>, phut: i64| {
            let v = viec(json!({"viec": "xem", "muc": muc, "la_so": la_so}));
            k.lam("a", v, LUC + phut * 60_000_000)
        };
        let muc = |so: &So| -> Vec<(String, Option<u64>)> {
            so.lich_su
                .iter()
                .map(|x| (x.muc.clone(), x.la_so))
                .collect()
        };
        k.lam("a", luu("Mẹ", "1960"), LUC).unwrap();
        // Chưa bật thì không ghi.
        assert_eq!(xem("la-so", None, 0).unwrap().lich_su, []);
        k.lam("a", Viec::GhiLichSu { bat: true }, LUC).unwrap();
        xem("la-so", None, 0).unwrap();
        xem("la-so", Some(1), 1).unwrap();
        xem("lich", None, 2).unwrap();
        let so = xem("lich", None, 3).unwrap();
        let mong = [("lich".to_owned(), None), ("la-so".to_owned(), Some(1))];
        assert_eq!(muc(&so), mong);
        assert_eq!(so.lich_su[0].luc, LUC / 1000 + 180_000);
        // Mã lá số lạ thì bỏ; mục lạ thì từ chối.
        assert_eq!(xem("la-so", Some(9), 4).unwrap().lich_su[0].la_so, None);
        assert_eq!(ma_loi(xem("<b>", None, 4)), 422);
        // Xóa lá số thì lịch sử không trỏ tới nó nữa.
        let so = k.lam("a", Viec::Xoa { id: 1 }, LUC).unwrap();
        assert!(so.lich_su.iter().all(|x| x.la_so.is_none()));
        for i in 0..LICH_SU_TOI_DA {
            let m = if i % 2 == 0 { "lich" } else { "hoi" };
            xem(m, None, 5).unwrap();
        }
        assert_eq!(k.doc("a").unwrap().lich_su.len(), LICH_SU_TOI_DA);
        assert_eq!(k.lam("a", Viec::XoaLichSu {}, LUC).unwrap().lich_su, []);
        // Xóa hết thì trở về tắt; tắt tay cũng thôi ghi.
        k.lam("a", Viec::XoaHet {}, LUC).unwrap();
        assert_eq!(xem("lich", None, 6).unwrap().lich_su, []);
        k.lam("a", Viec::GhiLichSu { bat: true }, LUC).unwrap();
        k.lam("a", Viec::GhiLichSu { bat: false }, LUC).unwrap();
        assert_eq!(xem("lich", None, 6).unwrap().lich_su, []);
    }

    #[test]
    fn nhac_ngay_khong_de_may_cu_ghi_de() {
        let tm = ThuMuc::moi("nhac");
        let k = tm.kho();
        let nhac = |ban: i64, ten: &str| {
            let o = json!([
                ["ram", "1"],
                ["gten", ten],
                ["gd", "8"],
                ["gm", ""],
                ["nhac", "toi"]
            ]);
            k.lam("a", viec(json!({"viec": "nhac", "ban": ban, "o": o})), LUC)
        };
        let ban = |so: &So| so.nhac.as_ref().unwrap().ban;
        let dau = ban(&nhac(0, "ông nội").unwrap());
        // Gửi lại đúng nội dung cũ: số bản giữ nguyên.
        assert_eq!(ban(&nhac(dau, "ông nội").unwrap()), dau);
        let sau = ban(&nhac(dau, "bà nội").unwrap());
        assert!(sau > dau);
        assert_eq!(ma_loi(nhac(dau, "ông ngoại")), 409);
        assert_eq!(ma_loi(nhac(0, "ông ngoại")), 409);
        assert_eq!(k.doc("a").unwrap().nhac.unwrap().o[1].1, "bà nội");
        assert!(k.lam("a", Viec::BoNhac {}, LUC).unwrap().nhac.is_none());
        assert_eq!(ma_loi(nhac(sau, "bà nội")), 409);

        let qua_dong = vec![json!(["gten", "x"]); NHAC_DONG_TOI_DA + 1];
        for o in [
            json!([["ma", "123456"]]),
            json!([["gd", "123"]]),
            json!([["nngay", "2027-02-30"]]),
            json!([["ram", "1"], ["ram", "1"]]),
            json!([["gten", "x".repeat(61)]]),
            json!(qua_dong),
        ] {
            let v = viec(json!({"viec": "nhac", "ban": 0, "o": o}));
            assert_eq!(ma_loi(k.lam("a", v, LUC)), 422, "{o}");
        }
    }

    #[test]
    fn sao_luu_giu_bay_ban() {
        let tm = ThuMuc::moi("sao-luu");
        let k = tm.kho();
        k.lam("a", luu("Mẹ", "1960"), LUC).unwrap();
        for i in 0..10 {
            k.sao_luu(HOM_NAY.cong(i)).unwrap();
        }
        // Chạy lại trong ngày thì không chép lần nữa.
        k.lam("a", Viec::XoaHet {}, LUC).unwrap();
        k.sao_luu(HOM_NAY.cong(9)).unwrap();
        let kho = tm.0.join("sao-luu");
        let mut ban: Vec<_> = fs::read_dir(&kho)
            .unwrap()
            .map(|t| t.unwrap().file_name().into_string().unwrap())
            .collect();
        ban.sort();
        assert_eq!((ban.len(), ban[0].as_str()), (7, "2027-01-02"));
        assert_eq!(fs::read_dir(kho.join(&ban[6])).unwrap().count(), 1);
    }
}
