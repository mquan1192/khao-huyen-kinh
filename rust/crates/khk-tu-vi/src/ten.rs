//! Tên tiếng Việt và lời lưu ý, giống các bảng trong `tuvi_cli.py`.

/// Tên cung theo thứ tự [`crate::dong_co::TEN_CUNG`] (`PALACE_VI`).
pub const CUNG_VI: [&str; 12] = [
    "Mệnh",
    "Huynh Đệ",
    "Phu Thê",
    "Tử Tức",
    "Tài Bạch",
    "Tật Ách",
    "Thiên Di",
    "Nô Bộc",
    "Quan Lộc",
    "Điền Trạch",
    "Phúc Đức",
    "Phụ Mẫu",
];

/// Tràng Sinh theo thứ tự [`crate::dong_co::TRANG_SINH`] (`CHANGSHENG_VI`).
pub const TRANG_SINH_VI: [&str; 12] = [
    "Tràng Sinh",
    "Mộc Dục",
    "Quan Đới",
    "Lâm Quan",
    "Đế Vượng",
    "Suy",
    "Bệnh",
    "Tử",
    "Mộ",
    "Tuyệt",
    "Thai",
    "Dưỡng",
];

/// Tên tứ hóa theo thứ tự [`crate::dong_co::LOAI_HOA`] (`SIHUA_VI`).
pub const HOA_VI: [&str; 4] = ["Hóa Lộc", "Hóa Quyền", "Hóa Khoa", "Hóa Kỵ"];

/// Tên Cục (`BUREAU_VI`).
pub fn cuc_vi(cuc: i64) -> &'static str {
    match cuc {
        2 => "Thủy nhị cục",
        3 => "Mộc tam cục",
        4 => "Kim tứ cục",
        5 => "Thổ ngũ cục",
        _ => "Hỏa lục cục",
    }
}

/// Hành nạp âm (`NAYIN_VI`).
pub fn hanh_vi(han: &str) -> &'static str {
    match han {
        "金" => "Kim",
        "木" => "Mộc",
        "水" => "Thủy",
        "火" => "Hỏa",
        _ => "Thổ",
    }
}

/// Tên sao (`STAR_VI.get(name, name)`).
pub fn sao_vi(han: &str) -> &str {
    match han {
        "紫微" => "Tử Vi",
        "天機" => "Thiên Cơ",
        "太陽" => "Thái Dương",
        "武曲" => "Vũ Khúc",
        "天同" => "Thiên Đồng",
        "廉貞" => "Liêm Trinh",
        "天府" => "Thiên Phủ",
        "太陰" => "Thái Âm",
        "貪狼" => "Tham Lang",
        "巨門" => "Cự Môn",
        "天相" => "Thiên Tướng",
        "天梁" => "Thiên Lương",
        "七殺" => "Thất Sát",
        "破軍" => "Phá Quân",
        "文昌" => "Văn Xương",
        "文曲" => "Văn Khúc",
        "左輔" => "Tả Phù",
        "右弼" => "Hữu Bật",
        "天馬" => "Thiên Mã",
        "祿存" => "Lộc Tồn",
        "擎羊" => "Kình Dương",
        "陀羅" => "Đà La",
        "地劫" => "Địa Kiếp",
        "天空" => "Địa Không (Thiên Không — Toàn Thư)",
        "天刑" => "Thiên Hình",
        "天姚" => "Thiên Diêu",
        "龍池" => "Long Trì",
        "鳳閣" => "Phượng Các",
        "台輔" => "Thai Phụ",
        "封誥" => "Phong Cáo",
        "紅鸞" => "Hồng Loan",
        "天喜" => "Thiên Hỷ",
        "天魁" => "Thiên Khôi",
        "天鉞" => "Thiên Việt",
        "火星" => "Hỏa Tinh",
        "鈴星" => "Linh Tinh",
        _ => han,
    }
}

/// Dị bản Khôi Việt theo can năm (`KHOI_VIET_VARIANTS`): Bính, Đinh, Canh, Tân.
pub fn di_ban_khoi_viet(can: usize) -> Option<&'static str> {
    const BINH_DINH: &str = "bản chép mạng của Toàn Thư ghi Hợi, Tuất (丙丁猪狗), thay cho Hợi, Dậu của bản khắc (丙丁猪鷄, cũng là bài Thiên Ất quý nhân phổ biến)";
    match can {
        2 | 3 => Some(BINH_DINH),
        7 => Some(
            "bản chép mạng của Toàn Thư ghi ngược lại: Khôi ở Dần, Việt ở Ngọ (六辛逢虎马), thay cho Khôi ở Ngọ, Việt ở Dần của bản khắc (六辛逢馬虎)",
        ),
        6 => Some(
            "bản khác chép Ngọ, Dần (Tân Biên, theo Nhật Nguyệt), thay cho Sửu, Mùi của Toàn Thư",
        ),
        _ => None,
    }
}

/// Dị bản tứ hóa chỉ để ghi chú (`TU_HOA_VARIANTS`): Canh, Tân, Nhâm.
pub fn di_ban_tu_hoa(can: usize) -> Option<&'static str> {
    match can {
        6 => Some(
            "có ba cách hay gặp: (1) Âm Khoa, Đồng Kỵ (bản chép mạng của Toàn Thư, QMystic đang dùng); (2) Đồng Khoa, Tướng Kỵ (bản khắc của Toàn Thư, cả bài ca lẫn lá số mẫu); (3) Đồng Khoa, Âm Kỵ (sách Việt); phái Trung Châu còn dùng Phủ Khoa, Đồng Kỵ",
        ),
        8 => Some(
            "bản khác chép: Tả Phù Khoa thay cho Thiên Phủ Khoa (iztro, Nhật Nguyệt, đa số phần mềm Việt)",
        ),
        7 => Some(
            "bản khác chép: Thiên Lương Quyền thay cho Thái Dương Quyền (bản điện tử của Tân Biên, chưa so với bản in)",
        ),
        _ => None,
    }
}

/// Lưu ý tiếng Anh của engine sang tiếng Việt có mã (`ENGINE_NOTE_VI`).
const LUU_Y_ENGINE: [(&str, &str); 26] = [
    (
        "rule reproduced from digital transcription; physical scan not yet collated",
        "MENH_THAN_BAN_CHEP: cách đặt ô Mệnh và ô Thân lấy theo bản chép điện tử của Toàn Thư, chưa so với bản in",
    ),
    (
        "palace direction follows transcription phrase 男女俱從逆轉",
        "CUNG_NGHICH: 12 ô xếp theo chiều nghịch (ngược kim đồng hồ), theo câu 「男女俱從逆轉」 trong bản chép",
    ),
    (
        "Nayin table reproduced from transmitted Quanshu transcription",
        "NAP_AM_BAN_CHEP: bảng nạp âm dùng để tìm Cục lấy theo bản chép Toàn Thư đang lưu truyền",
    ),
    (
        "digital-transcription reconstruction; physical scan not yet collated",
        "TU_VI_DUNG_LAI: bảng đặt sao Tử Vi theo ngày sinh được dựng lại từ bản chép điện tử, chưa so với bản in",
    ),
    (
        "木三局 table contains a known raw-transcription defect; executable row uses cross-checked reconstruction",
        "MOC_TAM_CUC_SUA: bảng Mộc tam cục trong bản chép có chỗ chép sai; hàng dùng để tính đã được dựng lại và so chéo",
    ),
    (
        "relative offsets reproduce the Quanshu 安南北斗諸星訣 digital transcription",
        "CHINH_TINH_BAN_CHEP: các sao chính cách nhau mấy ô là theo bài 「安南北斗諸星訣」 trong bản chép Toàn Thư",
    ),
    (
        "Quanshu digital transcription: 寅/申 share palace; remaining placements mirror in paired palaces",
        "THIEN_PHU_DOI_XUNG: theo bản chép Toàn Thư, Tử Vi và Thiên Phủ ở chung một ô khi ở Dần hoặc Thân; ở các ô khác, hai sao đối xứng nhau từng cặp",
    ),
    (
        "digital transcription; physical scan not yet collated",
        "PHU_TINH_BAN_CHEP: sao phụ và tứ hóa đặt theo bản chép điện tử, chưa so với bản in",
    ),
    (
        "digital transcription; not physical-scan verified",
        "PHU_TINH_BAN_CHEP: sao phụ và tứ hóa đặt theo bản chép điện tử, chưa so với bản in",
    ),
    (
        "庚 row is witness-conflicted: 日武陰同 / 日武同陰 / 日武同相",
        "TU_HOA_CANH: tứ hóa của năm Canh mỗi bản chép một khác (日武陰同, 日武同陰, 日武同相)",
    ),
    (
        "庚 row is witness-conflicted; this profile explicitly selects 日武陰同",
        "TU_HOA_CANH: tứ hóa của năm Canh mỗi bản chép một khác; QMystic chọn 日武陰同 (Thái Dương, Vũ Khúc, Thái Âm, Thiên Đồng)",
    ),
    (
        "壬 row has a Quanji comparison lead conflict; this profile explicitly selects 梁紫府武",
        "TU_HOA_NHAM: tứ hóa của năm Nhâm khác với bản Toàn Tập; QMystic chọn 梁紫府武 (Thiên Lương, Tử Vi, Thiên Phủ, Vũ Khúc)",
    ),
    (
        "primary verse gives paired locations; star-to-branch order is not promoted here",
        "KHOI_VIET_CAP_CUNG: câu sách gốc chỉ cho biết hai ô có Khôi, Việt, chưa nói sao nào ở ô nào",
    ),
    (
        "ordered mapping comes from a secondary practitioner explanation, not scan-collated primary text",
        "KHOI_VIET_THU_CAP: sao nào ở ô nào trong cặp Khôi, Việt là theo lời giải của người đời sau, không phải nguyên văn đã so với bản in",
    ),
    (
        "primary transcription gives two starts but does not by itself formalize birth-hour advancement",
        "HOA_LINH_CUNG_KHOI: bản chép gốc chỉ cho hai ô bắt đầu của Hỏa, Linh, không nói cách đếm theo giờ sinh",
    ),
    (
        "hour advancement is a modern/secondary interpretive profile",
        "HOA_LINH_THU_CAP: cách đếm Hỏa, Linh theo giờ sinh là cách hiểu của người đời sau",
    ),
    (
        "source transcription specifies direction/adjacent palace; age-span convention is not silently inferred",
        "DAI_HAN_CHIEU: bản chép chỉ nói đại hạn đi theo chiều nào, sang ô kề nào; QMystic không tự suy thêm mỗi hạn gồm những tuổi nào",
    ),
    (
        "bureau-number start age is a common later operational profile; not asserted here as scan-collated Quanshu wording",
        "DAI_HAN_KHOI_TUOI: lấy số Cục làm tuổi bắt đầu đại hạn là cách người đời sau thường dùng; QMystic không khẳng định đó là nguyên văn Toàn Thư",
    ),
    (
        "age-1 stepping is an explicit computational indexing profile layered on the source start/direction rule",
        "TIEU_HAN_DEM: tiểu hạn mỗi tuổi đi một ô là cách đếm khi tính; ô bắt đầu và chiều đi thì theo sách",
    ),
    (
        "age-indexed 大限/小限 use explicitly named operational profiles",
        "HAN_THEO_TUOI: đại hạn, tiểu hạn (大限, 小限) tính theo tuổi bằng cách tính thông dụng, có nêu tên rõ; không phải nguyên văn sách",
    ),
    (
        "流月/流日/流時 intentionally unresolved pending witness/profile collation",
        "LUU_NGUYET_CHUA_AN: vận tháng, vận ngày, vận giờ (lưu nguyệt, lưu nhật, lưu thời: 流月, 流日, 流時) chưa tính, còn chờ so thêm các bản sách",
    ),
    (
        "leap-month handling not established for these month-dependent auxiliary operators",
        "THANG_NHUAN_PHU_TINH: sinh tháng nhuận: chưa có quy tắc cho các sao phụ đặt theo tháng, nên QMystic chưa đặt",
    ),
    (
        "leap month: month-dependent auxiliary stars left unresolved; 身命 following-month rule is not generalized",
        "THANG_NHUAN_PHU_TINH: sinh tháng nhuận: các sao phụ đặt theo tháng chưa đặt; quy tắc tính Mệnh, Thân theo tháng sau không tự áp sang các sao này",
    ),
    (
        "calendar state is not RESOLVED; natal computation must remain blocked/preliminary",
        "LICH_CHUA_CHOT: chưa xác định chắc ngày âm lịch, nên lá số mới là bản sơ bộ",
    ),
    (
        "Ziwei day-boundary profile unresolved; do not silently import BaZi convention",
        "RANH_NGAY_TU_VI: Tử Vi chưa định ngày mới bắt đầu từ lúc nào trong giờ Tý; QMystic không tự lấy quy ước của Bát Tự",
    ),
    (
        "birth-time uncertainty requires sensitivity analysis across affected double-hours",
        "GIO_SINH_CHUA_CHAC: giờ sinh chưa chắc, cần xem cả các giờ kề bên",
    ),
];

/// Lưu ý đã có mã `MÃ_LỚN: ` ở đầu (regex `^[A-Z][A-Z0-9_]{2,}: `).
fn co_ma(w: &str) -> bool {
    let Some(vt) = w.find(": ") else {
        return false;
    };
    let ma = &w.as_bytes()[..vt];
    // Regex tham lam: phần trước ": " đầu tiên phải toàn chữ hoa, số, gạch dưới.
    ma.len() >= 3
        && ma[0].is_ascii_uppercase()
        && ma[1..]
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
}

/// `note_vi`: lưu ý của engine sang tiếng Việt; lưu ý KHK tự viết (đã có mã) giữ nguyên.
pub fn luu_y_vi(w: &str) -> String {
    if co_ma(w) {
        return w.to_owned();
    }
    LUU_Y_ENGINE
        .iter()
        .find(|(en, _)| *en == w)
        .map_or_else(|| format!("ENGINE_NOTE: {w}"), |(_, vi)| (*vi).to_owned())
}

#[cfg(test)]
mod tests {
    use super::luu_y_vi;

    #[test]
    fn luu_y() {
        assert_eq!(luu_y_vi("ABC: x"), "ABC: x");
        assert_eq!(luu_y_vi("AB: x"), "ENGINE_NOTE: AB: x");
        assert!(
            luu_y_vi("hour advancement is a modern/secondary interpretive profile")
                .starts_with("HOA_LINH_THU_CAP")
        );
    }
}
