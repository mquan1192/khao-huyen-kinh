//! Đi qua HTML do `khk-giao-dien` dựng (thẻ đóng đủ, giá trị thuộc tính luôn trong nháy kép) và dịch phần
//! chữ. Mọi chữ dịch được thoát lại trước khi ghi.

use std::borrow::Cow;
use std::collections::BTreeSet;

use crate::chu::Bo;
use crate::{Ngu, bang, dau_bang};

/// Thuộc tính người xem đọc được.
const THUOC_TINH: [&str; 10] = [
    "aria-label",
    "title",
    "placeholder",
    "alt",
    "data-than",
    "data-w",
    "data-vi",
    "data-chu",
    "data-nhan",
    "data-ten",
];

/// Ngữ cảnh đứng trước câu trong bảng, dạng "gioi:Nam".
const GIOI: &str = "gioi";
const SAO_MAO: &str = "data-h=\"昴\"";
const KHUON_MAT: &str = "mat";

fn bo_thoat(s: &str) -> Cow<'_, str> {
    if s.contains('&') {
        Cow::Owned(
            s.replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&amp;", "&"),
        )
    } else {
        Cow::Borrowed(s)
    }
}

fn thoat(ra: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '&' => ra.push_str("&amp;"),
            '<' => ra.push_str("&lt;"),
            '>' => ra.push_str("&gt;"),
            '"' => ra.push_str("&quot;"),
            '\'' => ra.push_str("&#39;"),
            _ => ra.push(c),
        }
    }
}

/// Dịch một trang hoặc một đoạn HTML.
pub fn dich_html(html: &str, ngu: Ngu) -> String {
    dich(html, &mut Bo::new(ngu), true)
}

/// Như [`dich_html`], kèm các câu còn giữ tiếng Việt và các vế chưa có trong bảng (để soát độ phủ).
pub fn dich_html_ghi_thieu(html: &str, ngu: Ngu) -> (String, BTreeSet<String>, BTreeSet<String>) {
    let mut bo = Bo::new(ngu);
    bo.thieu = Some(BTreeSet::new());
    bo.thieu_cau = Some(BTreeSet::new());
    let ra = dich(html, &mut bo, true);
    (
        ra,
        bo.thieu_cau.unwrap_or_default(),
        bo.thieu.unwrap_or_default(),
    )
}

fn dich(html: &str, bo: &mut Bo, ghep: bool) -> String {
    let mut ra = String::with_capacity(html.len() + html.len() / 8);
    let mut con = html;
    // Thẻ đang bỏ qua (`<script>`, `<style>`, hoặc thẻ có `translate="no"`): tên thẻ và độ sâu.
    let mut bo_qua: Option<(String, usize)> = None;
    // Ô chữ Hán của trang Từ điển: âm đọc sẽ ghi vào thẻ `<small>` kế tiếp thay cho âm Hán Việt.
    let mut am_doc: Option<&'static str> = None;
    let mut canh_trang = bo.canh;
    // Thẻ `.term` không có `data-t`: ghi chữ gốc vào `data-t` để giải nghĩa vẫn tra theo tiếng Việt.
    while let Some(i) = con.find('<') {
        if ghep
            && bo_qua.is_none()
            && let Some((ca_cau, dai)) = cau_co_thuat_ngu(con, bo)
        {
            ra.push_str(&ca_cau.unwrap_or_else(|| {
                let thieu = bo.thieu_cau.take();
                let tung_khuc = dich(&con[..dai], bo, false);
                bo.thieu_cau = thieu;
                if let Some(t) = &mut bo.thieu_cau {
                    t.append(&mut bo.thieu_ghep);
                }
                tung_khuc
            }));
            con = &con[dai..];
            continue;
        }
        let truoc = bo.canh;
        // Sao Mão (昴) và chi Mão (卯) viết giống nhau: xem ô chữ Hán đứng ngay sau.
        if con[..i].trim() == "Mão"
            && con[i..]
                .split("</dd>")
                .next()
                .unwrap_or("")
                .contains(SAO_MAO)
        {
            bo.canh = Some("tu");
        }
        ghi_chu(&mut ra, &con[..i], bo, bo_qua.is_some());
        bo.canh = truoc;
        if bo.canh == Some(GIOI) && !con[..i].trim().is_empty() {
            bo.canh = canh_trang;
        }
        con = &con[i..];
        let Some(het) = cuoi_the(con) else { break };
        let the = &con[..het];
        con = &con[het..];
        let ten = the[1..]
            .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .next()
            .unwrap_or("");
        if let Some(t) = the.strip_prefix("</") {
            ra.push_str(the);
            if let Some((n, sau)) = &mut bo_qua
                && t.starts_with(n.as_str())
            {
                *sau -= 1;
                if *sau == 0 {
                    bo_qua = None;
                }
            }
            continue;
        }
        if let Some((n, sau)) = &mut bo_qua {
            ra.push_str(the);
            if n == ten && !the.ends_with("/>") {
                *sau += 1;
            }
            continue;
        }
        if let Some((am, moi)) = o_chu_han(the, bo.ngu()) {
            ra.push_str(&moi);
            am_doc = Some(am);
            continue;
        }
        // Ô chọn giới tính: "Nam" ở đây là nam giới. Trang Khuôn mặt: tên vùng trùng tên sao, tên cung khác.
        if matches!(ten, "input" | "option") {
            canh_trang = canh_trang.or(bo.canh.filter(|c| *c != GIOI));
            let gioi = the.contains(" value=\"nam\"") || the.contains(" value=\"male\"");
            bo.canh = if gioi { Some(GIOI) } else { canh_trang };
        } else if the.contains(" class=\"ls-ai\"") {
            canh_trang = canh_trang.or(bo.canh.filter(|c| *c != GIOI));
            bo.canh = Some(GIOI);
        } else if the.contains(" data-man=\"khuon-mat\"") {
            bo.canh = Some(KHUON_MAT);
        }
        ghi_the(&mut ra, the, ten, con, bo);
        if ten == "small"
            && let Some(am) = am_doc.take()
        {
            thoat(&mut ra, am);
            con = &con[con.find('<').unwrap_or(con.len())..];
        }
        if matches!(ten, "script" | "style" | "textarea") || the.contains(" translate=\"no\"") {
            bo_qua = Some((ten.to_owned(), 1));
        }
    }
    ghi_chu(&mut ra, con, bo, bo_qua.is_some());
    ra
}

/// Câu có thuật ngữ nằm trong thẻ `.term`: dịch cả câu một lần để giữ trật tự từ, rồi bọc lại thẻ quanh
/// thuật ngữ đã dịch. Trả về phần đã dịch và số byte đã dùng; phần dịch là `None` khi cả câu chưa có bản dịch
/// đủ, lúc đó từng khúc được dịch riêng.
fn cau_co_thuat_ngu(con: &str, bo: &mut Bo) -> Option<(Option<String>, usize)> {
    let mut tron = String::new();
    let mut the_nao: Vec<(&str, &str)> = Vec::new();
    let mut vi_tri = 0;
    loop {
        let i = vi_tri + con[vi_tri..].find('<')?;
        tron.push_str(&con[vi_tri..i]);
        vi_tri = i;
        let mo = &con[i..i + cuoi_the(&con[i..])?];
        if mo.starts_with("</") || !la_term(mo) {
            break;
        }
        let trong = &con[i + mo.len()..];
        let chu = &trong[..trong.find('<')?];
        let ten = mo[1..].split(' ').next()?;
        let dong = format!("</{ten}>");
        if !trong[chu.len()..].starts_with(&dong) {
            break;
        }
        tron.push_str(chu);
        the_nao.push((mo, chu));
        vi_tri = i + mo.len() + chu.len() + dong.len();
    }
    let chi_co_the = the_nao.len() == 1 && tron.trim() == the_nao[0].1.trim();
    if the_nao.is_empty() || chi_co_the {
        return None;
    }
    let Some(cau) = bo.dich_du(&bo_thoat(&tron)) else {
        return Some((None, vi_tri));
    };
    let mut da = String::with_capacity(cau.len() * 2);
    let mut sau = cau.as_str();
    for (mo, chu) in the_nao {
        let goc = bo_thoat(chu);
        let Some(ten) = bo.dich_du(&goc) else {
            continue;
        };
        let Some((dau, dai)) = tim_khong_hoa(sau, ten.trim()) else {
            continue;
        };
        thoat(&mut da, &sau[..dau]);
        let ten_the = mo[1..].split(' ').next().unwrap_or_default();
        ghi_the(&mut da, mo, ten_the, chu, bo);
        thoat(&mut da, &sau[dau..dau + dai]);
        da.push_str("</");
        da.push_str(ten_the);
        da.push('>');
        sau = &sau[dau + dai..];
    }
    thoat(&mut da, sau);
    Some((Some(da), vi_tri))
}

/// Thẻ mở của một ô chữ Hán (`data-h` là chữ, `data-s` là âm và nghĩa để tìm): âm đọc và thẻ với `data-s` mới.
fn o_chu_han(the: &str, ngu: Ngu) -> Option<(&'static str, String)> {
    let gia_tri = |khoa: &str| {
        let i = the.find(khoa)? + khoa.len();
        Some((i, i + the[i..].find('"')?))
    };
    let (a, b) = gia_tri(" data-h=\"")?;
    let (c, d) = gia_tri(" data-s=\"")?;
    let (am, nghia) = bang::chu_han(&the[a..b])?.theo(ngu);
    let mut moi = the[..c].to_owned();
    thoat(&mut moi, &format!("{am} {nghia}"));
    moi.push_str(&the[d..]);
    Some((am, moi))
}

/// Tìm `ten` trong `cau`, chữ đầu hoa hay thường đều được.
fn tim_khong_hoa(cau: &str, ten: &str) -> Option<(usize, usize)> {
    let dau = ten.chars().next()?;
    let con = &ten[dau.len_utf8()..];
    let hoa: String = dau.to_uppercase().collect();
    let thuong: String = dau.to_lowercase().collect();
    [hoa, thuong]
        .iter()
        .filter_map(|d| {
            let tim = format!("{d}{con}");
            cau.find(&tim).map(|i| (i, tim.len()))
        })
        .min()
}

/// Thẻ mở có lớp `term`.
fn la_term(the: &str) -> bool {
    the.split_once("class=\"")
        .and_then(|(_, c)| c.split_once('"'))
        .is_some_and(|(lop, _)| lop.split(' ').any(|l| l == "term"))
}

/// Vị trí sau dấu `>` đóng thẻ (bỏ qua `>` trong nháy kép).
fn cuoi_the(s: &str) -> Option<usize> {
    let mut trong = false;
    s.bytes().enumerate().find_map(|(i, b)| {
        if b == b'"' {
            trong = !trong;
        }
        (b == b'>' && !trong).then_some(i + 1)
    })
}

fn ghi_chu(ra: &mut String, chu: &str, bo: &mut Bo, giu: bool) {
    let du_lieu_tho = chu.trim_start().starts_with('{') && chu.contains("&quot;:");
    if giu || du_lieu_tho || chu.trim().is_empty() {
        ra.push_str(chu);
        return;
    }
    let goc = bo_thoat(chu);
    thoat(ra, &bo.dich(&goc));
}

fn ghi_the(ra: &mut String, the: &str, ten: &str, sau: &str, bo: &mut Bo) {
    let mut con = the;
    let la_term = la_term(the);
    let mut co_t = false;
    while let Some(i) = con.find("=\"") {
        let Some(dai) = con[i + 2..].find('"') else {
            break;
        };
        let khoa = con[..i].rsplit(' ').next().unwrap_or("");
        let gia_tri = &con[i + 2..i + 2 + dai];
        ra.push_str(&con[..i + 2]);
        co_t |= khoa == "data-t";
        if ten == "html" && khoa == "lang" {
            ra.push_str(bo.ngu().ma());
        } else if THUOC_TINH.contains(&khoa)
            || ten == "option" && khoa == "label"
            || ten == "optgroup" && khoa == "label"
        {
            let goc = bo_thoat(gia_tri);
            thoat(ra, &bo.dich(&goc));
        } else if gia_tri.contains("/a/")
            && matches!(khoa, "src" | "data-tu-dien" | "data-chu-han")
            && (has_ext(gia_tri, "js") || has_ext(gia_tri, "json"))
        {
            ra.push_str(gia_tri);
            ra.push_str("?nn=");
            ra.push_str(bo.ngu().ma());
            ra.push('-');
            ra.push_str(dau_bang());
        } else {
            ra.push_str(gia_tri);
        }
        ra.push('"');
        con = &con[i + 3 + dai..];
    }
    if la_term && !co_t {
        let chu = &sau[..sau.find('<').unwrap_or(sau.len())];
        ra.push_str(" data-t=\"");
        ra.push_str(chu.trim());
        ra.push('"');
    }
    ra.push_str(con);
}

fn has_ext(s: &str, duoi: &str) -> bool {
    s.rsplit_once('.').is_some_and(|(_, d)| d == duoi)
}
