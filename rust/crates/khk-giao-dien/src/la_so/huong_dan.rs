//! Lời hướng dẫn của trang Lá số, giữ nguyên chữ của `web/static/huong-dan.js` (`HELP["la-so"]`,
//! `HELP_TAB`, `HELP_DOC`, `DOC_SAI`, `DOC_Q`).

/// Một thẻ hướng dẫn: tiêu đề, các bước, câu hỏi hay gặp (hỏi, đáp).
#[derive(Debug)]
pub(crate) struct The {
    pub(crate) ma: &'static str,
    pub(crate) tieu_de: &'static str,
    pub(crate) buoc: &'static [&'static str],
    pub(crate) hoi: &'static [(&'static str, &'static str)],
}

/// Một câu sách: chữ Hán, nghĩa, chỗ trích.
pub(crate) type Cau = (&'static str, &'static str, &'static str);

pub(crate) const CACH_DUNG: The = The {
    ma: "la-so",
    tieu_de: "Cách dùng",
    buoc: &[
        "Chọn Dương lịch hoặc Âm lịch, theo ngày sinh mình biết.",
        "Gõ ngày, tháng, năm và giờ sinh. Chọn Nam hoặc Nữ.",
        "Bấm Xem lá số. Lá số hiện ngay bên dưới, kèm cách đọc.",
    ],
    hoi: &[
        (
            "Chọn Dương lịch hay Âm lịch?",
            "Chọn đúng loại lịch của ngày sinh mình nhớ. Giấy khai sinh ghi ngày dương lịch.",
        ),
        (
            "Không nhớ giờ sinh thì sao?",
            "Lá số cần giờ sinh: mỗi giờ (2 tiếng) cho ra một lá số khác. Nên hỏi người nhà cho đúng giờ.",
        ),
        (
            "Sinh từ 23 giờ tới trước 0 giờ?",
            "Giờ Tý bắt đầu từ 23 giờ. Sách có hai cách tính ngày cho giờ này, nên trang sẽ hỏi chọn một cách.",
        ),
        (
            "Tuổi trên lá số là tuổi gì?",
            "Tuổi mụ: lấy năm đang xem trừ năm sinh âm lịch, rồi cộng thêm 1.",
        ),
        (
            "Ngày sinh đã nhập có được lưu không?",
            "Chỉ được nhớ trên máy này, để lần sau khỏi gõ lại.",
        ),
    ],
};

pub(crate) const TU_VI: The = The {
    ma: "tuvi",
    tieu_de: "Cách đọc lá số Tử Vi",
    buoc: &[
        "Lá số có 12 ô, mỗi ô nói về một mảng của đời người. Đọc ô Mệnh (viền đậm) trước.",
        "Chữ đậm là sao chính. Chữ nhỏ cạnh sao cho biết sao sáng hay tối ở ô đó: Miếu sáng nhất, Hãm tối nhất.",
        "Nhãn màu Lộc, Quyền, Khoa, Kỵ tính theo năm sinh. Nhãn viền đứt tính theo năm đang xem.",
        "Số cuối ô (như 5–14) là vận 10 năm theo tuổi. Nhãn ĐH là vận đang đi, TH là năm đang xem.",
        "Chạm một ô để đọc giải thích của ô đó. Chạm chữ có gạch chấm để xem nghĩa của chữ.",
    ],
    hoi: &[],
};

pub(crate) const TU_VI_DOC: The = The {
    ma: "tuvi-doc",
    tieu_de: "Đọc theo thứ tự nào",
    buoc: &[
        "Mệnh và Thân trước.",
        "Rồi tới các ô chiếu về Mệnh và ô Phúc Đức.",
        "Kế đó là vận 10 năm đang đi.",
        "Sau cùng mới tới năm đang xem.",
    ],
    hoi: &[],
};

pub(crate) const BAT_TU: The = The {
    ma: "battu",
    tieu_de: "Cách đọc Bát Tự",
    buoc: &[
        "Bốn cột là năm, tháng, ngày, giờ sinh. Mỗi cột có 2 chữ Hán: chữ trên là can, chữ dưới là chi.",
        "Chữ trên của cột Trụ ngày là Nhật chủ, đại diện cho người xem.",
        "Tên nhỏ trên mỗi cột (như Chính Tài) cho biết chữ đó liên quan thế nào với Nhật chủ.",
        "Dưới mỗi chữ Hán là hành của chữ: Mộc, Hỏa, Thổ, Kim hoặc Thủy.",
        "Các chữ Hán nhỏ ở cuối cột là những can ẩn trong chi (tàng can).",
        "Hàng Đại vận là các vận 10 năm, vuốt ngang để xem hết. Ô có viền vàng là vận đang đi.",
        "Thẻ cuối trang là năm đang xem.",
        "Chạm tên gọi bất kỳ (như Tỷ Kiên, Lục hợp) để xem nghĩa.",
    ],
    hoi: &[],
};

pub(crate) const BAT_TU_DOC: The = The {
    ma: "battu-doc",
    tieu_de: "Đọc theo thứ tự nào",
    buoc: &[
        "Tìm Nhật chủ trước: chữ trên của cột Trụ ngày. Chữ ấy là mình.",
        "Rồi xem cột Trụ tháng. Sách gọi tháng là đề cương, cái khung của cả bảng.",
        "Đọc tên nhỏ trên từng cột (như Chính Tài) để biết chữ ấy là gì với mình.",
        "Sau cùng xem hàng Đại vận và năm đang xem. Đại vận xem chữ dưới, năm xem chữ trên.",
    ],
    hoi: &[],
};

pub(crate) const SO: The = The {
    ma: "so",
    tieu_de: "Cách đọc Sổ vận mệnh",
    buoc: &[
        "Sổ viết lại lá số Tử Vi và Bát Tự thành chữ, theo từng mục. Chạm tên mục để mở.",
        "Mục Dòng thời gian xếp các vận 10 năm của hai môn theo tuổi.",
        "Mục Lời sách trích câu sách cổ kèm bản dịch. Đó là lời sách, không phải lời đoán cho lá số này.",
    ],
    hoi: &[],
};

/// Thẻ "Dễ hiểu lầm": hỏi, đáp, câu sách.
pub(crate) const DE_HIEU_LAM: [(&str, &str, Cau); 4] = [
    (
        "Thấy một sao xấu là lo",
        "Sách dặn không xét riêng một sao. Phải xem sao ấy sáng hay tối, đi cùng sao nào, ba ô chiếu về có gì.",
        (
            "祸福不可一途而惟，吉凶不可一例而断",
            "Họa phúc không xét theo một đường, tốt xấu không đoán theo một lệ",
            "Toàn Thư, quyển 1",
        ),
    ),
    (
        "Mệnh đẹp là cả đời đẹp",
        "Lá số gốc mới là một nửa. Nửa còn lại là vận 10 năm và từng năm.",
        (
            "身命得星為要，限度遇吉為榮",
            "Mệnh, Thân được sao tốt là điều cốt yếu; vận gặp sao tốt thì vẻ vang",
            "Toàn Thư, quyển 1",
        ),
    ),
    (
        "Chỉ đọc ô Mệnh",
        "Ô nào cũng xem cùng ô đối diện và hai ô tam hợp. Chạm một ô thì bốn ô ấy sáng lên.",
        (
            "四正吉星定為貴，三方殺拱少為奇",
            "Bốn ô chính có sao tốt thì định là quý; ba phương ít sao dữ chầu về mới là đẹp",
            "Toàn Thư, quyển 1",
        ),
    ),
    (
        "Đọc xong là kết luận ngay",
        "Sách dặn xét kỹ nhiều ô rồi mới nói. Lá số để tham khảo, hiểu mình và liệu việc.",
        (
            "须要仔细参详，方可断人祸福荣辱",
            "Phải xét thật kỹ rồi mới luận được họa phúc, vinh nhục của người",
            Q3,
        ),
    ),
];

/// Lời sách của Bát Tự (Uyên Hải Tử Bình).
pub(crate) const BAT_TU_Q: [Cau; 2] = [
    (
        "月为提纲",
        "Tháng là đề cương",
        "Uyên Hải Tử Bình, bài 论月令",
    ),
    (
        "大运看支，岁君看干",
        "Đại vận xem chi, năm xem can",
        "Uyên Hải Tử Bình, bài 论大运",
    ),
];

/// Câu mở đầu bài Thiên can của Trích Thiên Tủy cho từng can ngày.
pub(crate) fn nhat_chu(can: &str) -> Option<(&'static str, &'static str)> {
    Some(match can {
        "甲" => (
            "甲木參天，脱胎要火",
            "Giáp Mộc cao ngất trời, muốn thoát thai thì cần Hỏa",
        ),
        "乙" => (
            "乙木雖柔，刲羊解牛",
            "Ất Mộc tuy mềm, vẫn xẻ được dê, mổ được trâu (chế được Mùi, Sửu)",
        ),
        "丙" => (
            "丙火猛烈，欺霜侮雪",
            "Bính Hỏa mãnh liệt, lấn sương khinh tuyết",
        ),
        "丁" => (
            "丁火柔中，內性昭融",
            "Đinh Hỏa mềm mà trung chính, tính bên trong sáng ấm",
        ),
        "戊" => (
            "戊土固重，既中且正",
            "Mậu Thổ vững nặng, vừa trung vừa chính",
        ),
        "己" => (
            "己土卑濕，中正蓄藏",
            "Kỷ Thổ thấp ẩm, trung chính mà chứa giữ",
        ),
        "庚" => (
            "庚金帶煞，剛強為最",
            "Canh Kim mang sát khí, cứng mạnh bậc nhất",
        ),
        "辛" => ("辛金軟弱，溫潤而清", "Tân Kim mềm yếu, ấm nhuận mà trong"),
        "壬" => (
            "壬水汪洋，能洩金氣",
            "Nhâm Thủy mênh mông, tiết được khí Kim",
        ),
        "癸" => (
            "癸水至弱，達於天津",
            "Quý Thủy rất yếu mà thông tới bến trời",
        ),
        _ => return None,
    })
}

/// Chỗ trích của các bước "Đọc theo thứ tự sách dặn".
pub(crate) const Q3: &str = "Toàn Thư, quyển 3";
