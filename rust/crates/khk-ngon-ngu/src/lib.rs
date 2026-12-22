//! Tiếng Anh và tiếng Nhật cho `QMystic`.
//!
//! Các màn vẫn dựng HTML bằng tiếng Việt. Khi người xem chọn ngôn ngữ khác, máy chủ đưa HTML đã dựng
//! qua [`dich_html`]: từng đoạn chữ và từng thuộc tính đọc được (`aria-label`, `title`, `placeholder`,
//! `alt`) được tra trong bảng câu ở `du-lieu/ngon-ngu/*.tsv`. Câu chưa có trong bảng thì giữ nguyên
//! tiếng Việt, không đoán. Tệp JavaScript và dữ liệu giải nghĩa đi qua [`dich_js`], [`dich_tu_dien`],
//! [`dich_chu_han`].
//!
//! Cách ghi bảng: xem `du-lieu/ngon-ngu/README.md`.

mod bang;
mod chu;
mod html;

pub use chu::Bo;
pub use html::{dich_html, dich_html_ghi_thieu};

use serde_json::Value;

/// Ngôn ngữ dịch tới. Tiếng Việt là ngôn ngữ gốc, không nằm ở đây.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ngu {
    /// Tiếng Anh.
    En,
    /// Tiếng Nhật.
    Ja,
}

impl Ngu {
    /// Đọc mã `en`, `ja`; mã khác (kể cả `vi`) trả `None`.
    pub fn tu_ma(ma: &str) -> Option<Self> {
        match ma {
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            _ => None,
        }
    }

    /// Mã dùng cho thuộc tính `lang`.
    pub fn ma(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
        }
    }
}

/// Dấu nhận của bảng dịch: đổi khi bảng đổi, gắn vào địa chỉ tài sản để trình duyệt không giữ bản cũ.
pub fn dau_bang() -> &'static str {
    bang::dau()
}

/// Dịch một tệp JavaScript: thay từng chuỗi viết sẵn có trong `js.tsv` (khớp nguyên văn cả dấu nháy).
pub fn dich_js(js: &str, ngu: Ngu) -> String {
    let mut ra = js.to_owned();
    for d in bang::js() {
        ra = ra.replace(d.vi, d.theo(ngu));
    }
    ra
}

/// Dịch `tu-dien.json`: tên, nghĩa, nguồn của từng mục; tên tiếng Việt thêm vào danh sách tên khác để
/// `data-t` (tiếng Việt) vẫn tìm ra mục.
pub fn dich_tu_dien(json: &str, ngu: Ngu) -> Option<String> {
    let mut v: Value = serde_json::from_str(json).ok()?;
    let mut bo = Bo::new(ngu);
    for m in v.get_mut("muc")?.as_array_mut()? {
        let m = m.as_array_mut()?;
        let goc = m.get(1)?.clone();
        for i in 1..=4 {
            if let Some(Value::String(s)) = m.get_mut(i) {
                *s = bo.dich(s).into_owned();
            }
        }
        if let Some(Value::Array(khac)) = m.get_mut(5) {
            khac.push(goc);
        }
    }
    serde_json::to_string(&v).ok()
}

/// Dịch `chu-han.json`: đổi âm Hán Việt và nghĩa của từng chữ, từng cụm theo `chu-han.tsv`.
pub fn dich_chu_han(json: &str, ngu: Ngu) -> Option<String> {
    let mut v: Value = serde_json::from_str(json).ok()?;
    for nhom in ["chu", "cum"] {
        for (chu, m) in v.get_mut(nhom)?.as_object_mut()? {
            if let Some(d) = bang::chu_han(chu) {
                let (am, nghia) = d.theo(ngu);
                *m = Value::from(vec![am, nghia]);
            }
        }
    }
    serde_json::to_string(&v).ok()
}
