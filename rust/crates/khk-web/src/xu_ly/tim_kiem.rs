//! Công cụ tìm kiếm: trang nào được đưa vào kết quả tìm kiếm, địa chỉ chuẩn, `/robots.txt`, `/sitemap.xml`.
//!
//! Mặc định mọi trả lời kèm `X-Robots-Tag: noindex, nofollow`. Chỉ bỏ header này khi máy chủ biết địa chỉ
//! công khai (`KHK_SITE_URL` hoặc `QHOME_URL_KHK`) và không đặt mã truy cập, nên bản chạy thử và bản riêng
//! không lọt vào kết quả tìm kiếm. API, đoạn kết quả, trang lỗi và lịch của các tháng, năm khác vẫn giữ
//! header.

use std::fmt::Write as _;

use axum::body::Bytes;
use axum::http::header::{HeaderName, HeaderValue};
use axum::response::Response;
use khk_giao_dien::Man;
use serde_json::json;

use super::{RELEASE, YeuCau, ghep, qs_dau};
use crate::api::Loi;

/// Địa chỉ chuẩn (kèm query, không có `/` đầu) của một trang; `None` khi trang không cần có trong kết quả
/// tìm kiếm: lịch từng tháng và lịch các năm xa, vì liên kết trước, sau kéo dài hai trăm năm.
fn dia_chi_chuan(man: Man, query: &str, nam_nay: i32) -> Option<String> {
    let goc = man.duong_dan();
    match man {
        Man::VanKhan => match qs_dau(query, "bai") {
            None => Some(goc.to_owned()),
            Some(bai) => bai
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                .then(|| format!("{goc}?bai={bai}")),
        },
        Man::Lich => {
            if let Some(nam) = qs_dau(query, "nam") {
                return nam_lich(nam_nay)
                    .into_iter()
                    .find(|n| nam == n.to_string())
                    .map(|n| format!("{goc}?nam={n}"));
            }
            ["thang", "ngay", "y", "m"]
                .iter()
                .all(|k| qs_dau(query, k).is_none())
                .then(|| goc.to_owned())
        }
        _ => Some(goc.to_owned()),
    }
}

/// Lịch cả năm có trong kết quả tìm kiếm: năm nay và năm sau.
fn nam_lich(nam_nay: i32) -> [i32; 2] {
    [nam_nay, nam_nay + 1]
}

impl YeuCau<'_> {
    /// Địa chỉ công khai khi trang mở cho công cụ tìm kiếm.
    pub(super) fn dia_chi_mo(&self) -> Option<&str> {
        let cfg = self.cfg();
        cfg.dia_chi_trang.as_deref().filter(|_| cfg.token.is_none())
    }

    /// Trả lời 200 hoặc 304 của `GET` ngoài `/api/*`: trang HTML kèm `Link: rel="canonical"` khi biết địa chỉ
    /// công khai; bỏ `X-Robots-Tag` ở trang và tài sản được đưa vào kết quả tìm kiếm.
    pub(super) fn cho_tim_kiem(&self, duong_dan: &str, r: &mut Response) {
        let Some(goc) = &self.cfg().dia_chi_trang else {
            return;
        };
        // Hai trang riêng của từng người, không có gì để tìm.
        let rieng = [
            khk_giao_dien::so_cua_toi::DUONG_DAN,
            khk_giao_dien::hom_nay_cua_toi::DUONG_DAN,
        ];
        if duong_dan.starts_with("/api/")
            || duong_dan
                .strip_prefix('/')
                .is_some_and(|d| rieng.contains(&d))
        {
            return;
        }
        if let Some(man) = Man::tu_duong_dan(duong_dan) {
            let Some(chuan) = dia_chi_chuan(man, &self.query, self.hom_nay().nam) else {
                return;
            };
            if let Ok(v) = HeaderValue::from_str(&format!("<{goc}{chuan}>; rel=\"canonical\"")) {
                r.headers_mut().insert(HeaderName::from_static("link"), v);
            }
        }
        if self.dia_chi_mo().is_some() {
            r.headers_mut().remove("x-robots-tag");
        }
    }

    /// `/robots.txt` và `/sitemap.xml`; `None` khi trang không mở cho công cụ tìm kiếm hoặc nằm dưới tiền tố
    /// (hai tệp này chỉ có nghĩa ở gốc tên miền).
    pub(super) fn tep_tim_kiem(&self, duong_dan: &str) -> Option<Result<Response, Loi>> {
        let goc = self
            .dia_chi_mo()
            .filter(|_| self.cfg().base_path.is_empty())?;
        let (than, ctype) = match duong_dan {
            "/robots.txt" => (self.robots(goc), "text/plain; charset=utf-8"),
            "/sitemap.xml" => match self.sitemap(goc) {
                Ok(s) => (s, "application/xml; charset=utf-8"),
                Err(e) => return Some(Err(e)),
            },
            _ => return None,
        };
        let them = [("cache-control", "public, max-age=3600".to_owned())];
        Some(Ok(self.gui(200, Bytes::from(than), ctype, &them)))
    }

    fn robots(&self, goc: &str) -> String {
        let mut s =
            "User-agent: *\nDisallow: /api/\nDisallow: /phan/\nDisallow: /lich?\n".to_owned();
        for n in nam_lich(self.hom_nay().nam) {
            let _ = writeln!(s, "Allow: /lich?nam={n}$");
        }
        let _ = write!(s, "\nSitemap: {goc}sitemap.xml\n");
        s
    }

    /// Mọi trang, lịch năm nay và năm sau, từng bài văn khấn.
    fn sitemap(&self, goc: &str) -> Result<String, Loi> {
        let mut trang: Vec<String> = Man::TAT_CA
            .iter()
            .map(|m| m.duong_dan().to_owned())
            .collect();
        trang.extend(nam_lich(self.hom_nay().nam).map(|n| format!("lich?nam={n}")));
        let ds = ghep::build(
            "van-khan",
            &json!({"action": "list"}),
            self.hom_nay(),
            &self.may.ghep,
            RELEASE.trim(),
        )?;
        trang.extend(
            ds["le"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|l| l["id"].as_str())
                .map(|id| format!("van-khan?bai={id}")),
        );
        let mut s = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
        );
        for t in trang {
            let loc = khk_giao_dien::html::thoat(&format!("{goc}{t}"));
            let _ = writeln!(s, "<url><loc>{loc}</loc></url>");
        }
        s.push_str("</urlset>\n");
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use khk_giao_dien::Man;

    use super::dia_chi_chuan;

    #[test]
    fn dia_chi() {
        let c = |m, q| dia_chi_chuan(m, q, 2026);
        assert_eq!(c(Man::TrangChu, "utm_source=x").as_deref(), Some(""));
        assert_eq!(
            c(Man::VanKhan, "bai=ong_tao&ngay=2027-01-30&phat=0").as_deref(),
            Some("van-khan?bai=ong_tao")
        );
        assert_eq!(c(Man::VanKhan, "bai=%3Cx%3E"), None);
        assert_eq!(c(Man::Lich, "").as_deref(), Some("lich"));
        assert_eq!(c(Man::Lich, "nam=2027").as_deref(), Some("lich?nam=2027"));
        for q in ["nam=2030", "thang=2027-02", "y=2027&m=2"] {
            assert_eq!(c(Man::Lich, q), None, "{q}");
        }
    }
}
