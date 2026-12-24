//! Bảy trang tra cứu của giao diện mới: Từ điển, Hỏi một việc, Mộng và điềm, Khuôn mặt, Khoa học (đoạn
//! của phần Thử mù ở `khoa_hoc.rs`), Công cụ khác, Về `QMystic`.
//!
//! - `GET` dựng trang (không có dữ liệu cá nhân): Từ điển và Về `QMystic` tĩnh; Hỏi một việc và Công cụ
//!   khác dựng biểu mẫu từ bảng môn của `GET /api/mon`.
//! - `POST /phan/{mai-hoa,luc-hao,luc-nham,tam-thuc,lich,the-co-thu}`: đổi các ô biểu mẫu thành đúng thân
//!   yêu cầu của `POST /api/<môn>` (như `collect()` của `app-main.js`), tính bằng cùng hàm
//!   `api::run_mon` rồi dựng kết quả bằng `khk-giao-dien`.

use khk_giao_dien::bieu_mau::{loi_than_thien, viet_hoa};
use khk_giao_dien::bo_ma_may;
use khk_giao_dien::cong_cu::{self, DauVao};
use khk_giao_dien::mong_diem::{self, CauKhac, DiemMong, MucMong};
use khk_giao_dien::{BoiCanh, Man, hoi, khuon_mat, que, tam_thuc, tieu_luc_nham, tu_dien, ve};
use khk_lich::thoi_gian::{Moc, Ngay};
use khk_lich::{LateZiRule, am_lich};
use khk_tam_thuc::luc_nham::Buoi;
use khk_tam_thuc::luc_nham_hoan_canh::GioiTinh;
use khk_tri_thuc::tap_chiem::{self, DoiChieu};
use serde_json::{Map, Value};

use super::{BieuMau, Doan, Phan, YeuCau};
use crate::api::{self, ApiError, Loi};
use crate::ghep::luc_hao;
use crate::ghep::luc_nham::{self, CauHoi, NOI};

/// Độ dài tối đa của việc đang hỏi (ký tự).
const VIEC_TOI_DA: usize = 200;
/// Độ dài tối đa của thứ tìm trong sách giải mộng (ký tự).
const MONG_TOI_DA: usize = 60;

/// Các đoạn của bốn trang tra cứu.
pub(super) const PHAN_TRA_CUU: &[Phan] = &[
    Phan {
        ten: "mai-hoa",
        man: Man::Hoi,
        tinh: |f, bc, n| phan_mai_hoa(f, bc, n).map(Doan::ok),
    },
    Phan {
        ten: "luc-hao",
        man: Man::Hoi,
        tinh: |f, bc, n| phan_luc_hao(f, bc, n).map(Doan::ok),
    },
    Phan {
        ten: "que-mau",
        man: Man::Hoi,
        tinh: |f, _, _| phan_que_mau(f).map(Doan::ok),
    },
    Phan {
        ten: "luc-nham",
        man: Man::Hoi,
        tinh: |f, bc, n| phan_luc_nham(f, bc, n).map(Doan::ok),
    },
    Phan {
        ten: "bam-nhanh",
        man: Man::Hoi,
        tinh: |f, _, _| phan_bam_nhanh(f).map(Doan::ok),
    },
    Phan {
        ten: "giai-mong",
        man: Man::MongDiem,
        tinh: |f, _, _| phan_giai_mong(f).map(Doan::ok),
    },
    Phan {
        ten: "diem-la",
        man: Man::MongDiem,
        tinh: |f, _, _| phan_diem_la(f).map(Doan::ok),
    },
    Phan {
        ten: "tam-thuc",
        man: Man::CongCu,
        tinh: |f, bc, n| phan_tam_thuc(f, bc, n).map(Doan::ok),
    },
    Phan {
        ten: "lich",
        man: Man::CongCu,
        tinh: |f, bc, n| phan_lich(f, bc, n).map(Doan::ok),
    },
    Phan {
        ten: "the-co-thu",
        man: Man::CongCu,
        tinh: |f, bc, n| phan_the_co_thu(f, bc, n).map(Doan::ok),
    },
];

/// Giá trị đã cắt khoảng trắng của một ô (rỗng khi không có).
fn o<'a>(f: &'a BieuMau, ten: &str) -> &'a str {
    f.iter()
        .find(|(k, _)| k == ten)
        .map_or("", |(_, v)| v.trim())
}

fn sai(thong_bao: &str) -> Loi {
    ApiError::new(422, "INPUT_INVALID", thong_bao).into()
}

/// Ngày giờ của `datetime-local` (`2026-11-22T09:30`) về dạng của API (`2026-11-22 09:30`).
fn gio(s: &str) -> String {
    s.replacen('T', " ", 1)
}

/// Số của một ô (số nguyên nếu viết là số nguyên).
fn so(s: &str, nhan: &str) -> Result<Value, Loi> {
    if let Ok(i) = s.parse::<i64>() {
        return Ok(Value::from(i));
    }
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .map(Value::from)
        .ok_or_else(|| sai(&format!("{nhan} phải là một số")))
}

fn dat(m: &mut Map<String, Value>, ten: &str, gt: &str) {
    if !gt.is_empty() {
        m.insert(ten.to_owned(), Value::from(gt));
    }
}

fn dat_so(m: &mut Map<String, Value>, f: &BieuMau, ten: &str, nhan: &str) -> Result<(), Loi> {
    let v = o(f, ten);
    if !v.is_empty() {
        m.insert(ten.to_owned(), so(v, nhan)?);
    }
    Ok(())
}

fn tach_so(s: &str) -> Vec<&str> {
    s.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|x| !x.is_empty())
        .collect()
}

/// Chạy một môn, lấy kết quả `ok`; lỗi của môn thành lời thường (như `showError` của bản cũ).
fn chay(key: &str, payload: &Value, dinh_dang: &str) -> Result<Map<String, Value>, Loi> {
    let kq = api::run_mon(key, payload, dinh_dang, None)?;
    if api::dung_py(kq.get("ok")) {
        return Ok(kq);
    }
    let e = kq.get("error").cloned().unwrap_or(Value::Null);
    let ma = e
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or("INPUT_INVALID");
    let tb = e
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("lỗi không rõ");
    let mut chu = format!("Chưa tính được. {}", viet_hoa(&loi_than_thien(ma, tb)));
    for q in kq
        .get("ask_user")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        chu.push(' ');
        chu.push_str(&bo_ma_may(q));
    }
    Err(ApiError::new(422, ma, chu).into())
}

fn phan_mai_hoa(f: &BieuMau, _: &BoiCanh<'_>, _: Ngay) -> Result<String, Loi> {
    let mut m = Map::new();
    dat(&mut m, "question", o(f, "question"));
    dat(&mut m, "method", o(f, "method"));
    dat(&mut m, "cast_time", &gio(o(f, "cast_time")));
    let so_dem = tach_so(o(f, "numbers"));
    if !so_dem.is_empty() {
        let v: Result<Vec<Value>, Loi> = so_dem.iter().map(|x| so(x, "Số đếm")).collect();
        m.insert("numbers".to_owned(), Value::Array(v?));
    }
    dat_so(&mut m, f, "utc_offset", "Múi giờ")?;
    let dau_vao = Value::Object(m);
    let r = Value::Object(chay("mai-hoa", &dau_vao, "json")?);
    let chu = chay("mai-hoa", &dau_vao, "text")?;
    Ok(que::mai_hoa(
        &r,
        chu.get("text").and_then(Value::as_str).unwrap_or_default(),
        &dau_vao.to_string(),
    ))
}

fn phan_luc_hao(f: &BieuMau, _: &BoiCanh<'_>, _: Ngay) -> Result<String, Loi> {
    let mut m = Map::new();
    dat(&mut m, "question", o(f, "question"));
    dat(&mut m, "cast_time", &gio(o(f, "cast_time")));
    let hao = tach_so(o(f, "lines"));
    if !hao.is_empty() {
        let v = hao
            .iter()
            .map(|x| match x.parse::<i64>() {
                Ok(i) if x.len() == 1 => Value::from(i),
                _ => Value::from(*x),
            })
            .collect();
        m.insert("lines".to_owned(), Value::Array(v));
    }
    dat(&mut m, "useful", o(f, "useful"));
    dat_so(&mut m, f, "utc_offset", "Múi giờ")?;
    let dau_vao = Value::Object(m);
    let r = Value::Object(chay("luc-hao", &dau_vao, "json")?);
    let chu = chay("luc-hao", &dau_vao, "text")?;
    Ok(que::luc_hao(
        &r,
        &que::LucHaoSau {
            xet: &luc_hao::sau(&r),
            mau: None,
        },
        chu.get("text").and_then(Value::as_str).unwrap_or_default(),
    ))
}

/// Một quẻ trong sách: an bằng cùng phép tính, kèm lời đoán và kết quả sách ghi.
fn phan_que_mau(f: &BieuMau) -> Result<String, Loi> {
    let m = luc_hao::mau(o(f, "mau")).ok_or_else(|| sai("Chọn một quẻ trong danh sách"))?;
    let dau_vao = luc_hao::dau_vao_mau(m).ok_or(Loi::NoiBo("que_mau"))?;
    let mut r = chay("luc-hao", &dau_vao, "json")?;
    // Ghi chú nguồn viết cho người tự gieo ("người gieo tự khai"), không hợp với quẻ chép từ sách.
    r.remove("warnings");
    let r = Value::Object(r);
    Ok(que::luc_hao(
        &r,
        &que::LucHaoSau {
            xet: &luc_hao::sau(&r),
            mau: Some(&luc_hao::mau_de_hien(m)),
        },
        "",
    ))
}

fn phan_tam_thuc(f: &BieuMau, _: &BoiCanh<'_>, _: Ngay) -> Result<String, Loi> {
    let mut m = Map::new();
    let he = o(f, "system");
    dat(&mut m, "system", he);
    if he == "taiyi" {
        dat_so(&mut m, f, "year", "Năm")?;
    } else {
        dat(&mut m, "time", &gio(o(f, "time")));
    }
    dat_so(&mut m, f, "utc_offset", "Múi giờ")?;
    let r = Value::Object(chay("tam-thuc", &Value::Object(m), "json")?);
    Ok(tam_thuc::tam_thuc(&r))
}

/// `2026-12-22T08:30` (hoặc có giây) của ô `datetime-local`.
fn doc_luc(s: &str) -> Option<Moc> {
    let (ngay, gio) = s.split_once(['T', ' '])?;
    let mut n = ngay.splitn(3, '-').map(str::parse::<u32>);
    let (nam, thang, ngay) = (n.next()?.ok()?, n.next()?.ok()?, n.next()?.ok()?);
    let mut g = gio.split(':').map(str::parse::<u32>);
    let (gio, phut) = (g.next()?.ok()?, g.next()?.ok()?);
    Moc::tu_ngay_gio(i32::try_from(nam).ok()?, thang, ngay, gio, phut, 0)
}

fn phan_luc_nham(f: &BieuMau, _: &BoiCanh<'_>, _: Ngay) -> Result<String, Loi> {
    let viec = o(f, "question");
    if viec.is_empty() {
        return Err(sai("Gõ việc muốn xem trước khi tính"));
    }
    let nam_sinh = match o(f, "nam_sinh") {
        "" => None,
        s => Some(
            s.parse::<i64>()
                .ok()
                .filter(|n| (1900..=2100).contains(n))
                .ok_or_else(|| sai("Năm sinh gõ đủ 4 số, từ 1900 đến 2100"))?,
        ),
    };
    let ma_noi = o(f, "noi");
    let r = luc_nham::build(&CauHoi {
        viec: viec.chars().take(VIEC_TOI_DA).collect(),
        luc: doc_luc(o(f, "cast_time")).ok_or_else(|| sai("Chọn đủ ngày và giờ hỏi"))?,
        noi: NOI.into_iter().find(|n| n.ma == ma_noi).unwrap_or(NOI[0]),
        buoi: match o(f, "buoi") {
            "ngay" => Some(Buoi::Ngay),
            "dem" => Some(Buoi::Dem),
            _ => None,
        },
        gio_ty: LateZiRule::parse(o(f, "gio_ty")).unwrap_or(LateZiRule::NextDay),
        nam_sinh,
        gioi: match o(f, "gioi_tinh") {
            "nam" => Some(GioiTinh::Nam),
            "nu" => Some(GioiTinh::Nu),
            _ => None,
        },
    })?;
    Ok(khk_giao_dien::luc_nham::ket_qua(&r))
}

/// Tiểu Lục Nhâm: giờ Việt Nam đổi sang tháng, ngày âm lịch; từ 23 giờ tính ngày hôm sau.
fn phan_bam_nhanh(f: &BieuMau) -> Result<String, Loi> {
    let luc = doc_luc(o(f, "cast_time")).ok_or_else(|| sai("Chọn đủ ngày và giờ hỏi"))?;
    let sang_ngay = luc.gio() == 23;
    let n = if sang_ngay {
        luc.cong_micro(super::US_PER_HOUR).ngay()
    } else {
        luc.ngay()
    };
    let am = am_lich::solar_to_lunar(i64::from(n.ngay), i64::from(n.thang), i64::from(n.nam))
        .map_err(|_| sai("Lịch âm của trang chưa có năm này"))?;
    let gio = usize::try_from(luc.gio().div_ceil(2) % 12).unwrap_or_default();
    let so = |x: i64| usize::try_from(x).unwrap_or_default();
    let b = tap_chiem::bam(so(am.month), so(am.day), gio).ok_or(Loi::NoiBo("tieu_luc_nham"))?;
    let viec: String = o(f, "question").chars().take(VIEC_TOI_DA).collect();
    Ok(tieu_luc_nham::ket_qua(&tieu_luc_nham::KetQua {
        viec: &viec,
        am: (am.month, am.day),
        nhuan: am.is_leap,
        sang_ngay,
        gio,
        buoc: [b.thang, b.ngay, b.gio],
        cung: tap_chiem::sau_cung(),
        cach: tap_chiem::cach_bam(),
    }))
}

fn phan_giai_mong(f: &BieuMau) -> Result<String, Loi> {
    let (tieu_de, diem) = if let Ok(stt) = o(f, "muc").parse::<usize>() {
        let m = tap_chiem::cac_muc()
            .into_iter()
            .find(|m| m.stt == stt)
            .ok_or_else(|| sai("Sách không có mục này"))?;
        (m.vi.to_owned(), tap_chiem::theo_muc(stt))
    } else {
        let tu: String = o(f, "tu").chars().take(MONG_TOI_DA).collect();
        if tu.is_empty() {
            return Err(sai("Gõ thứ đã thấy trong mơ"));
        }
        let diem = tap_chiem::tim(&tu);
        (viet_hoa(&tu), diem)
    };
    let diem: Vec<DiemMong<'_>> = diem
        .iter()
        .map(|d| DiemMong {
            muc: d.muc,
            han: d.han,
            vi: d.vi,
            khac: d.doi_chieu.map(|k| match k {
                DoiChieu::ChepSai(han) => CauKhac { han, vi: None },
                DoiChieu::NoiNguoc { han, vi } => CauKhac { han, vi: Some(vi) },
            }),
        })
        .collect();
    Ok(mong_diem::ket_qua_mong(&tieu_de, &diem))
}

fn phan_diem_la(f: &BieuMau) -> Result<String, Loi> {
    let id = o(f, "loai");
    let loai = tap_chiem::loai_diem()
        .iter()
        .find(|l| l["id"] == id)
        .ok_or_else(|| sai("Chọn điều vừa gặp"))?;
    let gio = o(f, "gio")
        .parse::<usize>()
        .ok()
        .filter(|g| *g < 12)
        .ok_or_else(|| sai("Chọn giờ"))?;
    Ok(mong_diem::ket_qua_diem(loai, gio))
}

fn trang_mong_diem(bc: &BoiCanh<'_>, ten_phan: &str, ket_qua: Option<&str>) -> String {
    let muc: Vec<MucMong<'_>> = tap_chiem::cac_muc()
        .into_iter()
        .map(|m| MucMong {
            stt: m.stt,
            ten: m.vi,
            so: m.so,
        })
        .collect();
    let vao = mong_diem::DauVao {
        muc: &muc,
        loai: tap_chiem::loai_diem(),
    };
    mong_diem::trang(bc, &vao, ten_phan, ket_qua)
}

fn phan_lich(f: &BieuMau, _: &BoiCanh<'_>, _: Ngay) -> Result<String, Loi> {
    let mut m = Map::new();
    dat(&mut m, "action", o(f, "action"));
    dat(&mut m, "birth_time", &gio(o(f, "birth_time")));
    dat(&mut m, "sex", o(f, "sex"));
    dat_so(&mut m, f, "year", "Năm")?;
    dat(&mut m, "late_zi_rule", o(f, "late_zi_rule"));
    dat_so(&mut m, f, "utc_offset", "Múi giờ")?;
    let r = Value::Object(chay("lich", &Value::Object(m), "json")?);
    Ok(cong_cu::lich(&r))
}

fn phan_the_co_thu(f: &BieuMau, _: &BoiCanh<'_>, _: Ngay) -> Result<String, Loi> {
    let khoa = o(f, "key");
    if khoa.is_empty() {
        return Err(sai("chọn một khóa để tra"));
    }
    Ok(cong_cu::the_co_thu(&khk_tri_thuc::the_co_thu::tra(&[khoa])))
}

/// Công cụ mở sẵn của Công cụ khác theo tên đoạn vừa gửi.
fn tab_cu(ten_phan: &str) -> &str {
    match ten_phan {
        "tam-thuc" | "lich" | "the-co-thu" | "luc-hao" | "mai-hoa" | "luc-nham" | "bam-nhanh" => {
            ten_phan
        }
        _ => "luc-hao",
    }
}

impl YeuCau<'_> {
    /// Năm âm lịch hôm nay; ngoài phạm vi lịch thì lấy năm dương.
    fn nam_am(&self) -> i32 {
        let n = self.hom_nay();
        am_lich::solar_to_lunar(i64::from(n.ngay), i64::from(n.thang), i64::from(n.nam))
            .ok()
            .and_then(|a| i32::try_from(a.year).ok())
            .unwrap_or(n.nam)
    }

    /// Trang của Từ điển, Hỏi một việc, Công cụ khác, Về `QMystic` (`None` cho trang khác). `ten_phan` và
    /// `ket_qua` chỉ có khi biểu mẫu gửi thẳng không có JavaScript.
    pub(super) fn trang_tra_cuu(
        &self,
        man: Man,
        ten_phan: &str,
        ket_qua: Option<&str>,
    ) -> Option<String> {
        let bc = self.boi_canh();
        let mon = || -> Vec<Value> { api::MON.iter().map(api::Mon::public).collect() };
        Some(match man {
            Man::TuDien => tu_dien::trang(&bc),
            Man::Ve => ve::trang(&bc),
            Man::Hoi => hoi::trang(&bc, &mon(), tab_cu(ten_phan), ket_qua),
            Man::MongDiem => trang_mong_diem(&bc, ten_phan, ket_qua),
            Man::KhuonMat => {
                let d = khk_tri_thuc::khuon_mat();
                let ds = |k: &str| d[k].as_array().map_or(&[][..], Vec::as_slice);
                khuon_mat::trang(
                    &bc,
                    &khuon_mat::DauVao {
                        vung: ds("vung"),
                        cung: ds("cung"),
                        nam: self.nam_am(),
                    },
                )
            }
            Man::KhoaHoc => super::khoa_hoc::trang(&bc, ten_phan, ket_qua),
            Man::CongCu => {
                let khoa = khk_tri_thuc::the_co_thu::cac_khoa();
                let mon = mon();
                cong_cu::trang(
                    &bc,
                    &DauVao {
                        mon: &mon,
                        khoa_the: &khoa,
                    },
                    tab_cu(ten_phan),
                    ket_qua,
                )
            }
            _ => return None,
        })
    }
}
