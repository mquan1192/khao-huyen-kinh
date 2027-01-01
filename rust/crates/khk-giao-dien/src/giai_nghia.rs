//! Thẻ "Hướng dẫn và giải nghĩa" của mọi trang và mọi công cụ: đây là gì, cách dùng, đọc kết quả, từ hay gặp.
//! Mỗi tính năng mới phải có một thẻ (test `moi_trang_co_the_huong_dan` của khk-web kiểm từng trang).

use crate::html::Html;

/// Nội dung một thẻ. Phần nào để trống thì không in.
#[derive(Debug)]
pub(crate) struct GiaiNghia {
    /// Mã của tính năng (`data-gn`).
    pub(crate) ma: &'static str,
    /// Đây là gì, cho người chưa biết môn này.
    pub(crate) la_gi: &'static str,
    /// Cách dùng, từng bước.
    pub(crate) dung: &'static [&'static str],
    /// Cách đọc kết quả.
    pub(crate) doc: &'static [&'static str],
    /// Từ hay gặp: (từ, nghĩa).
    pub(crate) tu: &'static [(&'static str, &'static str)],
    /// Câu hỏi hay gặp: (hỏi, đáp).
    pub(crate) hoi: &'static [(&'static str, &'static str)],
}

/// Dựng thẻ, gập sẵn.
pub(crate) fn the(h: &mut Html, g: &GiaiNghia) {
    h.the("details", &[("class", "wg gn"), ("data-gn", g.ma)], |h| {
        h.the("summary", &[], |h| {
            h.the_chu("span", &[("class", "gn-q"), ("aria-hidden", "true")], "?");
            h.chu("Hướng dẫn và giải nghĩa");
        });
        h.the("div", &[("class", "gn-luoi")], |h| {
            muc(h, "Đây là gì", |h| {
                h.the_chu("p", &[], g.la_gi);
            });
            danh_sach(h, "ol", "Cách dùng", g.dung);
            danh_sach(h, "ul", "Đọc kết quả", g.doc);
            if !g.tu.is_empty() {
                muc(h, "Từ hay gặp", |h| {
                    h.the("dl", &[], |h| {
                        for (tu, nghia) in g.tu {
                            h.the("div", &[], |h| {
                                h.the_chu("dt", &[], tu);
                                h.the_chu("dd", &[], nghia);
                            });
                        }
                    });
                });
            }
            if !g.hoi.is_empty() {
                muc(h, "Câu hỏi hay gặp", |h| {
                    for (hoi, dap) in g.hoi {
                        h.the("details", &[("class", "gn-hoi")], |h| {
                            h.the_chu("summary", &[], hoi);
                            h.the_chu("p", &[], dap);
                        });
                    }
                });
            }
        });
    });
}

fn muc(h: &mut Html, ten: &str, noi_dung: impl FnOnce(&mut Html)) {
    h.the("section", &[], |h| {
        h.the_chu("h2", &[], ten);
        noi_dung(h);
    });
}

/// `kieu` là `ol` cho các bước theo thứ tự, `ul` cho các điều ngang nhau.
fn danh_sach(h: &mut Html, kieu: &'static str, ten: &str, dong: &[&str]) {
    if dong.is_empty() {
        return;
    }
    muc(h, ten, |h| {
        h.the(kieu, &[], |h| {
            for d in dong {
                h.the_chu("li", &[], d);
            }
        });
    });
}

pub(crate) const TRANG_CHU: GiaiNghia = GiaiNghia {
    ma: "trang-chu",
    la_gi: "Trang chủ cho biết hôm nay theo lịch xưa: ngày âm, giờ tốt, tiết khí, và các bảng của giờ này. Sáu ô ở trên mở sáu mục chính.",
    dung: &[
        "Muốn xem về mình thì mở Lá số. Sắp làm việc lớn thì mở Chọn ngày. Phân vân một việc thì mở Hỏi một việc.",
        "Chạm một giờ trên vòng tròn để xem giờ đó là hoàng đạo hay hắc đạo.",
        "Chạm chữ có gạch chấm hoặc chữ Hán để xem nghĩa.",
    ],
    doc: &[
        "Các ô Tứ trụ, Kỳ Môn đổi theo giờ, mỗi giờ xưa dài 2 tiếng.",
        "Những ô này nói về giờ hiện tại, không nói về riêng người xem.",
    ],
    tu: &[
        (
            "Can chi",
            "Cách gọi năm, tháng, ngày, giờ bằng hai chữ, ví dụ Giáp Tý. Đủ 60 cặp thì lặp lại.",
        ),
        ("Tứ trụ", "Bốn cặp can chi của năm, tháng, ngày, giờ."),
        (
            "Tiết khí",
            "24 mốc thời tiết trong năm, tính theo Mặt Trời, như Lập Xuân, Hạ Chí.",
        ),
        (
            "Hoàng đạo, hắc đạo",
            "Sách chia 12 thần: sáu thần tốt là hoàng đạo, sáu thần còn lại là hắc đạo.",
        ),
    ],
    hoi: &[],
};

pub(crate) const LA_SO: GiaiNghia = GiaiNghia {
    ma: "la-so",
    la_gi: "Lá số là bảng lập từ ngày giờ sinh. Người xưa đọc bảng này để nói về tính cách và từng giai đoạn của một người. Trang có hai môn: Tử Vi và Bát Tự.",
    dung: &[
        "Chọn Dương lịch hoặc Âm lịch, theo ngày sinh mình biết.",
        "Gõ ngày, tháng, năm và giờ sinh, hoặc bấm biểu tượng lịch để chọn. Không nhớ giờ thì chọn Không rõ giờ sinh.",
        "Chọn Nam hoặc Nữ rồi bấm Xem lá số. Lá số hiện ngay bên dưới, kèm cách đọc.",
    ],
    doc: &[
        "Mới xem lần đầu thì đọc Tử Vi trước, bắt đầu từ ô Mệnh.",
        "Bấm nút Chỉ từng bước trên lá số để trang dẫn đi từng ô.",
        "Trang giải nghĩa từng chữ theo sách, không đoán tương lai.",
    ],
    tu: &[
        (
            "Tử Vi",
            "Cách xem số bằng một lá số 12 ô, lập từ ngày giờ sinh âm lịch.",
        ),
        (
            "Bát Tự",
            "Cách xem số bằng 8 chữ can chi của năm, tháng, ngày, giờ sinh.",
        ),
        (
            "Sổ vận mệnh",
            "Hai lá số viết lại thành chữ, đọc như một cuốn sổ và tải về được.",
        ),
        (
            "Ô Mệnh",
            "Ô nói về chính người xem: tính tình, nền tảng cả đời.",
        ),
        (
            "Đại vận, đại hạn",
            "Một chặng 10 năm của đời người. Bát Tự gọi là đại vận, Tử Vi gọi là đại hạn.",
        ),
    ],
    hoi: &[
        (
            "Chọn Dương lịch hay Âm lịch?",
            "Chọn đúng loại lịch của ngày sinh mình nhớ. Giấy khai sinh ghi ngày dương lịch.",
        ),
        (
            "Không nhớ giờ sinh thì sao?",
            "Chọn Không rõ giờ sinh để xem Bát Tự với ba trụ năm, tháng, ngày. Tử Vi và Sổ vận mệnh phải có giờ sinh, vì mỗi giờ (2 tiếng) cho ra một lá số khác. Chỉ nhớ khoảng giờ thì bấm biểu tượng đồng hồ rồi chọn canh giờ.",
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

pub(crate) const CHON_NGAY: GiaiNghia = GiaiNghia {
    ma: "chon-ngay",
    la_gi: "Người xưa chọn ngày cho việc lớn bằng cách xem ngày đó có thần tốt hay thần xấu cho việc ấy, và có xung với tuổi người làm không. Trang xét từng ngày theo sách Hiệp Kỷ Biện Phương Thư.",
    dung: &[
        "Chọn việc, rồi chọn cả năm hoặc một khoảng ngày.",
        "Nhập ngày sinh dương lịch của người chính, như cô dâu hoặc chủ nhà. Bấm Thêm người nếu có người khác.",
        "Bấm Tìm ngày hợp. Chạm một ngày trên lịch để xem lý do và giờ tốt.",
    ],
    doc: &[
        "9–10 là Rất hợp, 7–8 là Hợp, 5–6 là Khá, 3–4 là Cân nhắc, 0–2 là Tránh.",
        "Điểm chỉ để dễ so các ngày với nhau, không phải phần trăm may rủi.",
        "Kim Lâu, Hoang Ốc, Tam Tai là tục Việt, báo riêng và không cộng vào điểm.",
    ],
    tu: &[
        (
            "Thần sát",
            "Tên các thần tốt, thần xấu mà sách gắn cho từng ngày.",
        ),
        (
            "Xung tuổi",
            "Chi của ngày đối với chi năm sinh, như ngày Tý xung tuổi Ngọ.",
        ),
        (
            "Kim Lâu",
            "Tục tránh cưới hỏi, làm nhà vào năm tuổi mụ chia 9 dư 1, 3, 6 hoặc 8.",
        ),
        (
            "Tuổi mụ",
            "Tuổi tính theo âm lịch: lấy năm đang xem trừ năm sinh, rồi cộng thêm 1.",
        ),
    ],
    hoi: &[],
};

pub(crate) const LICH: GiaiNghia = GiaiNghia {
    ma: "lich",
    la_gi: "Lịch này ghi ngày dương kèm ngày âm và những điều sách xưa gắn cho ngày đó. Trước đây người ta xem lịch vạn niên trên giấy để biết các điều này.",
    dung: &[
        "Chọn tháng và năm rồi bấm Xem, hoặc mở cả năm.",
        "Chạm một ngày để xem chi tiết ở bảng bên cạnh hoặc bên dưới.",
        "Đã có việc cụ thể thì bấm Chọn ngày cho một việc.",
    ],
    doc: &[
        "Số lớn là ngày dương, số nhỏ là ngày âm.",
        "Chấm màu cho biết ngày hoàng đạo, ngày có tiết khí và ngày kỵ dân gian. Màu nào nghĩa gì ghi ngay dưới lịch.",
        "Một ngày có cả điều tốt lẫn điều xấu là thường. Tốt hay xấu còn tùy việc định làm.",
    ],
    tu: &[
        (
            "Hoàng đạo, hắc đạo",
            "Sách chia 12 thần: sáu thần tốt là hoàng đạo, sáu thần còn lại là hắc đạo.",
        ),
        (
            "Trực",
            "Mười hai tên như Kiến, Trừ, Mãn, xoay vòng theo ngày. Mỗi trực hợp một số việc.",
        ),
        ("Sao", "Một trong 28 sao luân phiên, mỗi ngày một sao."),
        (
            "Nạp âm",
            "Tên hành của mỗi cặp can chi, ví dụ Giáp Tý, Ất Sửu là Hải Trung Kim (vàng trong biển).",
        ),
        (
            "Tam Nương, Nguyệt Kỵ",
            "Những ngày âm lịch dân gian tránh làm việc lớn hoặc đi xa.",
        ),
    ],
    hoi: &[],
};

pub(crate) const VAN_KHAN: GiaiNghia = GiaiNghia {
    ma: "van-khan",
    la_gi: "Văn khấn là lời thưa với ông bà, thần linh khi cúng. Trang có bài khấn cho từng lễ, kèm đồ cần sắm và thứ tự làm, theo lối miền Nam.",
    dung: &[
        "Chọn nhóm lễ rồi chạm tên lễ.",
        "Điền tên người khấn, nơi ở và ngày cúng. Bài khấn tự thay vào chỗ trống.",
        "Lúc khấn, mở chế độ đọc toàn màn hình cho chữ to, hoặc in ra giấy.",
    ],
    doc: &[
        "Nhà có lệ riêng thì theo lệ nhà.",
        "Mỗi lễ có ghi chỗ miền Bắc, miền Trung làm khác.",
    ],
    tu: &[
        ("Gia tiên", "Ông bà, tổ tiên đã mất của nhà mình."),
        ("Hương linh", "Người đã mất được cúng trong lễ."),
        ("Tín chủ", "Người đứng ra cúng, đọc bài khấn."),
        ("Hóa vàng", "Đốt giấy tiền, vàng mã sau khi cúng xong."),
    ],
    hoi: &[],
};

pub(crate) const PHONG_THUY: GiaiNghia = GiaiNghia {
    ma: "phong-thuy",
    la_gi: "Phong thủy là cách người xưa xét nơi ở: nhà quay hướng nào, quanh nhà có gì, trong nhà đặt ra sao. Trang so căn nhà với lời sách, từng điều một.",
    dung: &[
        "Chọn lối vào: Đang chọn nhà để so 2 đến 3 căn, hoặc Nhà đang ở.",
        "Chạm tên một bước để mở, điền từ bước 1 xuống bước 5. Dòng chữ nhỏ dưới tên bước cho biết đã điền gì.",
        "Bước 2: đứng trong nhà, nhìn thẳng ra cửa chính, đo độ bằng la bàn rồi gõ vào ô. Độ sát ranh hai sơn thì đo lại vài chỗ.",
    ],
    doc: &[
        "Thẻ Kết luận ở trên cùng tóm tắt căn nhà.",
        "Bước 5 kể đủ từng điều; chạm một dòng để xem lời sách và cách sửa.",
        "Các phái có khi nói khác nhau. Trang ghi tên sách của từng điều và không cộng điểm.",
    ],
    tu: &[
        (
            "Tọa, hướng",
            "Tọa là phía sau lưng nhà, hướng là phía mặt nhà nhìn ra.",
        ),
        ("Sơn", "Một trong 24 phần của la bàn, mỗi phần 15 độ."),
        (
            "Bát Trạch",
            "Xem hướng nhà theo năm sinh: tìm cung mệnh, rồi xem 8 hướng tốt hay xấu.",
        ),
        (
            "Đông tứ, Tây tứ",
            "Hai nhóm người theo cung mệnh, mỗi nhóm hợp bốn hướng.",
        ),
        (
            "Huyền Không",
            "Một phái phong thủy xét nhà theo thời vận: nhà xây năm nào thì sao của vận đó bay quanh nhà.",
        ),
        (
            "Thước cửa",
            "Thước đo cửa chia 8 cung tốt xấu; đo cửa cho rơi vào cung tốt.",
        ),
    ],
    hoi: &[(
        "Lựa chọn có được lưu không?",
        "Lựa chọn chỉ lưu trên máy này.",
    )],
};

pub(crate) const TU_DIEN: GiaiNghia = GiaiNghia {
    ma: "tu-dien",
    la_gi: "Nơi tra nghĩa mọi từ lạ và chữ Hán có trên trang, viết bằng lời thường.",
    dung: &[
        "Gõ từ vào ô tìm, có dấu hay không dấu đều được.",
        "Chưa biết tìm gì thì mở từng nhóm để đọc.",
        "Ở các trang khác, chạm chữ có gạch chấm là thấy nghĩa ngay, không cần qua đây.",
    ],
    doc: &["Câu đầu là lời thường. Dòng nhỏ bên dưới là nghĩa theo sách, kèm tên sách."],
    tu: &[],
    hoi: &[],
};

pub(crate) const MAI_HOA: GiaiNghia = GiaiNghia {
    ma: "mai-hoa",
    la_gi: "Mai Hoa là cách lập quẻ từ giờ hỏi hoặc từ một con số. Quẻ là hình sáu vạch, sách dùng để ví với tình thế của việc.",
    dung: &[
        "Nghĩ một việc cụ thể rồi gõ vào ô Việc muốn xem.",
        "Ô Lúc khởi quẻ đã điền sẵn giờ hiện tại. Bấm Tính.",
    ],
    doc: &[
        "Xem Thể và Dụng sinh nhau hay khắc nhau. Sách nói Dụng sinh Thể thì mừng, Dụng khắc Thể thì không nên.",
        "Quẻ hỗ nói phần giữa chừng, quẻ biến nói phần kết.",
        "Trang ghi điều sách nói, không nói việc thành hay hỏng.",
    ],
    tu: &[
        ("Thể", "Nửa quẻ không có vạch động, đại diện cho người hỏi."),
        ("Dụng", "Nửa quẻ có vạch động, đại diện cho việc được hỏi."),
        (
            "Vạch động",
            "Vạch đổi từ âm sang dương hoặc ngược lại, làm quẻ chủ thành quẻ biến.",
        ),
        (
            "Sinh, khắc",
            "Hành này nuôi hành kia là sinh, chế hành kia là khắc. Ví dụ nước nuôi cây, nước dập lửa.",
        ),
    ],
    hoi: &[],
};

pub(crate) const LUC_HAO: GiaiNghia = GiaiNghia {
    ma: "luc-hao",
    la_gi: "Lục Hào là cách xem một việc bằng quẻ gieo: gieo sáu lần, mỗi lần được một vạch (hào), xếp từ dưới lên.",
    dung: &[
        "Gõ việc muốn xem. Ô Lúc gieo quẻ đã điền sẵn giờ hiện tại.",
        "Bấm Gieo bằng ba đồng xu cho đủ sáu lần, hoặc tự gieo rồi ghi sáu số 6, 7, 8, 9 từ hào dưới cùng lên.",
        "Chọn Dụng thần. Theo sách: hỏi tiền là Thê Tài, hỏi công việc là Quan Quỷ, hỏi nhà cửa, giấy tờ là Phụ Mẫu. Chưa chắc thì để trống.",
    ],
    doc: &[
        "Tìm dòng Thế (mình), dòng Ứng (bên kia) và dòng Dụng thần (việc đang hỏi).",
        "Ghi chú cuối dòng cho biết ngày và tháng gieo giúp hay cản dòng đó.",
        "Trang ghi điều sách nói, không nói việc thành hay hỏng.",
    ],
    tu: &[
        (
            "Hào",
            "Một vạch của quẻ. Vạch liền là dương, vạch đứt là âm.",
        ),
        (
            "Lục thân",
            "Năm tên gọi của các vạch như Thê Tài, Quan Quỷ, mỗi tên chỉ một loại việc hoặc người.",
        ),
        (
            "Tuần không",
            "Hai chi không có mặt trong tuần mười ngày chứa ngày gieo. Vạch gặp chi này coi như tạm vắng.",
        ),
        ("Ứng kỳ", "Những ngày sách cho là việc có thể xảy ra."),
    ],
    hoi: &[],
};

pub(crate) const LUC_NHAM: GiaiNghia = GiaiNghia {
    ma: "luc-nham",
    la_gi: "Lục Nhâm xem một việc từ ngày giờ lúc hỏi. Không cần gieo xu hay chọn số.",
    dung: &[
        "Gõ việc muốn xem. Ô Lúc hỏi đã điền sẵn giờ hiện tại, bấm Tính.",
        "Muốn đủ sáu bước đọc thì mở Tùy chọn, điền năm sinh và giới tính người hỏi.",
    ],
    doc: &[
        "Kết quả có bàn 12 cung và sáu bước đọc. Bước nào cũng kèm câu sách để đối chiếu.",
        "Đọc lần lượt từ bước 1. Ba truyền ở bước 3 và 4 là phần chính: việc khởi, đi tới đâu, kết ra sao.",
        "Trang ghi điều sách nói, không nói việc thành hay hỏng.",
    ],
    tu: &[
        (
            "Bốn khóa",
            "Bốn cặp chữ lấy từ ngày hỏi. Hai cặp đầu nói về người hỏi, hai cặp sau nói về việc.",
        ),
        (
            "Tam truyền",
            "Ba chữ nối nhau: đầu việc, giữa việc, kết việc.",
        ),
        (
            "Thiên tướng",
            "Mười hai vị như Quý Nhân, Bạch Hổ, mỗi vị chỉ một loại người hoặc việc.",
        ),
    ],
    hoi: &[],
};

pub(crate) const BAM_NHANH: GiaiNghia = GiaiNghia {
    ma: "bam-nhanh",
    la_gi: "Bấm nhanh là Tiểu Lục Nhâm, cách đếm trên đốt ngón tay của người xưa. Hợp với việc nhỏ cần biết ngay, như có nên ghé hay không, đồ mất ở đâu.",
    dung: &["Gõ việc muốn xem rồi bấm Tính. Giờ hỏi đã điền sẵn."],
    doc: &[
        "Kết quả là một trong sáu cung, kèm lời sách của cung đó.",
        "Chỉ có một sách chép phép này, nên xem cho biết.",
    ],
    tu: &[(
        "Sáu cung",
        "Đại An, Lưu Liên, Tốc Hỷ, Xích Khẩu, Tiểu Cát, Không Vong.",
    )],
    hoi: &[],
};

pub(crate) const TAM_THUC: GiaiNghia = GiaiNghia {
    ma: "tam-thuc",
    la_gi: "Tam Thức là ba phép lớn của người xưa: Kỳ Môn, Thái Ất và Lục Nhâm. Lục Nhâm nằm ở trang Hỏi một việc. Ở đây có Kỳ Môn, Thái Ất, và thêm Thất Chính.",
    dung: &[
        "Chọn một phép ở ô Thức.",
        "Kỳ Môn và Thất Chính cần thời điểm; Thái Ất chỉ cần năm.",
        "Muốn xem thử thì bấm Điền ví dụ.",
    ],
    doc: &[
        "Kỳ Môn cho ra bàn chín ô. Xem ô có nhãn Trực phù và ô có nhãn Trực sử trước.",
        "Trang lập bàn theo sách và ghi nguồn, không đoán việc tốt xấu.",
    ],
    tu: &[
        (
            "Kỳ Môn",
            "Bàn chín ô theo giờ, xưa dùng để chọn lúc và chọn hướng đi.",
        ),
        (
            "Thái Ất",
            "Bàn theo năm, xưa dùng để xem việc chung của cả nước.",
        ),
        (
            "Thất Chính",
            "Vị trí Mặt Trời, Mặt Trăng và năm hành tinh trên trời lúc đó.",
        ),
        (
            "Tám cửa",
            "Hưu, Sinh, Thương, Đỗ, Cảnh, Tử, Kinh, Khai: tám cửa của bàn Kỳ Môn, xoay theo giờ.",
        ),
    ],
    hoi: &[],
};

pub(crate) const LICH_TIET_KHI: GiaiNghia = GiaiNghia {
    ma: "lich-tiet-khi",
    la_gi: "Trang này tra lịch theo tiết khí, phần nền của Bát Tự. Chỉ cần xem ngày tháng thì dùng mục Lịch.",
    dung: &[
        "Chọn việc ở ô Tra: tứ trụ của một thời điểm, 24 tiết khí của một năm, hoặc số ngày tới tiết để tính tuổi khởi vận 10 năm.",
        "Gõ thời điểm hoặc năm tùy việc đã chọn, rồi bấm Tính.",
    ],
    doc: &["Giờ tính theo múi giờ ở Tùy chọn, để sẵn là giờ Việt Nam."],
    tu: &[
        (
            "Tiết khí",
            "24 mốc thời tiết trong năm, tính theo Mặt Trời, như Lập Xuân, Hạ Chí.",
        ),
        ("Khởi vận", "Tuổi bắt đầu vận 10 năm đầu tiên của Bát Tự."),
    ],
    hoi: &[],
};

pub(crate) const THE_CO_THU: GiaiNghia = GiaiNghia {
    ma: "the-co-thu",
    la_gi: "Mỗi thẻ là một câu chép từ sách cổ về một sao Tử Vi hoặc một tên của Bát Tự. Dùng khi muốn biết trang dựa vào câu nào.",
    dung: &[
        "Chọn một sao của Tử Vi hoặc một tên của Bát Tự (thập thần, can ngày, tháng sinh).",
        "Bấm Tra.",
    ],
    doc: &[
        "Mỗi thẻ có câu nguyên văn chữ Hán, bản dịch và chỗ trích (sách, quyển, bài).",
        "Bản dịch là bản máy dịch, chưa có người hiệu đính; luôn đọc kèm nguyên văn.",
    ],
    tu: &[(
        "Thập thần",
        "Mười tên gọi cho biết một chữ đứng thế nào với Nhật chủ: cùng hành, sinh ra, khắc, hay được sinh.",
    )],
    hoi: &[],
};

pub(crate) const HOP_TUOI: GiaiNghia = GiaiNghia {
    ma: "hop-tuoi",
    la_gi: "Người xưa so năm sinh của hai người trước khi cưới hoặc làm ăn chung. Mỗi sách so một cách, nên trang ghi riêng từng cách.",
    dung: &[
        "Chọn Cưới hỏi hoặc Làm ăn.",
        "Gõ ngày sinh và chọn Nam hoặc Nữ cho từng người, rồi bấm Xem hợp tuổi.",
    ],
    doc: &[
        "Mỗi cách cho một mức: hợp, trung bình hoặc kỵ. Các cách ra khác nhau là thường.",
        "Có sách cổ bác phép hợp hôn. Kết quả là để biết lệ xưa, không phải lý do để bỏ một cuộc hôn nhân.",
    ],
    tu: &[
        (
            "Cung mệnh",
            "Một trong tám quẻ, tính từ năm sinh và nam hay nữ.",
        ),
        (
            "Nạp âm",
            "Tên hành của mỗi cặp can chi, ví dụ Giáp Tý, Ất Sửu là Hải Trung Kim (vàng trong biển).",
        ),
        (
            "Lục hợp, lục xung",
            "Hai chi hợp đôi là lục hợp, hai chi đối nhau là lục xung.",
        ),
    ],
    hoi: &[],
};

pub(crate) const NHAC_NGAY: GiaiNghia = GiaiNghia {
    ma: "nhac-ngay",
    la_gi: "Lịch điện thoại chỉ có ngày dương, nên dễ quên rằm, giỗ. Trang đổi các ngày âm đó sang ngày dương và tạo một tệp lịch để điện thoại tự nhắc.",
    dung: &[
        "Chọn loại ngày cần nhắc. Giỗ thì gõ tên và ngày âm lịch.",
        "Chọn giờ nhắc và số năm, rồi bấm Tải lịch nhắc.",
        "Mở tệp vừa tải để thêm vào lịch. Cách làm trên iPhone và Android có ở cuối trang.",
    ],
    doc: &["Bấm Xem trước để thấy các ngày dương sẽ được nhắc trước khi tải."],
    tu: &[
        ("Mùng 1, rằm", "Ngày đầu tháng và ngày 15 âm lịch."),
        ("Giỗ", "Ngày mất của người thân, tính theo âm lịch."),
    ],
    hoi: &[],
};

pub(crate) const GIAI_MONG: GiaiNghia = GiaiNghia {
    ma: "giai-mong",
    la_gi: "Tra xem sách Chu Công Giải Mộng ghi gì về điều đã mơ thấy. Sách rất cổ, nên nhiều câu nói chuyện quan tước, nhà cửa thời xưa.",
    dung: &[
        "Gõ một hai chữ nói đúng điều đã thấy, ví dụ rắn, răng, nước.",
        "Chưa rõ gõ gì thì chạm một chữ gợi ý, hoặc xem theo mục của sách.",
    ],
    doc: &[
        "Phần trước là điều mơ thấy, phần sau là điều sách ghi.",
        "Hai câu gần giống nhau có khi nói ngược nhau. Sách chép vậy, xem cho biết.",
    ],
    tu: &[],
    hoi: &[],
};

pub(crate) const DIEM_LA: GiaiNghia = GiaiNghia {
    ma: "diem-la",
    la_gi: "Người xưa coi máy mắt, ù tai, hắt hơi là điềm báo, và đoán theo giờ xảy ra.",
    dung: &[
        "Chọn giờ xảy ra ở ô Xảy ra lúc nào.",
        "Bấm vào điều vừa gặp.",
    ],
    doc: &[
        "Kết quả là một câu của sách cho đúng giờ đó.",
        "Bị nhiều lần hoặc kéo dài thì nên đi khám.",
    ],
    tu: &[],
    hoi: &[],
};

pub(crate) const KHUON_MAT: GiaiNghia = GiaiNghia {
    ma: "khuon-mat",
    la_gi: "Sách tướng chia khuôn mặt thành nhiều vùng, mỗi vùng ứng với một tuổi hoặc một mặt của đời sống. Trang này là bản đồ để tra: đọc sách tướng gặp tên một vùng thì biết nó ở đâu, hoặc xem năm nay sách nhìn vào chỗ nào trên mặt.",
    dung: &[
        "Nhập năm sinh âm lịch để thấy vùng của năm nay. Sinh trước Tết thì lùi một năm.",
        "Kéo thanh tuổi, hoặc chạm một điểm trên mặt.",
        "Chọn xem theo Tuổi hoặc 12 cung, và chọn Nam hoặc Nữ.",
    ],
    doc: &[
        "Vùng sáng lên là chỗ sách gán cho tuổi mụ đang chọn.",
        "Trang không nhận ảnh và không đoán người đẹp xấu, giàu nghèo.",
    ],
    tu: &[
        (
            "12 cung",
            "Mười hai vùng, mỗi vùng nói về một việc như tiền của, anh em, công danh.",
        ),
        (
            "Ấn Đường",
            "Chỗ giữa hai đầu lông mày, sách gọi là cung Mệnh.",
        ),
        (
            "Tuổi mụ",
            "Tuổi tính theo âm lịch: lấy năm đang xem trừ năm sinh, rồi cộng thêm 1.",
        ),
    ],
    hoi: &[],
};

pub(crate) const NANG_GIO: GiaiNghia = GiaiNghia {
    ma: "nang-gio",
    la_gi: "Nắng và gió thật ở từng hướng nhà, tính từ số liệu thời tiết ba năm 2022–2024, đặt cạnh lời sách Bát Trạch về hướng đó.",
    dung: &[
        "Chọn thành phố rồi chọn hướng mặt nhà.",
        "Bấm Chạy một ngày để xem mặt trời đi quanh nhà.",
    ],
    doc: &[
        "Nắng chiều càng nhiều thì nhà càng nóng. Gió mùa nóng càng nhiều thì nhà càng dễ mát.",
        "Phần Đo được và phần Sách nói có khi trái nhau. Trang để cả hai, không chọn thay.",
    ],
    tu: &[
        ("W/m²", "Sức nắng chiếu lên mỗi mét vuông tường ở một lúc."),
        (
            "kWh/m²",
            "Tổng lượng nắng mỗi mét vuông tường nhận, cộng cả năm.",
        ),
        (
            "Đông tứ, Tây tứ",
            "Hai nhóm người theo cung mệnh, mỗi nhóm hợp bốn hướng.",
        ),
    ],
    hoi: &[],
};

pub(crate) const PHIEU_NHA: GiaiNghia = GiaiNghia {
    ma: "phieu-nha",
    la_gi: "Danh sách những điều nên kiểm khi đi xem nhà, chọn vì có ảnh hưởng tới sức khỏe và an toàn.",
    dung: &[
        "Tới nhà, làm theo dòng hướng dẫn dưới mỗi điều.",
        "Chọn Ổn, Cần hỏi hoặc Không ổn.",
        "Mở Vì sao để đọc lý do và lời sách cổ về cùng điều đó.",
    ],
    doc: &["Điều nào Không ổn thì hỏi chủ nhà cách sửa trước khi quyết."],
    tu: &[],
    hoi: &[],
};

pub(crate) const NGHIEN_CUU: GiaiNghia = GiaiNghia {
    ma: "nghien-cuu",
    la_gi: "Những nghiên cứu đã thử kiểm thuật số hoặc đo ảnh hưởng của nhà ở tới sức khỏe, kể lại ngắn gọn kèm nguồn.",
    dung: &[
        "Đọc từng thẻ. Bấm tên nguồn để mở bài gốc.",
        "Thử chấm đoạn mô tả tính cách để thấy vì sao lời chung chung hay nghe đúng.",
    ],
    doc: &[
        "Nghiên cứu thấy hai điều đi cùng nhau, chưa chắc điều này gây ra điều kia.",
        "Thanh càng dài thì con số càng chưa chắc.",
    ],
    tu: &[
        (
            "Tỉ số chênh (OR)",
            "Số so khả năng mắc bệnh giữa hai nhóm. Bằng 1 là như nhau, lớn hơn 1 là nhóm đang xét mắc nhiều hơn.",
        ),
        (
            "Khoảng tin cậy 95%",
            "Khoảng mà con số thật nhiều khả năng nằm trong đó.",
        ),
        ("Đoán mò", "Mức đúng khi chọn bừa, dùng làm mốc để so."),
    ],
    hoi: &[],
};

pub(crate) const THU_MU: GiaiNghia = GiaiNghia {
    ma: "thu-mu",
    la_gi: "Phép thử xem lá số Tử Vi có tả đúng mình hơn lá số của người khác không, khi không biết lời nào là của mình.",
    dung: &[
        "Nên thử trước khi xem lá số, để không biết trước câu trả lời.",
        "Nhập ngày giờ sinh, làm đủ 12 câu, rồi bấm chấm.",
    ],
    doc: &[
        "Chọn bừa trúng trung bình 2,4 câu trên 12. Hơn mức này nhiều mới đáng để ý.",
        "Một người làm một lần thì vẫn có thể do may.",
    ],
    tu: &[(
        "Thử mù",
        "Cách thử giấu đáp án, để mong muốn của người thử không làm lệch kết quả.",
    )],
    hoi: &[],
};

pub(crate) const VE: GiaiNghia = GiaiNghia {
    ma: "ve",
    la_gi: "Trang này nói QMystic tính theo sách nào, đã đọc tới đâu và có những mục nào.",
    dung: &[
        "Bấm một mục ở phần Trong trang có gì để mở mục đó.",
        "Trong Thư tịch, bấm tên môn để lọc sách. Bấm tên sách để mở bản gốc.",
        "Chữ nhỏ quá thì bật Chữ to ở góc trên. Màn hẹp thì mở nút bánh răng trước.",
    ],
    doc: &[
        "Trang nào cũng có thẻ Hướng dẫn và giải nghĩa như thẻ này.",
        "Chạm vào chữ có gạch chấm để xem nghĩa. Mọi thuật ngữ đều có trong Từ điển.",
        "Kết quả là lời sách xưa để tham khảo. Việc sức khỏe, tiền bạc, pháp lý thì hỏi người có chuyên môn.",
    ],
    tu: &[],
    hoi: &[],
};
