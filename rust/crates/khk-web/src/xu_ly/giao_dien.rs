//! Giao diện mới (`KHK_GIAO_DIEN=moi`): trang dựng ở máy chủ bằng `khk-giao-dien`, tài sản băm tên ở
//! `/a/*`, đoạn HTML ở `POST /phan/<ten>`.
//!
//! - `GET /` và chín trang của [`Man::TAT_CA`] (`/la-so`, `/chon-ngay`, `/lich`...): trang HTML, `ETag` theo nội dung,
//!   `Cache-Control: no-cache`. Thẻ Hôm nay của Trang chủ tính như `GET /api/hom-nay` và `GET /api/lich-ngay`.
//! - `GET /a/<tên băm>`: tài sản nén sẵn (xem [`crate::tai_san`]).
//! - `POST /phan/<ten>`: thân `application/x-www-form-urlencoded`; đi qua cùng các lớp phòng vệ với
//!   `POST /api/*` (mã truy cập, giới hạn theo IP và trần chung, giới hạn thân, thời gian chờ, bộ đệm
//!   kết quả). Có header `X-KHK-Phan: 1` (biểu mẫu gửi bằng `fetch`) thì trả đoạn HTML; không có
//!   (biểu mẫu gửi thẳng, không JavaScript) thì trả cả trang của màn có đoạn đó ở chỗ kết quả.

mod ngay_lich;

use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::response::Response;
use khk_giao_dien::phan::{self as doan, LoaiLoi};
use khk_giao_dien::trang_chu::{self, TrangChu};
use khk_giao_dien::{BoiCanh, Man, man_cho};
use khk_lich::thoi_gian::{Moc, Ngay};
use serde_json::Value;

use super::{ASSET_CACHE, BoDem, GioiHanLoai, US_PER_HOUR, YeuCau, chan, log, unquote};
use crate::api::{ApiError, Loi};
use crate::ghep::{Chay, lich_ngay, xem_ngay};
use crate::tai_san::{self, BangTaiSan};
use crate::tinh;

mod tra_cuu;

const HTML_CTYPE: &str = "text/html; charset=utf-8";
const FORM_CTYPE: &str = "application/x-www-form-urlencoded";
/// Số ngày tính trước cho mục "Sắp tới" của Hôm nay.
const SAP_TOI_NGAY: i64 = 45;

/// Một biểu mẫu đã đọc: các cặp (tên, giá trị) theo thứ tự gửi.
pub(crate) type BieuMau = Vec<(String, String)>;

/// Một đoạn HTML trả cho `POST /phan/<ten>`.
#[derive(Debug)]
pub(crate) struct Phan {
    /// Tên trong đường dẫn.
    pub(crate) ten: &'static str,
    /// Màn chứa đoạn (trang trả về khi biểu mẫu gửi không có JavaScript).
    pub(crate) man: Man,
    /// Phép tính: biểu mẫu, bối cảnh dựng trang, ngày hiện tại (giờ Việt Nam) → đoạn HTML.
    pub(crate) tinh: fn(&BieuMau, &BoiCanh<'_>, Ngay) -> Result<String, Loi>,
}

mod la_so;
mod phong_thuy;

/// Các đoạn của giao diện mới. R4b–R4e thêm đoạn của màn mình vào đây.
const PHAN: &[Phan] = &[
    // R4b: Lá số.
    la_so::LA_SO,
    la_so::SO,
    // R4d: Phong thủy.
    Phan {
        ten: "phong-thuy",
        man: Man::PhongThuy,
        tinh: |f, bc, ngay| Ok(phong_thuy::tinh(f, bc, ngay)),
    },
    Phan {
        ten: "phong-thuy-thuoc",
        man: Man::PhongThuy,
        tinh: |f, bc, ngay| Ok(phong_thuy::tinh_thuoc(f, bc, ngay)),
    },
];

#[cfg(test)]
const PHAN_THU: &[Phan] = &[Phan {
    ten: "thu",
    man: Man::Hoi,
    tinh: |f, _, _| {
        let x = f
            .iter()
            .find(|(k, _)| k == "x")
            .map_or("", |(_, v)| v.as_str());
        if x == "loi" {
            return Err(ApiError::new(422, "THU", "lỗi <thử>").into());
        }
        let mut h = khk_giao_dien::Html::new();
        h.the_chu("p", &[("class", "thu")], x);
        Ok(h.xong())
    },
}];
#[cfg(not(test))]
const PHAN_THU: &[Phan] = &[];

fn tim_phan(ten: &str) -> Option<&'static Phan> {
    PHAN.iter()
        .chain(ngay_lich::PHAN)
        .chain(PHAN_THU)
        .chain(tra_cuu::PHAN_TRA_CUU)
        .find(|p| p.ten == ten)
}

/// Đọc thân `application/x-www-form-urlencoded`.
pub(crate) fn doc_bieu_mau(raw: &[u8]) -> BieuMau {
    let s = String::from_utf8_lossy(raw);
    s.split('&')
        .filter(|c| !c.is_empty())
        .map(|cap| {
            let (k, v) = cap.split_once('=').unwrap_or((cap, ""));
            (unquote(&k.replace('+', " ")), unquote(&v.replace('+', " ")))
        })
        .collect()
}

fn ngay_iso(s: &str) -> Option<Ngay> {
    let so = |a: usize, b: usize| s.get(a..b)?.parse::<u32>().ok();
    (s.len() == 10).then_some(())?;
    Some(Ngay {
        nam: i32::try_from(so(0, 4)?).ok()?,
        thang: so(5, 7)?,
        ngay: so(8, 10)?,
    })
}

/// Dữ liệu và HTML của màn Hôm nay cho canh giờ chứa `t` (giờ Việt Nam, đã bỏ giây).
fn dung_trang_chu(may: &super::May, t: Moc, goc: &str) -> Result<String, Loi> {
    let the = may.hom_nay.lay(t, Chay)?;
    let ngay = the["slot"]["date"]
        .as_str()
        .and_then(ngay_iso)
        .ok_or(Loi::NoiBo("KeyError"))?;
    // Ô Ngày và mục "Sắp tới" là phần thêm: tính lỗi (ngoài khoảng năm) thì màn vẫn hiện, bỏ ô đó.
    let lich = lich_ngay::lay(ngay, Chay, &may.ghep.lich_ngay, &may.ghep.lich_thang).ok();
    let chi: String = the["ganzhi"]["day"]["han"]
        .as_str()
        .and_then(|h| h.chars().nth(1))
        .map(String::from)
        .ok_or(Loi::NoiBo("KeyError"))?;
    let gio = xem_ngay::gio_trong_ngay(&chi);
    let sap_toi = khk_tri_thuc::van_khan::sap_toi(ngay, SAP_TOI_NGAY).unwrap_or_default();
    let bc = BoiCanh::new(goc, &BangTaiSan);
    Ok(trang_chu::trang(
        &bc,
        &TrangChu {
            the: &the,
            lich: lich
                .as_ref()
                .filter(|l| l.get("ok") == Some(&Value::Bool(true))),
            gio: &gio,
            sap_toi: &sap_toi,
        },
    ))
}

impl YeuCau<'_> {
    fn boi_canh(&self) -> BoiCanh<'static> {
        BoiCanh::new(&self.cfg().base_path, &BangTaiSan)
    }

    /// Trang HTML: `ETag` theo nội dung, `If-None-Match` khớp thì 304.
    fn gui_trang(&self, status: u16, html: String) -> (u16, Response) {
        let etag = tinh::etag_cua(html.as_bytes());
        let them = [
            ("cache-control", "no-cache".to_owned()),
            ("etag", etag.clone()),
        ];
        if status == 200 && tinh::etag_khop(self.header("if-none-match").as_deref(), &etag) {
            return (304, self.khong_doi(&them));
        }
        (
            status,
            self.gui(status, Bytes::from(html), HTML_CTYPE, &them),
        )
    }

    /// Đoạn HTML cho `fetch`: không giữ ở trình duyệt.
    fn gui_doan(&self, status: u16, html: String) -> (u16, Response) {
        (
            status,
            self.gui(
                status,
                Bytes::from(html),
                HTML_CTYPE,
                &[("cache-control", "no-store".to_owned())],
            ),
        )
    }

    /// `GET` ngoài `/api/*` khi `KHK_GIAO_DIEN=moi`; `duong_dan` đã bỏ tiền tố `KHK_BASE_PATH`.
    pub(super) async fn giao_dien_get(&self, duong_dan: &str) -> Result<(u16, Response), Loi> {
        let khong_co = || Loi::from(ApiError::new(404, "NOT_FOUND", "không có trang này"));
        if let Some(ten) = duong_dan.strip_prefix("/a/") {
            return self.tai_san(ten).ok_or_else(khong_co);
        }
        let man = Man::tu_duong_dan(duong_dan).ok_or_else(khong_co)?;
        let html = match man {
            Man::TrangChu => self.trang_chu().await?,
            Man::PhongThuy => phong_thuy::trang(&self.boi_canh(), self.hom_nay().nam, None)?,
            Man::ChonNgay | Man::Lich | Man::VanKhan => {
                let (ma, html) = self.trang_ngay_lich(man).await?;
                return Ok(self.gui_trang(ma, html));
            }
            m => self
                .trang_tra_cuu(m, "", None)
                .unwrap_or_else(|| self.trang_man(m, None)),
        };
        Ok(self.gui_trang(200, html))
    }

    /// Trang của một màn (trừ Trang chủ); `ket_qua` là đoạn chèn vào chỗ kết quả (biểu mẫu gửi không có
    /// JavaScript).
    fn trang_man(&self, man: Man, ket_qua: Option<&str>) -> String {
        let bc = self.boi_canh();
        match man {
            Man::LaSo => khk_giao_dien::la_so::trang(&bc, self.hom_nay().nam, ket_qua),
            Man::PhongThuy => phong_thuy::trang(&bc, self.hom_nay().nam, ket_qua)
                .unwrap_or_else(|_| man_cho::trang(&bc, man, ket_qua)),
            m => man_cho::trang(&bc, m, ket_qua),
        }
    }

    async fn trang_chu(&self) -> Result<String, Loi> {
        let us = self.bay_gio() + 7 * US_PER_HOUR;
        let t = Moc::tu_micro(us - us.rem_euclid(60_000_000));
        let may = Arc::clone(&self.may_arc);
        let goc = self.cfg().base_path.clone();
        chan(move || dung_trang_chu(&may, t, &goc)).await
    }

    fn tai_san(&self, ten_bam: &str) -> Option<(u16, Response)> {
        let t = tai_san::tim(ten_bam)?;
        let (ma, than) = t.chon(self.header("accept-encoding").as_deref());
        let mut them = vec![
            ("cache-control", ASSET_CACHE.to_owned()),
            ("vary", "Accept-Encoding".to_owned()),
            ("etag", t.etag(ma)),
        ];
        let inm = self.header("if-none-match");
        if t.moi_etag()
            .iter()
            .any(|e| tinh::etag_khop(inm.as_deref(), e))
        {
            return Some((304, self.khong_doi(&them)));
        }
        if let Some(enc) = ma.ten() {
            them.push(("content-encoding", enc.to_owned()));
        }
        let ctype = tinh::content_type(t.ten_bam);
        Some((200, self.gui(200, Bytes::from_static(than), &ctype, &them)))
    }

    /// `POST /phan/<ten>` (đã qua giới hạn yêu cầu chung).
    pub(super) async fn phan_post(&mut self, ten: &str, than: Body) -> (u16, Response) {
        let la_doan = self.header("x-khk-phan").as_deref() == Some("1");
        let man = tim_phan(ten).map(|p| p.man);
        let (status, html) = match self.phan_tinh(ten, than).await {
            Ok(html) => (200, html),
            Err(e) => {
                let (status, thong_bao, loai) = match e {
                    Loi::Api(a) => {
                        let loai = if a.status == 401 {
                            LoaiLoi::CanMa
                        } else {
                            LoaiLoi::Thuong
                        };
                        (a.status, a.message, loai)
                    }
                    Loi::NoiBo(ten_loi) => {
                        log(&format!(
                            "ERROR {} {} {ten_loi}",
                            self.method, self.duong_dan
                        ));
                        (
                            500,
                            "máy chủ gặp lỗi, thử lại sau".to_owned(),
                            LoaiLoi::Thuong,
                        )
                    }
                };
                (status, doan::loi(&thong_bao, loai))
            }
        };
        match man {
            Some(m) if !la_doan => {
                let bc = self.boi_canh();
                let trang = ngay_lich::trang_voi_ket_qua(&bc, m, &html, self.hom_nay().nam)
                    .or_else(|| self.trang_tra_cuu(m, ten, Some(&html)))
                    .unwrap_or_else(|| self.trang_man(m, Some(&html)));
                (
                    status,
                    self.gui(
                        status,
                        Bytes::from(trang),
                        HTML_CTYPE,
                        &[("cache-control", "no-store".to_owned())],
                    ),
                )
            }
            _ => self.gui_doan(status, html),
        }
    }

    async fn phan_tinh(&mut self, ten: &str, than: Body) -> Result<String, Loi> {
        let phan = tim_phan(ten)
            .ok_or_else(|| ApiError::new(404, "NOT_FOUND", "không có đường dẫn này"))?;
        let raw = self
            .doc_than_kieu(
                than,
                FORM_CTYPE,
                "Content-Type phải là application/x-www-form-urlencoded",
            )
            .await?;
        let mut bieu_mau = doc_bieu_mau(&raw);
        // Mã truy cập: header hoặc ?token như /api/*, hoặc ô "ma" của biểu mẫu (gửi không có JS).
        let ma_form = bieu_mau
            .iter()
            .position(|(k, _)| k == "ma")
            .map(|i| bieu_mau.remove(i).1);
        let ma = self.ma_gui();
        let ma = if ma.is_empty() {
            ma_form.unwrap_or_default()
        } else {
            ma
        };
        if !self.duoc_phep_ma(&ma)? {
            return Err(ApiError::new(401, "UNAUTHORIZED", "cần mã truy cập").into());
        }
        self.gioi_han(GioiHanLoai::PhepTinh)?;
        let may = self.may;
        let hom_nay = self.hom_nay();
        // Khóa bộ đệm: ngày hiện tại (đoạn có thể tính theo "hôm nay") rồi các ô của biểu mẫu.
        let mut khoa_raw = format!(
            "{:04}-{:02}-{:02}\0",
            hom_nay.nam, hom_nay.thang, hom_nay.ngay
        )
        .into_bytes();
        for (k, v) in &bieu_mau {
            khoa_raw.extend_from_slice(&[k.as_bytes(), b"=", v.as_bytes(), b"\0"].concat());
        }
        let khoa = BoDem::khoa(&format!("phan/{ten}"), "html", &khoa_raw);
        if let Some(k) = &khoa
            && let Some((200, than)) = may.bo_dem.lay(k, may.now())
        {
            return Ok(String::from_utf8_lossy(&than).into_owned());
        }
        if !may.gioi_han_chung.cho("*", may.now()) {
            Self::bao_an_ninh("RATE_LIMIT_GLOBAL", &self.ip());
            return Err(ApiError::new(503, "BUSY", "máy chủ đang bận, thử lại sau ít phút").into());
        }
        let goc = self.cfg().base_path.clone();
        let tinh = phan.tinh;
        let html = self
            .tinh_gioi_han(move || {
                let bc = BoiCanh::new(&goc, &BangTaiSan);
                tinh(&bieu_mau, &bc, hom_nay)
            })
            .await?;
        if let Some(k) = &khoa {
            may.bo_dem.dat(k, 200, Bytes::from(html.clone()), may.now());
        }
        Ok(html)
    }
}

#[cfg(test)]
mod tests {
    use super::{doc_bieu_mau, ngay_iso, tim_phan};

    #[test]
    fn bieu_mau() {
        assert_eq!(
            doc_bieu_mau(b"x=a+b%26c&y=&z&ma=%31"),
            vec![
                ("x".to_owned(), "a b&c".to_owned()),
                ("y".to_owned(), String::new()),
                ("z".to_owned(), String::new()),
                ("ma".to_owned(), "1".to_owned()),
            ]
        );
        assert_eq!(doc_bieu_mau(b"").len(), 0);
    }

    #[test]
    fn ngay() {
        assert_eq!(
            ngay_iso("2026-12-19").map(|n| (n.nam, n.thang, n.ngay)),
            Some((2026, 12, 19))
        );
        assert!(ngay_iso("2026-12-1").is_none());
        assert!(tim_phan("thu").is_some());
        assert!(tim_phan("khong-co").is_none());
    }
}

/// `POST /phan/*` qua HTTP thật (đoạn thử `thu` chỉ có khi chạy test của crate).
#[cfg(test)]
mod tests_phan {
    use std::collections::HashMap;
    use std::io::{Read as _, Write as _};
    use std::net::TcpStream;
    use std::sync::Arc;

    use crate::{CauHinh, May};

    fn mo(bien: &[(&str, &str)]) -> u16 {
        let mut env: HashMap<String, String> = bien
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        env.insert("KHK_HOST".to_owned(), "127.0.0.1".to_owned());
        env.insert("KHK_PORT".to_owned(), "0".to_owned());
        let cfg = CauHinh::tu_env(&env).expect("cấu hình");
        let cong = crate::mo_cong(crate::dia_chi(&cfg).expect("địa chỉ")).expect("mở cổng");
        let port = cong.local_addr().expect("cổng").port();
        tokio::spawn(crate::chay(cong, Arc::new(May::new(cfg))));
        port
    }

    /// Gửi một yêu cầu thô; trả (mã, header viết thường, thân).
    async fn gui(port: u16, yc: String) -> (u16, String, String) {
        tokio::task::spawn_blocking(move || {
            let mut s = TcpStream::connect(("127.0.0.1", port)).expect("kết nối");
            s.write_all(yc.as_bytes()).expect("gửi");
            let mut tra = Vec::new();
            s.read_to_end(&mut tra).expect("nhận");
            let tra = String::from_utf8(tra).expect("UTF-8");
            let (dau, than) = tra.split_once("\r\n\r\n").expect("hết header");
            let ma = dau
                .split(' ')
                .nth(1)
                .and_then(|m| m.parse().ok())
                .expect("mã");
            (ma, dau.to_lowercase(), than.to_owned())
        })
        .await
        .expect("luồng")
    }

    async fn post(
        port: u16,
        duong_dan: &str,
        than: &str,
        them: &[(&str, &str)],
    ) -> (u16, String, String) {
        use std::fmt::Write as _;
        let mut yc = format!(
            "POST {duong_dan} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
             Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n",
            than.len()
        );
        for (k, v) in them {
            let _ = write!(yc, "{k}: {v}\r\n");
        }
        yc.push_str("\r\n");
        yc.push_str(than);
        gui(port, yc).await
    }

    const DOAN: (&str, &str) = ("X-KHK-Phan", "1");

    #[tokio::test(flavor = "multi_thread")]
    async fn doan_va_trang_day_du() {
        let port = mo(&[("KHK_GIAO_DIEN", "moi"), ("KHK_BASE_PATH", "/khk/")]);
        // Có JS: chỉ đoạn, đã thoát.
        let (ma, dau, than) = post(port, "/khk/phan/thu", "x=%3Cb%3E", &[DOAN]).await;
        assert_eq!(ma, 200);
        assert!(dau.contains("content-type: text/html; charset=utf-8"));
        assert!(dau.contains("cache-control: no-store"));
        assert_eq!(than, "<p class=\"thu\">&lt;b&gt;</p>");
        // Không JS: cả trang của màn, đoạn ở chỗ kết quả.
        let (ma, _, than) = post(port, "/khk/phan/thu", "x=y", &[]).await;
        assert_eq!(ma, 200);
        assert!(than.starts_with("<!doctype html>"));
        assert!(than.contains("<p class=\"thu\">y</p>"));
        assert!(than.contains("href=\"/khk/la-so\""));
        // Lỗi của phép tính: mã lỗi giữ nguyên, thông báo đã thoát.
        let (ma, _, than) = post(port, "/khk/phan/thu", "x=loi", &[DOAN]).await;
        assert_eq!(ma, 422);
        assert!(than.contains("lỗi &lt;thử&gt;"));
        // Tên lạ, sai Content-Type.
        assert_eq!(post(port, "/khk/phan/khong-co", "", &[DOAN]).await.0, 404);
        let yc = "POST /khk/phan/thu HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
                  Content-Type: application/json\r\nX-KHK-Phan: 1\r\nContent-Length: 2\r\n\r\n{}"
            .to_owned();
        assert_eq!(gui(port, yc).await.0, 415);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ma_truy_cap() {
        let port = mo(&[("KHK_GIAO_DIEN", "moi"), ("KHK_TOKEN", "bi-mat")]);
        let (ma, _, than) = post(port, "/phan/thu", "x=1", &[DOAN]).await;
        assert_eq!(ma, 401);
        assert!(than.contains("data-ma"), "biểu mẫu nhập mã: {than}");
        assert_eq!(post(port, "/phan/thu", "x=1&ma=sai", &[DOAN]).await.0, 401);
        let (ma, _, than) = post(port, "/phan/thu", "x=1&ma=bi-mat", &[DOAN]).await;
        assert_eq!((ma, than.as_str()), (200, "<p class=\"thu\">1</p>"));
        let auth = ("Authorization", "Bearer bi-mat");
        assert_eq!(post(port, "/phan/thu", "x=2", &[DOAN, auth]).await.0, 200);
        assert_eq!(
            post(port, "/phan/thu?token=bi-mat", "x=3", &[DOAN]).await.0,
            200
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn chi_co_o_giao_dien_moi() {
        let port = mo(&[]);
        assert_eq!(post(port, "/phan/thu", "x=1", &[DOAN]).await.0, 404);
    }
}
