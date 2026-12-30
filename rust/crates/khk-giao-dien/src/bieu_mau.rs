//! Biểu mẫu và phần chung của các trang tra cứu (Hỏi một việc, Công cụ khác): ô nhập dựng từ bảng
//! khai báo (như `FORMS` của bản cũ), nút Tính và Điền ví dụ, ghi chú nguồn, dữ liệu JSON thô.
//!
//! Biểu mẫu gửi bằng `fetch` tới `POST /phan/<ten>` (xem `core.js`); không có JavaScript thì gửi
//! thẳng và máy chủ trả cả trang. Mọi chữ do máy chủ in ra đều được bộ dựng HTML thoát.

use serde_json::Value;

use crate::html::{Html, ThuocTinh};
use crate::khung::BoiCanh;

/// Kiểu ô nhập.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kieu {
    /// Một dòng chữ.
    Chu,
    /// Số: (nhỏ nhất, lớn nhất, bước); chuỗi rỗng là không giới hạn.
    So(&'static str, &'static str, &'static str),
    /// Ngày và giờ địa phương (`datetime-local`).
    ThoiGian,
    /// Danh sách chọn: (giá trị, chữ hiện).
    Chon(&'static [(&'static str, &'static str)]),
}

/// Mặc định điền ở trình duyệt (máy chủ không biết giờ địa phương của người dùng).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MacDinh {
    /// Không điền.
    Khong,
    /// Giờ hiện tại của máy người dùng.
    BayGio,
    /// Năm hiện tại của máy người dùng.
    NamNay,
}

/// Một ô của biểu mẫu.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Truong {
    pub(crate) ten: &'static str,
    pub(crate) nhan: &'static str,
    pub(crate) kieu: Kieu,
    pub(crate) goi_y: &'static str,
    pub(crate) mau: &'static str,
    pub(crate) bat_buoc: bool,
    pub(crate) nang_cao: bool,
    pub(crate) gia_tri: &'static str,
    pub(crate) mac_dinh: MacDinh,
    /// Chỉ cần khi giờ nhập rơi vào 23:00–23:59 (JavaScript ẩn ô lúc khác).
    pub(crate) khi_23: bool,
}

impl Truong {
    /// Ô mặc định: một dòng chữ, không bắt buộc.
    pub(crate) const fn moi(ten: &'static str, nhan: &'static str, kieu: Kieu) -> Self {
        Self {
            ten,
            nhan,
            kieu,
            goi_y: "",
            mau: "",
            bat_buoc: false,
            nang_cao: false,
            gia_tri: "",
            mac_dinh: MacDinh::Khong,
            khi_23: false,
        }
    }
    pub(crate) const fn goi_y(mut self, s: &'static str) -> Self {
        self.goi_y = s;
        self
    }
    pub(crate) const fn mau(mut self, s: &'static str) -> Self {
        self.mau = s;
        self
    }
    pub(crate) const fn bat_buoc(mut self) -> Self {
        self.bat_buoc = true;
        self
    }
    pub(crate) const fn nang_cao(mut self) -> Self {
        self.nang_cao = true;
        self
    }
    pub(crate) const fn gia_tri(mut self, s: &'static str) -> Self {
        self.gia_tri = s;
        self
    }
    pub(crate) const fn mac_dinh(mut self, m: MacDinh) -> Self {
        self.mac_dinh = m;
        self
    }
    pub(crate) const fn khi_23(mut self) -> Self {
        self.khi_23 = true;
        self
    }
}

/// Múi giờ (UTC+), như ô của bản cũ: từ -12 đến +14, Việt Nam là 7.
pub(crate) const MUI_GIO: Truong =
    Truong::moi("utc_offset", "Múi giờ (UTC+)", Kieu::So("-12", "14", "0.5"))
        .gia_tri("7")
        .nang_cao();

fn mot_o(h: &mut Html, t: &Truong) {
    let lop = if t.bat_buoc { "bm-o bat-buoc" } else { "bm-o" };
    let mut nhan_tt: Vec<ThuocTinh<'_>> = vec![("class", lop)];
    if t.khi_23 {
        nhan_tt.push(("data-khi-23", "1"));
    }
    h.the("label", &nhan_tt, |h| {
        h.the_chu("span", &[("class", "bm-nhan")], t.nhan);
        let mut tt: Vec<ThuocTinh<'_>> = vec![("name", t.ten)];
        if t.bat_buoc {
            tt.push(("required", "required"));
        }
        if !t.mau.is_empty() {
            tt.push(("placeholder", t.mau));
        }
        match t.kieu {
            Kieu::Chu => {
                tt.push(("type", "text"));
                if !t.gia_tri.is_empty() {
                    tt.push(("value", t.gia_tri));
                }
                tt.push(("autocomplete", "off"));
                h.the_rong("input", &tt);
            }
            Kieu::So(nho, lon, buoc) => {
                tt.push(("type", "number"));
                tt.push(("inputmode", "decimal"));
                if !nho.is_empty() {
                    tt.push(("min", nho));
                }
                if !lon.is_empty() {
                    tt.push(("max", lon));
                }
                if !buoc.is_empty() {
                    tt.push(("step", buoc));
                }
                if !t.gia_tri.is_empty() {
                    tt.push(("value", t.gia_tri));
                }
                if t.mac_dinh == MacDinh::NamNay {
                    tt.push(("data-mac-dinh", "nam"));
                }
                h.the_rong("input", &tt);
            }
            Kieu::ThoiGian => {
                tt.push(("type", "datetime-local"));
                if t.mac_dinh == MacDinh::BayGio {
                    tt.push(("data-mac-dinh", "gio"));
                }
                h.the_rong("input", &tt);
            }
            Kieu::Chon(chon) => {
                h.the("select", &tt, |h| {
                    for (gt, chu) in chon {
                        let mut o: Vec<ThuocTinh<'_>> = vec![("value", gt)];
                        if *gt == t.gia_tri {
                            o.push(("selected", "selected"));
                        }
                        h.the_chu("option", &o, chu);
                    }
                });
            }
        }
        if !t.goi_y.is_empty() {
            h.the_chu("small", &[("class", "mu")], t.goi_y);
        }
    });
}

/// Biểu mẫu của một môn: các ô thường, phần "Tùy chọn" (ô nâng cao), nút Tính và Điền ví dụ.
/// `dich` là bộ chọn của chỗ chèn kết quả; `vi_du` là JSON ví dụ của `GET /api/mon`.
pub(crate) fn bieu_mau(
    h: &mut Html,
    bc: &BoiCanh<'_>,
    phan: &str,
    dich: &str,
    truong: &[Truong],
    vi_du: Option<&Value>,
    them: impl FnOnce(&mut Html),
) {
    let action = bc.lien_ket(&format!("phan/{phan}"));
    h.the(
        "form",
        &[
            ("class", "bm"),
            ("method", "post"),
            ("action", &action),
            ("data-phan", phan),
            ("data-dich", dich),
            ("autocomplete", "off"),
        ],
        |h| {
            for t in truong.iter().filter(|t| !t.nang_cao) {
                mot_o(h, t);
            }
            them(h);
            if truong.iter().any(|t| t.nang_cao) {
                h.the("details", &[("class", "bm-nc")], |h| {
                    h.the_chu("summary", &[], "Tùy chọn");
                    h.the("div", &[("class", "bm-nc-luoi")], |h| {
                        for t in truong.iter().filter(|t| t.nang_cao) {
                            mot_o(h, t);
                        }
                    });
                });
            }
            h.the("div", &[("class", "bm-nut")], |h| {
                h.the_chu("button", &[("type", "submit"), ("class", "nut")], "Tính");
                if let Some(v) = vi_du {
                    let json = v.to_string();
                    h.the_chu(
                        "button",
                        &[
                            ("type", "button"),
                            ("class", "nut phu"),
                            ("data-vi-du", &json),
                        ],
                        "Điền ví dụ",
                    );
                }
            });
        },
    );
}

/// Chữ của một khóa chuỗi (rỗng khi không có).
pub(crate) fn s<'v>(v: &'v Value, k: &str) -> &'v str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

/// Số nguyên của một khóa (0 khi không có).
pub(crate) fn n(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or_default()
}

/// Mảng của một khóa (rỗng khi không có).
pub(crate) fn mang<'v>(v: &'v Value, k: &str) -> &'v [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Các chuỗi của một mảng khóa, nối bằng `noi`.
pub(crate) fn noi_chuoi(v: &Value, k: &str, noi: &str) -> String {
    mang(v, k)
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(noi)
}

/// Ghi chú của máy có dạng `"[Môn] MA_MAY: câu giải thích"`: chỉ in câu giải thích (viết hoa chữ
/// đầu, giữ tên môn nếu có); mã máy để ở `title`. Trả (chữ, mã).
pub(crate) fn chu_ghi_chu(x: &Value) -> (String, String) {
    let Some(t) = x.as_str() else {
        return (x.to_string(), String::new());
    };
    let t = crate::dung_chung::bo_ma_may(t);
    let t = t.as_str();
    let (mon, con) = match t.strip_prefix('[').and_then(|r| r.split_once("] ")) {
        Some((m, c)) => (Some(m), c),
        None => (None, t),
    };
    let Some((ma, than)) = con.split_once(": ") else {
        return (t.to_owned(), String::new());
    };
    let la_ma = ma.len() > 1
        && ma.starts_with(|c: char| c.is_ascii_uppercase())
        && ma
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !la_ma {
        return (t.to_owned(), String::new());
    }
    let mut cs = than.chars();
    let hoa: String = cs.next().map_or_default(|c| {
        let mut ra: String = c.to_uppercase().collect();
        ra.push_str(cs.as_str());
        ra
    });
    let chu = mon.map_or(hoa.clone(), |m| format!("{m}: {hoa}"));
    (chu, ma.to_owned())
}

/// Phần "Ghi chú nguồn (n)" gập sẵn; không in gì khi không có ghi chú.
pub(crate) fn canh_bao(h: &mut Html, r: &Value) {
    let w = mang(r, "warnings");
    if w.is_empty() {
        return;
    }
    h.the("details", &[("class", "kq-gc")], |h| {
        h.the_chu("summary", &[], &format!("Ghi chú nguồn ({})", w.len()));
        h.the("ul", &[], |h| {
            for x in w {
                let (chu, ma) = chu_ghi_chu(x);
                let tt: &[ThuocTinh<'_>] = if ma.is_empty() {
                    &[]
                } else {
                    &[("title", ma.as_str())]
                };
                h.the("li", tt, |h| {
                    h.chu(&chu);
                });
            }
        });
    });
}

/// Dữ liệu JSON đầy đủ của kết quả, gập sẵn (mở sẵn khi `mo`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "cờ hiển thị riêng lẻ, gọi ở vài chỗ"
)]
pub(crate) fn json_tho(h: &mut Html, r: &Value, mo: bool) {
    let tt: &[ThuocTinh<'_>] = if mo {
        &[("class", "kq-json"), ("open", "open")]
    } else {
        &[("class", "kq-json")]
    };
    h.the("details", tt, |h| {
        h.the_chu("summary", &[], "Dữ liệu JSON");
        h.the_chu(
            "pre",
            &[("tabindex", "0")],
            &serde_json::to_string_pretty(r).unwrap_or_default(),
        );
    });
}

/// Câu tóm tắt trong một thẻ.
pub(crate) fn tom_tat(h: &mut Html, chu: &str) {
    if !chu.is_empty() {
        h.the_chu("p", &[("class", "wg kq-tt")], chu);
    }
}

/// Lời báo lỗi của máy đổi sang lời thường (như `friendly` của bản cũ): lời có tên trường máy
/// (`start_date`, `YYYY`, `JSON`...) thì thay bằng câu chung; tra theo mã lỗi.
pub fn loi_than_thien(ma: &str, thong_bao: &str) -> String {
    let thong_bao = &crate::dung_chung::bo_ma_may(thong_bao);
    let ky_thuat = thong_bao
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .any(|w| {
            w.contains("YYYY")
                || w == "JSON"
                || w == "action"
                || w == "year"
                || w.starts_with("--")
                || (w.contains('_') && w.chars().any(|c| c.is_ascii_lowercase()))
        });
    if !ky_thuat {
        return thong_bao.to_owned();
    }
    match ma {
        "DATE_RANGE_REQUIRED" => "chọn ngày bắt đầu và ngày kết thúc",
        "DATE_RANGE_INVALID" => {
            "khoảng ngày chưa đúng: ngày kết thúc phải sau ngày bắt đầu và không quá 400 ngày"
        }
        "DATE_INVALID" => "ngày chưa đúng, chọn lại ngày, tháng, năm",
        "YEAR_INVALID" => "năm chưa đúng, gõ đủ 4 số",
        "ACTION_UNKNOWN" => "chưa chọn việc cần xem",
        _ => "dữ liệu nhập chưa đúng, kiểm lại các ô rồi thử lại",
    }
    .to_owned()
}

/// Viết hoa chữ đầu (lời báo của máy viết thường).
pub fn viet_hoa(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or_default(|c| {
        let mut ra: String = c.to_uppercase().collect();
        ra.push_str(cs.as_str());
        ra
    })
}

/// Ô chờ kết quả khi chưa tính: trên màn rộng cột phải không để trống; dưới 1024 px ẩn (xem `tra-cuu.css`).
/// `core.js` thay cả nội dung ô kết quả nên ô chờ tự mất khi có kết quả.
/// `cach` là vài bước dùng trang, rỗng khi cạnh đó đã có hướng dẫn.
pub(crate) fn kq_cho(h: &mut Html, ma_icon: &str, cach: &[&str]) {
    h.the("div", &[("class", "wg kq-cho")], |h| {
        crate::khung::bieu_tuong(h, ma_icon);
        h.the_chu("p", &[("class", "mu")], "Kết quả hiện ở đây.");
        if !cach.is_empty() {
            h.the("ol", &[("class", "kq-cach")], |h| {
                for c in cach {
                    h.the_chu("li", &[], c);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{Kieu, Truong, bieu_mau, chu_ghi_chu, loi_than_thien};
    use crate::html::Html;
    use crate::khung::BoiCanh;
    use serde_json::json;

    #[test]
    fn ghi_chu_bo_ma_may() {
        let (chu, ma) = chu_ghi_chu(&json!("[Mai Hoa] BODY_QI: sách chỉ kể"));
        assert_eq!(
            (chu.as_str(), ma.as_str()),
            ("Mai Hoa: Sách chỉ kể", "BODY_QI")
        );
        let (chu, ma) = chu_ghi_chu(&json!("LUNAR_CALENDAR_VN: ngày âm"));
        assert_eq!(
            (chu.as_str(), ma.as_str()),
            ("Ngày âm", "LUNAR_CALENDAR_VN")
        );
        let (chu, ma) = chu_ghi_chu(&json!("không có mã: chỉ là câu"));
        assert_eq!((chu.as_str(), ma.as_str()), ("không có mã: chỉ là câu", ""));
    }

    #[test]
    fn loi_doi_sang_loi_thuong() {
        assert_eq!(loi_than_thien("X", "ngày chưa đúng"), "ngày chưa đúng");
        assert!(loi_than_thien("DATE_INVALID", "start_date sai").contains("ngày chưa đúng"));
        assert!(loi_than_thien("X", "cần YYYY-MM-DD").contains("kiểm lại"));
    }

    #[test]
    fn bieu_mau_thoat_chu_va_khong_noi_tuyen() {
        let t = [Truong::moi("question", "Việc \"<b>\"", Kieu::Chu).bat_buoc()];
        let mut h = Html::new();
        let bc = BoiCanh::new("/khk/", &[("x", "x")]);
        bieu_mau(
            &mut h,
            &bc,
            "mai-hoa",
            "#kq",
            &t,
            Some(&json!({"question": "<x>"})),
            |_| {},
        );
        let s = h.xong();
        assert!(s.contains("action=\"/khk/phan/mai-hoa\""));
        assert!(s.contains("Việc &quot;&lt;b&gt;&quot;"));
        assert!(s.contains("data-vi-du=\"{&quot;question&quot;:&quot;&lt;x&gt;&quot;}\""));
        assert!(!s.contains("style="));
    }
}
