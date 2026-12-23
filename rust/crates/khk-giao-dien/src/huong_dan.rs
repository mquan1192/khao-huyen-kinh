//! Thẻ hướng dẫn của Hỏi một việc và Công cụ khác: "Cách đọc" và "Đọc theo
//! thứ tự nào" cạnh kết quả, lời sách đi kèm. Thẻ trên biểu mẫu nằm ở [`crate::giai_nghia`]. Nội dung giữ nguyên từ `huong-dan.js`.

use crate::dung_chung::{ghi_chu_gian, ma_han};
use crate::html::Html;
use crate::khung::chu_han;

/// Thẻ hướng dẫn: tiêu đề và các bước.
pub(crate) type Huong = (&'static str, &'static [&'static str]);

pub(crate) const MAI_HOA_KQ: Huong = (
    "Cách đọc quẻ",
    &[
        "Hình bên trái là quẻ chủ (lúc đầu). Hình bên phải là quẻ biến (về sau).",
        "Vạch màu đỏ là vạch động: vạch này đổi nên quẻ chủ thành quẻ biến.",
        "Thể là người hỏi, Dụng là việc hỏi. Sách xét Thể và Dụng sinh hay khắc nhau.",
        "Chạm chữ có gạch chấm để xem nghĩa.",
    ],
);

pub(crate) const KY_MON_KQ: Huong = (
    "Cách đọc bàn Kỳ Môn",
    &[
        "Chín ô là chín cung, xếp theo hướng: Nam ở trên, Bắc ở dưới. Số ở góc ô là số cung.",
        "Dòng Thiên là can của thiên bàn (bàn xoay theo giờ). Dòng Địa là can của địa bàn (bàn đứng yên).",
        "Dòng kế là sao, chữ vàng là cửa (môn), tên cạnh tên cung là thần.",
        "Nhãn Trực phù, Trực sử đánh dấu hai ô sách dặn xem trước.",
        "Dòng chữ nhỏ cuối ô là tên cách (can trên gặp can dưới). Trang chỉ gọi tên, không nói tốt xấu.",
    ],
);

pub(crate) const MAI_HOA_THU_TU: Huong = (
    "Đọc theo thứ tự nào",
    &[
        "Xem Thể và Dụng trước. Thể là mình, Dụng là việc.",
        "Rồi xem dòng Thể và Dụng: hai bên sinh nhau, khắc nhau hay hòa nhau.",
        "Kế đó xem Quẻ hỗ, phần giữa chừng của việc.",
        "Sau cùng xem Quẻ biến, phần kết của việc.",
    ],
);

pub(crate) const KY_MON_THU_TU: Huong = (
    "Đọc theo thứ tự nào",
    &[
        "Xem ô Trực phù và ô Trực sử trước. Ô Trực phù là mình, vì Trực phù luôn đi tới can giờ.",
        "Xem hai ô ấy có tên cách không (dòng chữ nhỏ cuối ô).",
        "Rồi tìm ô của việc đang hỏi: hỏi tiền bạc xem ô có Sinh môn, hỏi chức việc xem ô có Khai môn.",
        "Trong ô ấy xem cửa trước, rồi ba kỳ Ất, Bính, Đinh ở dòng Thiên, rồi tới sao.",
        "Sau cùng rà các ô còn lại.",
    ],
);

pub(crate) const LUC_HAO_THU_TU: Huong = (
    "Đọc theo thứ tự nào",
    &[
        "Đọc tên quẻ chủ và quẻ biến ở trên cùng.",
        "Tìm dòng có chữ Thế và dòng có chữ Ứng. Thế là mình, Ứng là người hoặc việc bên kia.",
        "Tìm Dụng thần, dòng ứng với điều mình hỏi. Ví dụ hỏi tiền thì tìm dòng Thê Tài.",
        "Đọc ghi chú trong ngoặc vuông cuối dòng ấy. Ghi chú cho biết tháng và ngày gieo giúp hay cản dòng đó.",
        "Dòng ghi chữ Động là vạch động. Phần sau mũi tên cho biết vạch ấy đổi thành gì.",
        "Tên sáu thần ở đầu dòng (như Thanh Long) chỉ thêm sắc thái. Sách không dùng để quyết.",
    ],
);

/// Câu sách: (nguyên văn, nghĩa, chỗ trích).
pub(crate) type LoiSach = (&'static str, &'static str, &'static str);

pub(crate) const LOI_KY_MON: [LoiSach; 7] = [
    (
        "先观符使两宫是何格局，有无生克，是否刑墓，然后搜寻其吉凶而详断之",
        "Trước xem hai cung Trực phù, Trực sử có cách gì, sinh khắc ra sao, có hình, mộ không; sau đó mới tìm điều tốt xấu khác mà đoán kỹ",
        "Kỳ Môn Độn Giáp Thống Tông, lời chú bài phú cuối sách",
    ),
    (
        "正时推占重时位，符为我兮使为配",
        "Xem theo giờ lập bàn thì trọng ô của giờ: Trực phù là mình, Trực sử là người đi cùng",
        "Kỳ Môn Độn Giáp Thống Tông",
    ),
    (
        "凡占求财，其说不一。分体用以生门主之",
        "Xem việc cầu tài, các thuyết khác nhau; chia thể dụng thì lấy Sinh môn làm chủ",
        "Kỳ Môn Độn Giáp Nguyên Linh Kinh",
    ),
    (
        "凡占升迁，以开门决之",
        "Xem việc thăng chức thì lấy Khai môn mà quyết",
        "Kỳ Môn Độn Giáp Nguyên Linh Kinh",
    ),
    (
        "选择以奇门会合为上吉。若有门无奇犹为可用，有奇无门则当另择矣",
        "Chọn giờ thì kỳ và cửa gặp nhau là tốt nhất. Có cửa không có kỳ vẫn dùng được; có kỳ không có cửa thì nên chọn giờ khác",
        "Kỳ Môn Bảo Giám, phàm lệ",
    ),
    (
        "假令凶宿得奇門，萬事皆凶不堪使",
        "Giả như sao dữ gặp kỳ và cửa, mọi việc vẫn xấu, không dùng được",
        "Yên Ba Điếu Tẩu Ca",
    ),
    (
        "吉門偶合爾三奇，萬事開三萬事宜。更合從旁加檢點，餘宮不可有微疵",
        "Cửa tốt gặp ba kỳ thì mọi việc đều nên; lại phải soát các ô bên cạnh, các ô khác không được có vết xấu",
        "Yên Ba Điếu Tẩu Ca",
    ),
];

pub(crate) const LOI_MAI_HOA: [LoiSach; 2] = [
    (
        "體卦為主，用卦為事，互卦為事之中應，變卦為事之末應",
        "Quẻ Thể là chủ, quẻ Dụng là việc; quẻ hỗ ứng vào khoảng giữa của việc, quẻ biến ứng vào lúc cuối",
        "Mai Hoa Dịch Số",
    ),
    (
        "用克體不宜，體克用則吉。用生體有進益之喜，體生用有耗失之患。體用比和，謀為吉利",
        "Dụng khắc Thể thì không nên, Thể khắc Dụng thì tốt. Dụng sinh Thể thì mừng vì được thêm, Thể sinh Dụng thì lo hao mất. Thể Dụng hòa nhau thì mưu việc tốt lành",
        "Mai Hoa Dịch Số, quyển 2",
    ),
];

/// Thẻ hướng dẫn gập được: `mo` thì mở sẵn.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "cờ hiển thị riêng lẻ, gọi ở vài chỗ"
)]
pub(crate) fn the_huong_dan(h: &mut Html, (tieu_de, buoc): Huong, mo: bool) {
    let tt: &[(&'static str, &str)] = if mo {
        &[("class", "wg hd"), ("open", "open")]
    } else {
        &[("class", "wg hd")]
    };
    h.the("details", tt, |h| {
        h.the("summary", &[], |h| {
            h.the_chu("span", &[("class", "hd-q"), ("aria-hidden", "true")], "?");
            h.chu(tieu_de);
        });
        h.the("ol", &[], |h| {
            for b in buoc {
                h.the_chu("li", &[], b);
            }
        });
    });
}

/// "Lời sách (n)": các câu nguyên văn kèm nghĩa và chỗ trích.
pub(crate) fn loi_sach(h: &mut Html, rows: &[LoiSach]) {
    h.the("details", &[("class", "hd-loi")], |h| {
        h.the_chu("summary", &[], &format!("Lời sách ({})", rows.len()));
        for (han, vi, nguon) in rows {
            h.the("blockquote", &[("class", "hd-trich")], |h| {
                h.the_chu("span", &[("lang", ma_han(han))], han);
                h.the_chu("small", &[], &format!("{vi} ({nguon})"));
                ghi_chu_gian(h, han);
            });
        }
    });
}

/// Chữ Hán chạm được, cỡ chữ thường.
pub(crate) fn han(h: &mut Html, chu: &str) {
    chu_han(h, chu, "han");
}

/// Một bước của phần "Chỉ từng bước": các phần tử cần sáng (`#id #id`), lời chỉ, câu sách kèm theo.
#[derive(Debug, Clone)]
pub(crate) struct Buoc {
    pub(crate) chi: String,
    pub(crate) loi: String,
    pub(crate) trich: Option<LoiSach>,
}

impl Buoc {
    pub(crate) fn moi(chi: &str, loi: String, trich: Option<LoiSach>) -> Self {
        Self {
            chi: chi.to_owned(),
            loi,
            trich,
        }
    }
}

/// Nút "Chỉ từng bước" và danh sách bước ẩn: `tra-cuu.js` dựng thanh chỉ dẫn từ danh sách này, làm
/// sáng các phần tử có `id` nêu ở `data-chi`.
pub(crate) fn buoc_chi(h: &mut Html, id: &str, nhan: &str, tieu_de: &str, buoc: &[Buoc]) {
    h.the("div", &[("class", "hd-nut")], |h| {
        h.the_chu(
            "button",
            &[
                ("type", "button"),
                ("class", "nut phu"),
                ("data-tung-buoc", id),
            ],
            nhan,
        );
    });
    h.the(
        "ol",
        &[
            ("id", id),
            ("class", "tb-du-lieu"),
            ("hidden", "hidden"),
            ("data-ten", tieu_de),
        ],
        |h| {
            for b in buoc {
                h.the("li", &[("data-chi", &b.chi)], |h| {
                    h.the_chu("p", &[], &b.loi);
                    if let Some((han_vb, vi, nguon)) = b.trich {
                        h.the("blockquote", &[("class", "hd-trich")], |h| {
                            h.the_chu("span", &[("lang", ma_han(han_vb))], han_vb);
                            h.the_chu("small", &[], &format!("{vi} ({nguon})"));
                            ghi_chu_gian(h, han_vb);
                        });
                    }
                });
            }
        },
    );
}
