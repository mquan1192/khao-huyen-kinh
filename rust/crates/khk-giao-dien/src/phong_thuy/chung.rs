//! Hàm và bảng dùng chung của màn Phong thủy: đọc trường JSON, định dạng số kiểu Việt, tám cung,
//! nhãn sao, ghi chú "Suy luận" của công cụ.

use serde_json::Value;

use super::quet;
use crate::html::Html;
use crate::khung::{chu_han, thuat_ngu};

/// Chuỗi của trường `k` (rỗng nếu không có).
pub(super) fn s<'v>(v: &'v Value, k: &str) -> &'v str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

/// Số nguyên của trường `k` (0 nếu không có).
pub(super) fn n(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or_default()
}

/// Số thực của trường `k` (0 nếu không có).
pub(super) fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or_default()
}

/// Cờ của trường `k`.
pub(super) fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

/// Mảng của trường `k` (rỗng nếu không có).
pub(super) fn ds<'v>(v: &'v Value, k: &str) -> &'v [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Có trường `k` khác `null`.
pub(super) fn co(v: &Value, k: &str) -> bool {
    v.get(k).is_some_and(|x| !x.is_null())
}

/// Số thực dạng ngắn nhất, dấu phẩy thập phân (`183,5`).
pub(super) fn so_thuc(x: f64) -> String {
    format!("{x}").replace('.', ",")
}

/// Độ la bàn: `183,5°` (như `ptDeg` của bản cũ).
pub(super) fn do_(x: f64) -> String {
    format!("{}°", so_thuc(x))
}

/// Làm tròn một chữ số thập phân, dấu phẩy (như `ptNum` của bản cũ).
pub(super) fn so1(x: f64) -> String {
    so_thuc((x * 10.0).round() / 10.0)
}

/// Tám cung theo thứ tự Bắc, Đông Bắc, Đông… (thuận chiều kim đồng hồ khi Bắc ở trên).
pub(crate) const CUNG: [&str; 8] = ["坎", "艮", "震", "巽", "離", "坤", "兌", "乾"];

/// Tên Việt của cung.
pub(super) fn cung_vi(g: &str) -> &'static str {
    match g {
        "坎" => "Khảm",
        "艮" => "Cấn",
        "震" => "Chấn",
        "巽" => "Tốn",
        "離" => "Ly",
        "坤" => "Khôn",
        "兌" => "Đoài",
        "乾" => "Càn",
        _ => "",
    }
}

/// Phương của cung.
pub(super) fn phuong(g: &str) -> &'static str {
    match g {
        "坎" => "Bắc",
        "艮" => "Đông Bắc",
        "震" => "Đông",
        "巽" => "Đông Nam",
        "離" => "Nam",
        "坤" => "Tây Nam",
        "兌" => "Tây",
        "乾" => "Tây Bắc",
        _ => "",
    }
}

/// Hành (chữ Hán) → tên Việt.
pub(super) fn hanh_vi(h: &str) -> &'static str {
    match h {
        "木" => "Mộc",
        "火" => "Hỏa",
        "土" => "Thổ",
        "金" => "Kim",
        "水" => "Thủy",
        _ => "",
    }
}

/// Hành của cung.
pub(super) fn cung_hanh(g: &str) -> &'static str {
    match g {
        "坎" => "水",
        "離" => "火",
        "震" | "巽" => "木",
        "乾" | "兌" => "金",
        "坤" | "艮" => "土",
        _ => "",
    }
}

/// Lưới chín ô, Nam ở trên (戴九履一).
pub(super) const NIEN_LAYOUT: [&str; 9] = ["巽", "離", "坤", "震", "中", "兌", "艮", "坎", "乾"];

/// Tên chín sao theo số.
pub(super) const SAO9: [&str; 9] = [
    "Nhất Bạch",
    "Nhị Hắc",
    "Tam Bích",
    "Tứ Lục",
    "Ngũ Hoàng",
    "Lục Bạch",
    "Thất Xích",
    "Bát Bạch",
    "Cửu Tử",
];

/// Lời sách tóm cho ngũ hành sao với phương.
pub(super) fn ket_vi(k: &str) -> &'static str {
    match k {
        "tot" => "sách nói tốt",
        "xau" => "sách nói xấu",
        "tron_khong" => "sách nói tốt trước, xấu sau",
        _ => "",
    }
}

/// Vì sao có cách sửa.
pub(super) fn vi_sao(w: &str) -> &str {
    match w {
        "sao_xau" => "cửa hoặc chỗ ở rơi vào sao xấu",
        "bep_tot" => "bếp ở phương sao tốt",
        "khac_nhom" => "hai người khác nhóm",
        "the_dat" => "thế đất quanh nhà",
        "noi_hinh" => "hình thế trong nhà",
        "the_nuoc" => "thế nước quanh nhà",
        x => x,
    }
}

/// Tên mục từ điển của sao Bát Trạch (`Thiên Ất` có nghĩa riêng ở Bát Trạch).
pub(super) fn sao_tu_dien(vi: &str) -> &str {
    if vi == "Thiên Ất" {
        "Thiên Ất (Bát Trạch)"
    } else {
        vi
    }
}

/// Thuật ngữ có trong từ điển thì gạch chấm, không có thì in chữ thường.
pub(super) fn thuat(h: &mut Html, ten: &str, chu: &str) {
    if quet::co_muc(ten) {
        thuat_ngu(h, ten, chu);
    } else {
        h.chu(chu);
    }
}

/// Câu chữ Hán chạm để xem âm và nghĩa.
pub(super) fn han(h: &mut Html, chu: &str) {
    if !chu.is_empty() {
        chu_han(h, chu, "han pt-han");
    }
}

/// Đoạn chữ có tự tìm thuật ngữ (gạch chấm lần đầu của mỗi thuật ngữ trong đoạn).
pub(super) fn doan_quet(h: &mut Html, the: &'static str, lop: &str, chu: &str) {
    let tt: Vec<(&'static str, &str)> = if lop.is_empty() {
        vec![]
    } else {
        vec![("class", lop)]
    };
    h.the(the, &tt, |h| quet::quet(h, chu));
}

/// Ghi chú của công cụ: tách phần "(Cách hiểu của trang…)" / "(Giả định…)" ở cuối câu cho dễ thấy.
pub(super) fn ghi_chu(h: &mut Html, list: &[Value]) {
    if list.is_empty() {
        return;
    }
    h.the("details", &[("class", "pt-notes")], |h| {
        h.the_chu("summary", &[], "Ghi chú và cách hiểu của trang");
        h.the("ul", &[], |h| {
            for x in list {
                let x = x.as_str().unwrap_or_default();
                h.the("li", &[], |h| match tach_suy_luan(x) {
                    Some((dau, cuoi)) => {
                        h.chu(dau);
                        h.the_chu("em", &[], cuoi);
                    }
                    None => {
                        h.chu(x);
                    }
                });
            }
        });
    });
}

/// `"… (Cách hiểu của trang …)"` ở cuối câu → (phần đầu, chữ trong ngoặc).
fn tach_suy_luan(x: &str) -> Option<(&str, &str)> {
    let t = x.trim_end();
    let trong = t.strip_suffix(')')?;
    let mo = trong.rfind('(')?;
    let ben_trong = &trong[mo + 1..];
    if ben_trong.contains(')') {
        return None;
    }
    (ben_trong.starts_with("Cách hiểu của trang") || ben_trong.starts_with("Giả định"))
        .then(|| (&x[..mo], ben_trong))
}

/// Nhãn nhỏ (chữ in hoa nhỏ ở đầu thẻ).
pub(super) fn nhan(h: &mut Html, chu: &str) {
    h.the_chu("span", &[("class", "pt-lbl")], chu);
}

/// Dòng gợi ý (chữ mờ).
pub(super) fn goi_y(h: &mut Html, chu: &str) {
    h.the_chu("p", &[("class", "pt-hint")], chu);
}

/// Dòng gợi ý có tự tìm thuật ngữ.
pub(super) fn goi_y_quet(h: &mut Html, chu: &str) {
    doan_quet(h, "p", "pt-hint", chu);
}

/// Thẻ Kết luận khi chưa có năm sinh của chủ nhà.
pub(super) fn kl_trong(h: &mut Html) {
    nhan(h, "Kết luận");
    goi_y(h, "Điền năm sinh của chủ nhà ở bước 1 để có kết luận.");
    h.the("p", &[("class", "pt-hint")], |h| {
        h.chu("Xét theo ");
        thuat(h, "Bát Trạch", "Bát Trạch");
        h.chu(" ");
        han(h, "八宅");
        h.chu(" của sách Dương Trạch Thập Thư ");
        han(h, "陽宅十書");
        h.chu(".");
    });
}

/// Nhãn sao tốt / xấu; `sao` có `vi` và `tot` như trong kết quả của API.
pub(super) fn sao_nhan(h: &mut Html, sao: &Value) {
    let vi = s(sao, "vi");
    let lop = if b(sao, "tot") {
        "pt-star tot"
    } else {
        "pt-star xau"
    };
    h.the("span", &[("class", lop)], |h| thuat(h, sao_tu_dien(vi), vi));
}

#[cfg(test)]
mod tests {
    use super::{do_, so1, tach_suy_luan};

    #[test]
    fn so_kieu_viet() {
        assert_eq!(do_(183.0), "183°");
        assert_eq!(do_(183.5), "183,5°");
        assert_eq!(so1(77.04), "77");
        assert_eq!(so1(28.46), "28,5");
    }

    #[test]
    fn suy_luan() {
        assert_eq!(
            tach_suy_luan("Câu (Cách hiểu của trang.)"),
            Some(("Câu ", "Cách hiểu của trang."))
        );
        assert_eq!(tach_suy_luan("Câu (xkbf quyển 8)"), None);
    }
}
