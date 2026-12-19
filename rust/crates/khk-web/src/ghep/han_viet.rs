//! Đọc tên thần sát, quan hệ can chi (chữ Hán) ra âm Hán Việt, như `web/han_viet.py`.
//!
//! Chỉ đổi cách đọc, không giải nghĩa và không thêm thần sát. Chữ nào chưa có trong bảng thì giữ
//! nguyên chữ Hán.

use serde_json::{Value, json};

/// Âm Hán Việt của từng chữ (`CHAR`).
const CHAR: &[(char, &str)] = &[
    ('丁', "Đinh"),
    ('三', "Tam"),
    ('不', "Bất"),
    ('丑', "Sửu"),
    ('世', "Thế"),
    ('丙', "Bính"),
    ('乙', "Ất"),
    ('九', "Cửu"),
    ('事', "Sự"),
    ('五', "Ngũ"),
    ('亡', "Vong"),
    ('亥', "Hợi"),
    ('人', "Nhân"),
    ('伏', "Phục"),
    ('伐', "Phạt"),
    ('倉', "Thương"),
    ('儀', "Nghi"),
    ('元', "Nguyên"),
    ('光', "Quang"),
    ('八', "Bát"),
    ('六', "Lục"),
    ('兵', "Binh"),
    ('刑', "Hình"),
    ('剋', "Khắc"),
    ('劫', "Kiếp"),
    ('勾', "Câu"),
    ('匱', "Quỹ"),
    ('午', "Ngọ"),
    ('卯', "Mão"),
    ('危', "Nguy"),
    ('厭', "Yếm"),
    ('司', "Tư"),
    ('合', "Hợp"),
    ('吉', "Cát"),
    ('后', "Hậu"),
    ('吏', "Lại"),
    ('吠', "Phệ"),
    ('命', "Mệnh"),
    ('和', "Hòa"),
    ('咸', "Hàm"),
    ('喜', "Hỷ"),
    ('囊', "Nang"),
    ('四', "Tứ"),
    ('土', "Thổ"),
    ('地', "Địa"),
    ('坎', "Khảm"),
    ('執', "Chấp"),
    ('堂', "Đường"),
    ('墓', "Mộ"),
    ('壬', "Nhâm"),
    ('大', "Đại"),
    ('天', "Thiên"),
    ('子', "Tý"),
    ('守', "Thủ"),
    ('官', "Quan"),
    ('定', "Định"),
    ('害', "Hại"),
    ('寅', "Dần"),
    ('富', "Phú"),
    ('寶', "Bảo"),
    ('將', "Tướng"),
    ('專', "Chuyên"),
    ('對', "Đối"),
    ('小', "Tiểu"),
    ('巫', "Vu"),
    ('己', "Kỷ"),
    ('巳', "Tỵ"),
    ('平', "Bình"),
    ('庚', "Canh"),
    ('府', "Phủ"),
    ('廢', "Phế"),
    ('建', "Kiến"),
    ('往', "Vãng"),
    ('後', "Hậu"),
    ('復', "Phục"),
    ('徳', "Đức"),
    ('德', "Đức"),
    ('心', "Tâm"),
    ('忌', "Kỵ"),
    ('恩', "Ân"),
    ('戊', "Mậu"),
    ('戌', "Tuất"),
    ('成', "Thành"),
    ('招', "Chiêu"),
    ('搖', "Dao"),
    ('擊', "Kích"),
    ('支', "Chi"),
    ('收', "Thu"),
    ('日', "Nhật"),
    ('旬', "Tuần"),
    ('明', "Minh"),
    ('星', "Tinh"),
    ('時', "Thời"),
    ('普', "Phổ"),
    ('月', "Nguyệt"),
    ('期', "Kỳ"),
    ('未', "Mùi"),
    ('朱', "Chu"),
    ('武', "Vũ"),
    ('歸', "Quy"),
    ('死', "Tử"),
    ('母', "Mẫu"),
    ('比', "Tỷ"),
    ('民', "Dân"),
    ('氣', "Khí"),
    ('水', "Thủy"),
    ('池', "Trì"),
    ('滿', "Mãn"),
    ('火', "Hỏa"),
    ('災', "Tai"),
    ('焦', "Tiêu"),
    ('煞', "Sát"),
    ('牢', "Lao"),
    ('狗', "Cẩu"),
    ('玉', "Ngọc"),
    ('王', "Vương"),
    ('生', "Sinh"),
    ('用', "Dụng"),
    ('甲', "Giáp"),
    ('申', "Thân"),
    ('癸', "Quý"),
    ('白', "Bạch"),
    ('益', "Ích"),
    ('相', "Tướng"),
    ('破', "Phá"),
    ('社', "Xã"),
    ('神', "Thần"),
    ('祿', "Lộc"),
    ('禁', "Cấm"),
    ('禍', "Họa"),
    ('福', "Phúc"),
    ('空', "Không"),
    ('窮', "Cùng"),
    ('符', "Phù"),
    ('續', "Tục"),
    ('耗', "Hao"),
    ('聖', "Thánh"),
    ('臨', "Lâm"),
    ('虎', "Hổ"),
    ('虛', "Hư"),
    ('血', "Huyết"),
    ('衝', "Xung"),
    ('解', "Giải"),
    ('觸', "Xúc"),
    ('護', "Hộ"),
    ('貴', "Quý"),
    ('賊', "Tặc"),
    ('赦', "Xá"),
    ('路', "Lộ"),
    ('辛', "Tân"),
    ('辰', "Thìn"),
    ('遇', "Ngộ"),
    ('遊', "Du"),
    ('酉', "Dậu"),
    ('重', "Trùng"),
    ('金', "Kim"),
    ('閉', "Bế"),
    ('開', "Khai"),
    ('除', "Trừ"),
    ('陳', "Trần"),
    ('陽', "Dương"),
    ('隂', "Âm"),
    ('陰', "Âm"),
    ('雀', "Tước"),
    ('離', "Ly"),
    ('青', "Thanh"),
    ('願', "Nguyện"),
    ('風', "Phong"),
    ('馬', "Mã"),
    ('驛', "Dịch"),
    ('鳴', "Minh"),
    ('龍', "Long"),
    ('刃', "Nhận"),
    ('醫', "Y"),
    ('沖', "Xung"),
];

/// Âm Hán Việt của một chữ (`CHAR.get`).
pub(crate) fn chu(c: char) -> Option<&'static str> {
    CHAR.iter().find(|(k, _)| *k == c).map(|(_, v)| *v)
}

/// Tên đọc khác cách ghép từng chữ (`WHOLE`).
fn ca_cum(name: &str) -> Option<&'static str> {
    Some(match name {
        "元武" => "Huyền Vũ",
        "土王用事後" => "Thổ vượng dụng sự hậu",
        "天乙貴人" => "Thiên Ất Quý Nhân",
        "天官貴人" => "Thiên Quan Quý Nhân",
        "福星貴人" => "Phúc Tinh Quý Nhân",
        "比和" => "Tỷ hòa",
        "三合" => "Tam hợp",
        "六合" => "Lục hợp",
        "五合" => "Ngũ hợp",
        "衝命" => "Xung mệnh",
        "天剋地衝" => "Thiên khắc địa xung",
        "天比地衝" => "Thiên tỷ địa xung",
        "NEUTRAL" => "Bình thường",
        _ => return None,
    })
}

const CAN_CHI: &str = "甲乙丙丁戊己庚辛壬癸子丑寅卯辰巳午未申酉戌亥";
/// Thập nhị trực.
const TRUC: &str = "建除滿平定執破危成收開閉";

/// `read(name)`.
pub(crate) fn read(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    if let Some(v) = ca_cum(name) {
        return v.to_owned();
    }
    let cs: Vec<char> = name.chars().collect();
    if cs.len() == 2 && cs[1] == '日' {
        let head = cs[0];
        if CAN_CHI.contains(head) {
            return format!("Ngày {}", chu(head).unwrap_or_default());
        }
        if TRUC.contains(head) {
            return format!("Trực {}", chu(head).unwrap_or_default());
        }
    }
    let mut out = String::new();
    for (i, c) in cs.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        match chu(*c) {
            Some(v) => out.push_str(v),
            None => out.push(*c),
        }
    }
    out
}

/// `read()` của một giá trị JSON: chuỗi rỗng, `None` hay giá trị rỗng đọc thành `""`.
pub(crate) fn read_v(v: &Value) -> String {
    v.as_str().map_or_else(String::new, read)
}

/// `read_all(names)`.
pub(crate) fn read_all(names: &[Value]) -> Value {
    Value::Array(
        names
            .iter()
            .map(|n| json!({"han": n, "vi": read_v(n)}))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn doc_nhu_python() {
        assert_eq!(read("元武"), "Huyền Vũ");
        assert_eq!(read("甲日"), "Ngày Giáp");
        assert_eq!(read("建日"), "Trực Kiến");
        assert_eq!(read("天德合"), "Thiên Đức Hợp");
        assert_eq!(read("天X"), "Thiên X");
        assert_eq!(read(""), "");
    }
}
