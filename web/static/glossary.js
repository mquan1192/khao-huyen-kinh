/* Chú giải ⓘ: một câu ngắn cho mỗi thuật ngữ, chạm mới hiện, không thêm chữ lên trang.
   Chỉ giải nghĩa thuật ngữ (là gì, tính thế nào), không phán cát hung. Nguồn: tên sách trong sổ nguồn KHK.
   Tự gắn ⓘ vào các chỗ có thuật ngữ sau mỗi lần vẽ kết quả; trang #tu-dien liệt kê toàn bộ. */
"use strict";

const SV = "Tử Vi Đẩu Số Tân Biên (sách Việt)";
const TM = "Tam Mệnh Thông Hội";
const TS = "Tử Vi Đẩu Số Toàn Thư", UH = "Uyên Hải Tử Bình", HK = "Hiệp Kỷ Biện Phương Thư",
  MH = "Mai Hoa Dịch Số", TB = "Tăng San Bốc Dịch", KM = "Kỳ Môn Độn Giáp", LI = "Lịch tiết khí", TV = "Tục dân gian Việt";

// [nhóm, thuật ngữ, giải nghĩa, nguồn, (tên khác…)]
const GLOSS_ROWS = [
  // ----- Các môn -----
  ["Môn", "Chữ Hán", "Chạm vào chữ Hán trên trang để xem âm Hán Việt và nghĩa ngắn của chữ. Chỉ giải nghĩa chữ, không luận tốt xấu. Bảng đầy đủ ở cuối trang Từ điển.", "tự điển Hán Việt thông dụng", "Hán tự"],
  ["Môn", "Tử Vi Đẩu Số", "Lập lá số 12 cung từ năm, tháng, ngày, giờ sinh âm lịch, an chính tinh, phụ tinh, tứ hóa để xem cả đời và từng vận.", TS, "Tử Vi"],
  ["Môn", "Bát Tự", "Bốn trụ can chi của năm, tháng, ngày, giờ sinh (8 chữ); xét ngũ hành, thập thần quanh can ngày.", UH, "Bát Tự (Tử Bình)", "Tử Bình", "Tứ Trụ"],
  ["Môn", "Lục Hào", "Gieo 6 hào thành quẻ, gắn can chi (nạp giáp), lục thân, lục thần rồi xét theo ngày tháng gieo.", TB, "Dịch bốc"],
  ["Môn", "Mai Hoa Dịch Số", "Khởi quẻ nhanh từ thời điểm hoặc con số, xét quan hệ ngũ hành giữa quẻ Thể và quẻ Dụng.", MH, "Mai Hoa"],
  ["Môn", "Trạch Nhật", "Chọn ngày giờ cho từng việc theo thần sát của ngày, tháng và xung hợp với tuổi người làm.", HK, "Chọn ngày"],
  ["Môn", "Tam Thức", "Ba phép lớn của thuật số cổ: Kỳ Môn Độn Giáp, Thái Ất, Lục Nhâm (KHK có Kỳ Môn, Thái Ất, Thất Chính).", KM],
  ["Môn", "Kỳ Môn Độn Giáp", "Bày 9 cung theo giờ: cửu tinh, bát môn, bát thần, can thiên bàn và địa bàn.", KM, "Kỳ Môn"],
  ["Môn", "Sổ vận mệnh", "Sổ gộp lá số Tử Vi, Bát Tự, lời sách và nhật ký sự kiện của một người để đối chiếu theo thời gian.", "KHK", "Sổ vận mệnh cá nhân"],
  ["Môn", "Lịch tiết khí", "Tra 24 tiết khí, tứ trụ của một thời điểm, số ngày tới tiết để khởi đại vận.", LI],
  // ----- Lịch -----
  ["Lịch", "Can chi", "Cặp 10 thiên can và 12 địa chi ghép thành chu kỳ 60, dùng gọi năm, tháng, ngày, giờ.", LI],
  ["Lịch", "Tiết khí", "24 mốc theo vị trí Mặt Trời, cách nhau 15°; Bát Tự và Trạch Nhật đổi tháng theo 12 tiết.", LI],
  ["Lịch", "Lập Xuân", "Tiết đầu năm (khoảng 4/2 dương lịch): trụ năm Bát Tự đổi tại đây, không phải ở Tết.", LI],
  ["Lịch", "Canh giờ", "Một ngày chia 12 giờ theo 12 chi, mỗi giờ 2 tiếng; giờ Tý từ 23:00 đến 00:59.", LI, "Giờ Tý"],
  ["Lịch", "Ngũ hành", "Năm hành Mộc, Hỏa, Thổ, Kim, Thủy, sinh khắc lẫn nhau; mỗi can chi thuộc một hành.", UH],
  ["Lịch", "Lịch vạn niên", "Lịch tra từng ngày: dương lịch, âm lịch, can chi, tiết khí, trực, thần hoàng đạo, giờ hoàng đạo. Chỉ ghi ngày ấy có gì, không chọn ngày thay.", "KHK"],
  ["Lịch", "Âm lịch", "Lịch theo tuần trăng: mùng 1 là ngày không trăng, năm nhuận có 13 tháng. KHK tính theo giờ Việt Nam nên đôi khi lệch một ngày so với lịch Trung Quốc.", LI],
  ["Lịch", "Giao tiết", "Ngày có một tiết khí rơi vào. Can chi tháng đổi từ đúng giờ ấy; KHK xét tháng của ngày lúc 12 giờ, lịch in thường tính cả ngày theo tháng mới.", LI, "Ngày giao tiết"],
  ["Lịch", "Tuổi mụ", "Tuổi tính theo âm lịch: năm xem trừ năm sinh âm lịch rồi cộng 1.", TV],
  // ----- Tử Vi: cung -----
  ["Tử Vi", "Mệnh", "Cung gốc của lá số, an theo tháng và giờ sinh; xem bản thân, tính cách, căn bản cả đời.", TS],
  ["Tử Vi", "Thân", "Cung an theo tháng và giờ sinh, ở cùng một trong sáu cung; xem bản thân về sau.", TS, "Thân cư"],
  ["Tử Vi", "Phụ Mẫu", "Cung cha mẹ, bề trên.", TS],
  ["Tử Vi", "Phúc Đức", "Cung phúc phần, đời sống tinh thần, họ hàng.", TS],
  ["Tử Vi", "Điền Trạch", "Cung nhà cửa, đất đai.", TS],
  ["Tử Vi", "Quan Lộc", "Cung công việc, sự nghiệp.", TS],
  ["Tử Vi", "Nô Bộc", "Cung bạn bè, người giúp việc, người dưới.", TS],
  ["Tử Vi", "Thiên Di", "Cung đi xa, ra ngoài, quan hệ bên ngoài.", TS],
  ["Tử Vi", "Tật Ách", "Cung sức khỏe, bệnh tật.", TS],
  ["Tử Vi", "Tài Bạch", "Cung tiền bạc, cách kiếm và giữ tiền.", TS],
  ["Tử Vi", "Tử Tức", "Cung con cái.", TS],
  ["Tử Vi", "Phu Thê", "Cung vợ chồng.", TS],
  ["Tử Vi", "Huynh Đệ", "Cung anh chị em.", TS],
  ["Tử Vi", "Ngũ hành cục", "Cục của lá số Tử Vi (Thủy 2, Mộc 3, Kim 4, Thổ 5, Hỏa 6) theo can chi cung Mệnh; định chỗ sao Tử Vi và tuổi khởi đại hạn.", TS],
  ["Tử Vi", "Chính tinh", "14 sao chính an theo vị trí Tử Vi và Thiên Phủ; phụ tinh là các sao còn lại.", TS, "Phụ tinh"],
  ["Tử Vi", "Tứ hóa", "Bốn sao biến thành Lộc, Quyền, Khoa, Kỵ theo can năm sinh (hoặc can của vận, năm).", TS, "Tứ hóa năm sinh"],
  ["Tử Vi", "Tứ hóa lưu niên", "Tứ hóa theo can của năm xem, dùng cùng bảng với tứ hóa năm sinh; trên lá số vẽ viền đứt. Toàn Thư không có bài riêng, đây là cách thông dụng (sách an lưu Lộc, Dương, Đà cùng kiểu).", TS, "Lưu niên tứ hóa"],
  ["Tử Vi", "° dị bản", "Thiên Khôi, Thiên Việt, Hỏa Tinh, Linh Tinh: bản chép Toàn Thư chỉ cho cặp cung, chưa nói sao nào ở cung nào. Dấu ° là an theo cách thông dụng (Khôi Việt theo câu quyết cũ; Hỏa Linh đếm thuận theo giờ sinh). Sách Việt có cách an khác.", TS, "Dị bản", "Thiên Khôi", "Thiên Việt", "Hỏa Tinh", "Linh Tinh"],
  ["Tử Vi", "Lộc", "Hóa Lộc: sao được hóa Lộc theo can năm, sách xem là chủ tài lộc, thuận lợi.", TS, "Hóa Lộc"],
  ["Tử Vi", "Quyền", "Hóa Quyền: sao được hóa Quyền theo can năm, chủ quyền hành.", TS, "Hóa Quyền"],
  ["Tử Vi", "Khoa", "Hóa Khoa: sao được hóa Khoa theo can năm, chủ danh tiếng, học hành.", TS, "Hóa Khoa"],
  ["Tử Vi", "Hóa Kỵ", "Sao bị hóa Kỵ theo can năm, chủ trở ngại, vướng mắc.", TS],
  ["Tử Vi", "Độ sáng", "Bảy bậc Miếu, Vượng, Đắc địa, Lợi ích, Bình hòa, Bất đắc địa, Hãm theo cung sao đứng.", TS, "Miếu", "Vượng", "Đắc địa", "Lợi ích", "Bình hòa", "Bất đắc địa", "Hãm", "Độ sáng theo bảng Toàn Thư"],
  ["Tử Vi", "Đại hạn", "Vận 10 năm, khởi từ cung Mệnh theo số cục, đi thuận hay nghịch theo âm dương nam nữ.", TS, "ĐH", "ĐH đại hạn"],
  ["Tử Vi", "Tiểu hạn", "Vận từng năm, khởi theo chi năm sinh, mỗi năm một cung.", TS, "TH"],
  ["Tử Vi", "Thái Tuế", "Cung mang chi của năm đang xem.", TS, "TT"],
  ["Tử Vi", "Lưu niên", "Các sao, tứ hóa an theo can chi của năm đang xem.", TS],
  ["Tử Vi", "Tràng Sinh", "Vòng 12 giai đoạn (Tràng Sinh, Mộc Dục, Quan Đới, Lâm Quan, Đế Vượng, Suy, Bệnh, Tử, Mộ, Tuyệt, Thai, Dưỡng) an theo cục.", TS, "Mộc Dục", "Quan Đới", "Lâm Quan", "Đế Vượng", "Suy", "Bệnh", "Mộ", "Tuyệt", "Thai", "Dưỡng"],
  ["Tử Vi", "Tuần", "Tuần trung không vong: hai cung trống của tuần giáp chứa can chi năm sinh (tuần Giáp Tý trống Tuất, Hợi...). Sách nói Hóa Khoa ngại gặp.", TS, "Tuần Trung"],
  ["Tử Vi", "Triệt", "Triệt lộ không vong: hai cung an theo can năm sinh (Giáp Kỷ ở Thân Dậu, Ất Canh ở Ngọ Mùi...). Sách nói Thiên Mã rất kỵ gặp, Hóa Khoa cũng ngại.", TS, "Triệt Lộ"],
  ["Tử Vi", "Mệnh chủ", "Sao chủ của Mệnh, định theo chi cung Mệnh (Mệnh ở Tý là Tham Lang, ở Ngọ là Phá Quân...).", TS],
  ["Tử Vi", "Thân chủ", "Sao chủ của Thân, định theo chi năm sinh. Tuổi Tý, Ngọ nguyên văn gộp Hỏa Linh, không tách, nên KHK để ngỏ.", TS],
  ["Tử Vi", "Vòng Bác Sĩ", "12 sao khởi từ cung Lộc Tồn; dương nam, âm nữ đi thuận, âm nam, dương nữ đi nghịch.", TS, "Đủ sao"],
  ["Tử Vi", "Bác Sĩ", "Đầu vòng Bác Sĩ, đồng cung Lộc Tồn. Sách: chủ thông minh (博士聰明).", TS],
  ["Tử Vi", "Lực Sĩ", "Vòng Bác Sĩ. Sách: chủ quyền (力士權).", TS],
  ["Tử Vi", "Thanh Long (sao)", "Vòng Bác Sĩ. Sách: chủ việc vui (青龍喜氣).", TS],
  ["Tử Vi", "Tiểu Hao", "Vòng Bác Sĩ. Sách: chủ hao tiền (小耗錢).", TS],
  ["Tử Vi", "Tướng Quân", "Vòng Bác Sĩ. Sách: chủ uy vũ (將軍威武).", TS],
  ["Tử Vi", "Tấu Thư", "Vòng Bác Sĩ. Sách: chủ phúc (奏書福).", TS],
  ["Tử Vi", "Phi Liêm", "Vòng Bác Sĩ. Sách: chủ lẻ loi (蜚廉主孤).", TS],
  ["Tử Vi", "Hỷ Thần", "Vòng Bác Sĩ. Sách: việc mừng (喜神延).", TS],
  ["Tử Vi", "Bệnh Phù", "Vòng Bác Sĩ. Sách: mang bệnh (病符帶疾).", TS],
  ["Tử Vi", "Đại Hao", "Vòng Bác Sĩ. Sách: hao tán của tổ (耗退祖).", TS],
  ["Tử Vi", "Phục Binh", "Vòng Bác Sĩ. Sách: dính khẩu thiệt (伏兵官府口舌纏).", TS],
  ["Tử Vi", "Quan Phủ", "Cuối vòng Bác Sĩ. Sách: dính khẩu thiệt (伏兵官府口舌纏).", TS],
  ["Tử Vi", "Thiên Thương", "Luôn ở cung Nô Bộc. Sách gọi là thần hư hao; đại hạn, tiểu hạn gặp mà không có sao tốt thì kỵ.", TS],
  ["Tử Vi", "Thiên Sứ", "Luôn ở cung Tật Ách. Sách gọi là thần truyền sứ; hạn gặp cùng sao xấu thì kỵ.", TS],
  ["Tử Vi", "Tam Thai", "An theo ngày sinh, khởi mùng 1 tại Tả Phù, đi thuận. Sách kể cùng Tả Hữu, Xương Khúc khi luận người thông minh, quý hiển.", TS],
  ["Tử Vi", "Bát Tọa", "An theo ngày sinh, khởi mùng 1 tại Hữu Bật, đi nghịch. Sách kể cùng Tam Thai, Tả Hữu khi luận quý hiển.", TS],
  ["Tử Vi", "Thiên Khốc", "An theo chi năm sinh, khởi Tý tại Ngọ đi nghịch. Sách xếp là ác diệu, chủ buồn phiền; ở Sửu, Mão, Thân thì đỡ.", TS],
  ["Tử Vi", "Thiên Hư", "An theo chi năm sinh, khởi Tý tại Ngọ đi thuận. Sách xếp cùng Thiên Khốc là ác diệu, chủ buồn phiền.", TS],
  ["Tử Vi", "Giải Thần", "An theo chi năm sinh, khởi Tý tại Tuất đi nghịch (trùng cung Phượng Các). Toàn Thư chỉ cho cách an, không luận riêng.", TS],
  ["Tử Vi", "ᵛ sách Việt", "Sao không có bài an trong Toàn Thư cho lá số gốc; an theo sách Việt (Tử Vi Đẩu Số Tân Biên). KHK chưa đối chiếu bản in.", SV, "Sách Việt"],
  ["Tử Vi", "Vòng Thái Tuế", "12 sao an theo chi năm sinh, đi thuận từ cung mang chi năm sinh. Toàn Thư chỉ an Tang Môn, Bạch Hổ, Điếu Khách, Quan Phù theo năm đang xem.", SV],
  ["Tử Vi", "Thái Tuế (sao)", "Đầu vòng Thái Tuế: ở cung mang chi năm sinh.", SV],
  ["Tử Vi", "Thiếu Dương", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 2.", SV],
  ["Tử Vi", "Tang Môn", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 3.", SV],
  ["Tử Vi", "Thiếu Âm", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 4.", SV],
  ["Tử Vi", "Quan Phù", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 5.", SV],
  ["Tử Vi", "Tử Phù", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 6.", SV],
  ["Tử Vi", "Tuế Phá", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 7, đối cung Thái Tuế.", SV],
  ["Tử Vi", "Long Đức", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 8.", SV],
  ["Tử Vi", "Bạch Hổ (sao)", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 9.", SV],
  ["Tử Vi", "Phúc Đức (sao)", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 10. Khác cung Phúc Đức.", SV],
  ["Tử Vi", "Điếu Khách", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 11.", SV],
  ["Tử Vi", "Trực Phù (sao)", "Vòng Thái Tuế (theo chi năm sinh, đi thuận): cung thứ 12.", SV],
  ["Tử Vi", "Thiên Đức (sao)", "An theo chi năm sinh: năm Tý ở Dậu, đi thuận. Toàn Thư an sao này theo năm đang xem.", SV],
  ["Tử Vi", "Nguyệt Đức (sao)", "An theo chi năm sinh: năm Tý ở Tỵ, đi thuận. Toàn Thư an sao này theo năm đang xem.", SV],
  ["Tử Vi", "Thiên Không", "Sao của sách Việt, ở cung liền sau cung Thái Tuế theo chiều thuận. Khác sao 天空 của Toàn Thư, ở KHK ghi là Địa Không.", SV],
  ["Tử Vi", "Cô Thần", "An theo chi năm sinh: Hợi Tý Sửu ở Dần; Dần Mão Thìn ở Tỵ; Tỵ Ngọ Mùi ở Thân; Thân Dậu Tuất ở Hợi.", SV],
  ["Tử Vi", "Quả Tú", "An theo chi năm sinh: Hợi Tý Sửu ở Tuất; Dần Mão Thìn ở Sửu; Tỵ Ngọ Mùi ở Thìn; Thân Dậu Tuất ở Mùi.", SV],
  ["Tử Vi", "Đào Hoa", "An theo tam hợp chi năm sinh: Thân Tý Thìn ở Dậu; Tỵ Dậu Sửu ở Ngọ; Dần Ngọ Tuất ở Mão; Hợi Mão Mùi ở Tý.", SV],
  ["Tử Vi", "Hoa Cái", "An theo tam hợp chi năm sinh: Thân Tý Thìn ở Thìn; Tỵ Dậu Sửu ở Sửu; Dần Ngọ Tuất ở Tuất; Hợi Mão Mùi ở Mùi.", SV],
  ["Tử Vi", "Kiếp Sát", "An theo tam hợp chi năm sinh: Thân Tý Thìn ở Tỵ; Tỵ Dậu Sửu ở Dần; Dần Ngọ Tuất ở Hợi; Hợi Mão Mùi ở Thân.", SV],
  ["Tử Vi", "Phá Toái", "An theo chi năm sinh: Tý Ngọ Mão Dậu ở Tỵ; Thìn Tuất Sửu Mùi ở Sửu; Dần Thân Tỵ Hợi ở Dậu.", SV],
  ["Tử Vi", "Thiên Quan (sao)", "An theo can năm sinh: Giáp Mùi, Ất Thìn, Bính Tỵ, Đinh Dần, Mậu Mão, Kỷ Dậu, Canh Hợi, Tân Dậu, Nhâm Tuất, Quý Ngọ.", SV],
  ["Tử Vi", "Thiên Phúc", "An theo can năm sinh: Giáp Dậu, Ất Thân, Bính Tý, Đinh Hợi, Mậu Mão, Kỷ Dần, Canh Ngọ, Tân Tỵ, Nhâm Ngọ, Quý Tỵ.", SV],
  ["Tử Vi", "Lưu Hà", "An theo can năm sinh: Giáp Dậu, Ất Tuất, Bính Mùi, Đinh Thìn, Mậu Tỵ, Kỷ Ngọ, Canh Thân, Tân Mão, Nhâm Hợi, Quý Dần. Sách Trung Hoa đổi chỗ Đinh và Canh.", SV],
  ["Tử Vi", "Thiên Trù", "An theo can năm sinh: Giáp Tỵ, Ất Ngọ, Bính Tý, Đinh Tỵ, Mậu Ngọ, Kỷ Thân, Canh Dần, Tân Ngọ, Nhâm Dậu, Quý Tuất. Can Quý sách Trung Hoa ở Hợi.", SV],
  ["Tử Vi", "Lưu Niên Văn Tinh", "An theo can năm sinh: Giáp Tỵ, Ất Ngọ, Bính Thân, Đinh Dậu, Mậu Thân, Kỷ Dậu, Canh Hợi, Tân Tý, Nhâm Dần, Quý Mão.", SV],
  ["Tử Vi", "Thiên La", "Luôn ở cung Thìn.", SV],
  ["Tử Vi", "Địa Võng", "Luôn ở cung Tuất.", SV],
  ["Tử Vi", "Thiên Tài (sao)", "Lấy cung Mệnh làm năm Tý, đếm thuận tới chi năm sinh.", SV],
  ["Tử Vi", "Thiên Thọ", "Lấy cung Thân làm năm Tý, đếm thuận tới chi năm sinh.", SV],
  ["Tử Vi", "Quốc Ấn", "Từ cung Lộc Tồn đếm thuận tới cung thứ 9.", SV],
  ["Tử Vi", "Đường Phù", "Từ cung Lộc Tồn đếm nghịch tới cung thứ 8.", SV],
  ["Tử Vi", "Ân Quang", "Lấy cung Văn Xương làm mùng 1, đếm thuận tới ngày sinh rồi lùi một cung.", SV],
  ["Tử Vi", "Thiên Quý", "Lấy cung Văn Khúc làm mùng 1, đếm nghịch tới ngày sinh rồi lùi một cung. Sách Trung Hoa đếm thuận.", SV],
  ["Tử Vi", "Thiên Y", "An theo tháng sinh: tháng Giêng ở Sửu, đi thuận (cùng cung Thiên Diêu).", SV],
  ["Tử Vi", "Thiên Giải", "An theo tháng sinh: tháng Giêng ở Thân, đi thuận.", SV],
  ["Tử Vi", "Địa Giải", "An theo tháng sinh: tháng Giêng ở Mùi, đi thuận.", SV],
  ["Tử Vi", "Đẩu Quân", "Lấy cung Thái Tuế làm tháng Giêng, đếm nghịch tới tháng sinh, rồi từ đó đếm thuận tới giờ sinh.", SV],
  ["Tử Vi", "Tử Vi (sao)", "Đế tinh; sách nói hóa khí là Tôn (tôn quý).", TS],
  ["Tử Vi", "Thiên Cơ", "Hóa khí là Thiện; chủ mưu trí, biến động.", TS],
  ["Tử Vi", "Thái Dương", "Hóa khí là Quý; chủ quan lộc, nam giới, cha.", TS],
  ["Tử Vi", "Vũ Khúc", "Hóa khí là Tài; tài tinh.", TS],
  ["Tử Vi", "Thiên Đồng", "Hóa khí là Phúc; phúc tinh.", TS],
  ["Tử Vi", "Liêm Trinh", "Hóa khí là Tù; sao nhiều biến tính theo sao đi cùng.", TS],
  ["Tử Vi", "Thiên Phủ", "Lệnh tinh, chủ kho, giữ của.", TS],
  ["Tử Vi", "Thái Âm", "Hóa khí là Phú; chủ điền trạch, nữ giới, mẹ.", TS],
  ["Tử Vi", "Tham Lang", "Hóa khí là Đào Hoa; chủ ham muốn, giao tiếp.", TS],
  ["Tử Vi", "Cự Môn", "Hóa khí là Ám; chủ thị phi, ăn nói.", TS],
  ["Tử Vi", "Thiên Tướng", "Hóa khí là Ấn; ấn tinh.", TS],
  ["Tử Vi", "Thiên Lương", "Hóa khí là Ấm; chủ che chở, thọ.", TS],
  ["Tử Vi", "Thất Sát", "Tướng tinh; chủ quyết liệt.", TS],
  ["Tử Vi", "Phá Quân", "Hóa khí là Hao; chủ phá cũ, hao tán.", TS],
  // ----- Bát Tự -----
  ["Bát Tự", "Trụ", "Một cặp can (trên) chi (dưới) của năm, tháng, ngày hoặc giờ.", UH, "Trụ năm", "Trụ tháng", "Trụ ngày", "Trụ giờ"],
  ["Bát Tự", "Nhật chủ", "Can của trụ ngày, đại diện cho người đó; mọi thập thần tính từ đây.", UH, "Nhật nguyên"],
  ["Bát Tự", "Nguyệt lệnh", "Chi tháng sinh, cho biết hành nào đang vượng theo mùa.", UH],
  ["Bát Tự", "Tàng can", "Các can ẩn trong mỗi địa chi; bản khí là can chính, còn lại là trung khí, dư khí.", UH, "Bản khí"],
  ["Bát Tự", "Thập thần", "Mười quan hệ giữa một can và nhật chủ, theo sinh khắc và cùng hay khác âm dương.", UH],
  ["Bát Tự", "Nạp âm", "Hai cặp can chi liền nhau trong 60 hoa giáp mang chung một hành và một tên riêng, vd Giáp Tý, Ất Sửu là Hải Trung Kim. Có 30 tên, mỗi hành 6 tên.", TM],
  ["Bát Tự", "Trường Sinh (Bát Tự)", "Mười hai giai đoạn của nhật chủ khi gặp từng chi: Trường Sinh, Mộc Dục, Quan Đới, Lâm Quan, Đế Vượng, Suy, Bệnh, Tử, Mộ, Tuyệt, Thai, Dưỡng. Can dương đi thuận, can âm đi nghịch.", TM, "Thập nhị trường sinh"],
  ["Bát Tự", "Tuần không (Bát Tự)", "Mỗi tuần 10 cặp can chi thiếu 2 chi. Chi nào của lá số trùng 2 chi thiếu trong tuần của trụ ngày (hoặc trụ năm) thì gọi là không vong.", TM, "Không Vong"],
  ["Bát Tự", "Triệt Lộ Không Vong", "Tính từ can ngày sang giờ sinh: Giáp Kỷ giờ Thân Dậu, Ất Canh giờ Ngọ Mùi, Bính Tân giờ Thìn Tỵ, Đinh Nhâm giờ Dần Mão, Mậu Quý giờ Tuất Hợi.", TM],
  ["Bát Tự", "Can hợp", "Năm cặp can hợp nhau: Giáp Kỷ, Ất Canh, Bính Tân, Đinh Nhâm, Mậu Quý. Sách ghi hành hóa ra của từng cặp, nhưng phải đủ điều kiện mới hóa.", TM, "Ngũ hợp"],
  ["Bát Tự", "Lục xung", "Hai chi đối nhau, cách 6 vị: Tý Ngọ, Sửu Mùi, Dần Thân, Mão Dậu, Thìn Tuất, Tỵ Hợi.", TM],
  ["Bát Tự", "Tam hình", "Ba nhóm hình: Dần Tỵ Thân (vô ân), Sửu Tuất Mùi (cậy thế), Tý Mão (vô lễ). Thìn, Ngọ, Dậu, Hợi gặp chính nó là tự hình.", TM, "Tự hình"],
  ["Bát Tự", "Lục hại", "Sáu cặp chi hại nhau: Tý Mùi, Sửu Ngọ, Dần Tỵ, Mão Thìn, Thân Hợi, Dậu Tuất.", TM],
  ["Bát Tự", "Thần sát", "Các sao an theo can hoặc chi của trụ năm, trụ tháng, trụ ngày. KHK chỉ nêu sao rơi vào trụ nào kèm câu sách, không tự phán tốt xấu.", TM],
  ["Bát Tự", "Lộc (Bát Tự)", "Chi lâm quan của một can: Giáp ở Dần, Ất ở Mão, Bính Mậu ở Tỵ, Đinh Kỷ ở Ngọ, Canh ở Thân, Tân ở Dậu, Nhâm ở Hợi, Quý ở Tý.", TM],
  ["Bát Tự", "Dương Nhận", "Chi đứng ngay sau Lộc của can dương: Giáp ở Mão, Bính Mậu ở Ngọ, Canh ở Dậu, Nhâm ở Tý. KHK không an cho can âm.", TM],
  ["Bát Tự", "Kim Dư", "Chi đứng sau Lộc hai vị, vd Giáp có Lộc ở Dần thì Kim Dư ở Thìn.", TM],
  ["Bát Tự", "Dịch Mã", "Theo bộ tam hợp của chi năm hoặc chi ngày: Dần Ngọ Tuất ở Thân, Thân Tý Thìn ở Dần, Tỵ Dậu Sửu ở Hợi, Hợi Mão Mùi ở Tỵ.", TM],
  ["Bát Tự", "Tướng Tinh", "Chi đứng giữa bộ tam hợp chứa chi năm hoặc chi ngày: Tý, Ngọ, Mão hoặc Dậu.", TM],
  ["Bát Tự", "Hoa Cái (Bát Tự)", "Chi cuối (mộ khố) của bộ tam hợp chứa chi năm hoặc chi ngày: Thìn, Tuất, Sửu hoặc Mùi.", TM],
  ["Bát Tự", "Hàm Trì", "Chi mộc dục của bộ tam hợp: Dần Ngọ Tuất ở Mão, Tỵ Dậu Sửu ở Ngọ, Thân Tý Thìn ở Dậu, Hợi Mão Mùi ở Tý. Còn gọi Đào Hoa.", TM],
  ["Bát Tự", "Kiếp Sát (Bát Tự)", "Chi tuyệt của bộ tam hợp: Thân Tý Thìn ở Tỵ, Dần Ngọ Tuất ở Hợi, Tỵ Dậu Sửu ở Dần, Hợi Mão Mùi ở Thân.", TM],
  ["Bát Tự", "Vong Thần", "Chi lâm quan của bộ tam hợp: Thân Tý Thìn ở Hợi, Dần Ngọ Tuất ở Tỵ, Tỵ Dậu Sửu ở Thân, Hợi Mão Mùi ở Dần.", TM],
  ["Bát Tự", "Cô Thần (Bát Tự)", "Theo phương của chi năm, chi kế sau phương ấy: Hợi Tý Sửu ở Dần, Dần Mão Thìn ở Tỵ, Tỵ Ngọ Mùi ở Thân, Thân Dậu Tuất ở Hợi.", TM],
  ["Bát Tự", "Quả Tú (Bát Tự)", "Theo phương của chi năm, chi kế trước phương ấy: Hợi Tý Sửu ở Tuất, Dần Mão Thìn ở Sửu, Tỵ Ngọ Mùi ở Thìn, Thân Dậu Tuất ở Mùi.", TM],
  ["Bát Tự", "Nguyệt Đức (Bát Tự)", "Theo chi tháng sinh: Dần Ngọ Tuất là Bính, Thân Tý Thìn là Nhâm, Hợi Mão Mùi là Giáp, Tỵ Dậu Sửu là Canh. Xét can của bốn trụ.", TM],
  ["Bát Tự", "Tỷ Kiên", "Cùng hành, cùng âm dương với nhật chủ.", UH],
  ["Bát Tự", "Kiếp Tài", "Cùng hành, khác âm dương với nhật chủ.", UH],
  ["Bát Tự", "Thực Thần", "Do nhật chủ sinh ra, cùng âm dương.", UH],
  ["Bát Tự", "Thương Quan", "Do nhật chủ sinh ra, khác âm dương.", UH],
  ["Bát Tự", "Thiên Tài", "Bị nhật chủ khắc, cùng âm dương.", UH],
  ["Bát Tự", "Chính Tài", "Bị nhật chủ khắc, khác âm dương.", UH],
  ["Bát Tự", "Thất Sát (Bát Tự)", "Khắc nhật chủ, cùng âm dương (còn gọi Thiên Quan).", UH, "Thiên Quan"],
  ["Bát Tự", "Chính Quan", "Khắc nhật chủ, khác âm dương.", UH],
  ["Bát Tự", "Thiên Ấn", "Sinh nhật chủ, cùng âm dương (còn gọi Kiêu).", UH, "Kiêu Thần"],
  ["Bát Tự", "Chính Ấn", "Sinh nhật chủ, khác âm dương.", UH],
  ["Bát Tự", "Đại vận", "Vận 10 năm, đi từ trụ tháng thuận hay nghịch theo năm sinh âm dương và giới tính.", UH],
  ["Bát Tự", "Khởi vận", "Tuổi bắt đầu đại vận đầu tiên, tính từ số ngày sinh tới tiết (3 ngày = 1 năm).", UH],
  ["Bát Tự", "Lưu niên (Bát Tự)", "Can chi của năm đang xem, xét cùng đại vận đang đi.", UH],
  // ----- Kỳ Môn -----
  ["Kỳ Môn", "Độn", "Dương độn từ Đông chí tới trước Hạ chí, Âm độn nửa năm còn lại; quyết định chiều bày cung.", KM, "Âm độn", "Dương độn"],
  ["Kỳ Môn", "Cục", "Số 1–9 cho biết Mậu (Giáp ẩn) đứng cung nào ở địa bàn, theo tiết khí và nguyên.", KM],
  ["Kỳ Môn", "Nguyên", "Mỗi tiết chia Thượng, Trung, Hạ nguyên, mỗi nguyên 5 ngày, ứng ba cục khác nhau.", KM, "Thượng nguyên", "Trung nguyên", "Hạ nguyên"],
  ["Kỳ Môn", "Trực Phù", "Sao đứng đầu (theo tuần Giáp của giờ), dẫn thiên bàn; cũng là tên thần đầu trong bát thần.", KM, "Phù"],
  ["Kỳ Môn", "Trực Sử", "Cửa (môn) đứng đầu theo tuần Giáp của giờ, dẫn vòng bát môn.", KM, "Sử"],
  ["Kỳ Môn", "Bát môn", "Tám cửa Hưu, Sinh, Thương, Đỗ, Cảnh, Tử, Kinh, Khai xoay theo giờ.", KM, "Hưu", "Sinh", "Thương", "Đỗ", "Cảnh", "Tử", "Kinh", "Khai"],
  ["Kỳ Môn", "Cửu tinh", "Chín sao Thiên Bồng, Nhuế, Xung, Phụ, Cầm, Tâm, Trụ, Nhậm, Anh gắn với 9 cung.", KM, "Thiên Bồng", "Thiên Nhuế", "Thiên Xung", "Thiên Phụ", "Thiên Cầm", "Thiên Tâm", "Thiên Trụ", "Thiên Nhậm", "Thiên Anh"],
  ["Kỳ Môn", "Bát thần", "Tám thần Trực Phù, Đằng Xà, Thái Âm, Lục Hợp, Bạch Hổ, Huyền Vũ, Cửu Địa, Cửu Thiên.", KM, "Đằng Xà", "Thái Âm (thần)", "Bạch Hổ", "Huyền Vũ", "Cửu Địa", "Cửu Thiên"],
  ["Kỳ Môn", "Cửu cung", "Chín cung xếp theo Lạc Thư: 4 9 2 / 3 5 7 / 8 1 6, mỗi cung ứng một quái.", KM, "Lạc Thư"],
  ["Kỳ Môn", "Thiên bàn", "Lớp can và sao xoay theo giờ; địa bàn là lớp can đứng yên theo cục.", KM, "Địa bàn", "Thiên", "Địa"],
  // ----- Quẻ -----
  ["Quẻ", "Bát quái", "Tám quái Càn, Đoài, Ly, Chấn, Tốn, Khảm, Cấn, Khôn; mỗi quái 3 hào, ứng một hành.", MH],
  ["Quẻ", "Thể", "Quái không có hào động, đại diện cho người hỏi.", MH],
  ["Quẻ", "Dụng", "Quái có hào động, đại diện cho việc được hỏi.", MH],
  ["Quẻ", "Quẻ hỗ", "Quẻ ghép từ hào 2-3-4 và 3-4-5 của quẻ chủ, xem diễn biến giữa chừng.", MH, "Hỗ"],
  ["Quẻ", "Quẻ biến", "Quẻ có được khi đổi hào động âm thành dương hoặc ngược lại, xem kết cục.", MH, "Biến"],
  ["Quẻ", "Quẻ chủ", "Quẻ gieo được ban đầu.", MH],
  ["Quẻ", "Hào động", "Hào đổi âm dương; Lục Hào gọi là lão âm (6), lão dương (9).", TB],
  ["Quẻ", "Thế", "Hào đại diện người hỏi trong Lục Hào; Ứng là hào đối diện (người, việc bên kia).", TB, "Ứng"],
  ["Quẻ", "Lục thân", "Phụ Mẫu, Huynh Đệ, Quan Quỷ, Thê Tài, Tử Tôn: quan hệ ngũ hành của hào với hành của cung quẻ.", TB, "Quan Quỷ", "Thê Tài", "Tử Tôn"],
  ["Quẻ", "Lục thần", "Thanh Long, Chu Tước, Câu Trần, Đằng Xà, Bạch Hổ, Huyền Vũ an theo can ngày gieo.", TB],
  ["Quẻ", "Dụng thần", "Hào lục thân ứng với điều được hỏi (vd hỏi tiền xem Thê Tài).", TB],
  ["Quẻ", "Nguyệt kiến", "Chi của tháng gieo, dùng xét hào vượng suy.", TB],
  ["Quẻ", "Nhật thần", "Can chi của ngày gieo, dùng xét hào được sinh hay bị khắc.", TB],
  ["Quẻ", "Tuần không", "Hai chi thiếu trong tuần Giáp của ngày gieo; hào gặp tuần không coi như tạm vắng.", TB],
  ["Quẻ", "Phục thần", "Lục thân không hiện trong quẻ, tìm ẩn dưới hào của quẻ thuần cùng cung.", TB],
  ["Quẻ", "Nạp giáp", "Phép gắn can chi vào từng hào của quẻ.", TB],
  // ----- Chọn ngày -----
  ["Chọn ngày", "Nghi", "Thần sát của ngày nói rằng nên làm việc này (nghi khớp).", HK, "Nghi khớp"],
  ["Chọn ngày", "Kỵ", "Thần sát của ngày nói rằng nên tránh việc này (kỵ khớp).", HK, "Kỵ khớp"],
  ["Chọn ngày", "Đạt lọc chặt", "Ngày có nghi khớp, không kỵ khớp, không xung tuổi, có giờ dùng được.", HK, "đạt lọc chặt (ngày + giờ)"],
  ["Chọn ngày", "Cần xem lại", "Ngày chưa đủ điều kiện lọc chặt (thiếu nghi, có cả kỵ, hoặc thiếu tọa nhà), sách không tự chọn.", HK],
  ["Chọn ngày", "Thập nhị trực", "12 trực Kiến, Trừ, Mãn, Bình, Định, Chấp, Phá, Nguy, Thành, Thu, Khai, Bế xoay theo ngày trong tháng tiết.", HK, "Trực"],
  ["Chọn ngày", "Thiên Đức", "Cát thần theo tháng; ngày có Thiên Đức được sách xếp vào nhóm tốt cho nhiều việc.", HK, "Thiên Đức Hợp"],
  ["Chọn ngày", "Nguyệt Đức", "Cát thần theo tháng, cùng nhóm với Thiên Đức.", HK, "Nguyệt Đức Hợp"],
  ["Chọn ngày", "Thiên Ân", "Cát thần theo can chi ngày.", HK],
  ["Chọn ngày", "Thiên Xá", "Cát thần theo mùa, mỗi mùa một ngày can chi cố định.", HK],
  ["Chọn ngày", "Thiên Hỷ", "Cát thần theo tháng, hay được xét cho cưới hỏi.", HK],
  ["Chọn ngày", "Mẫu Thương", "Cát thần theo mùa, hay được xét cho việc nhà, kho.", HK],
  ["Chọn ngày", "Thiên Ất Quý Nhân", "Quý nhân định theo can ngày (hoặc can năm sinh), rơi vào hai chi; giờ có chi đó là giờ có quý nhân.", HK, "Quý nhân"],
  ["Chọn ngày", "Tam hợp", "Ba chi cùng cục (vd Thân Tý Thìn): ngày, giờ hoặc tuổi hợp nhau theo nhóm này.", HK],
  ["Chọn ngày", "Lục hợp", "Hai chi hợp đôi (Tý Sửu, Dần Hợi, Mão Tuất, Thìn Dậu, Tỵ Thân, Ngọ Mùi). Trong Kỳ Môn, Lục Hợp còn là một bát thần, chủ hòa hợp.", HK],
  ["Chọn ngày", "Tỷ hòa", "Chi giờ trùng chi ngày.", HK],
  ["Chọn ngày", "Xung mệnh", "Chi ngày xung chi năm sinh (vd Tý xung Ngọ). Lịch ghi năm tuổi bị xung, kèm: thiên khắc (can ngày khắc can năm sinh), thiên tỷ (cùng can), nạp âm khắc (nạp âm ngày khắc nạp âm năm sinh).", HK, "Xung tuổi"],
  ["Chọn ngày", "Thiên khắc địa xung", "Can ngày khắc can năm sinh và chi ngày xung chi năm sinh.", HK],
  ["Chọn ngày", "Thiên tỷ địa xung", "Can ngày cùng can năm sinh, chi ngày xung chi năm sinh (vd năm Giáp Tý gặp ngày Giáp Ngọ).", HK],
  ["Lịch", "Nhị thập bát tú", "28 sao (Giác, Cang, Đê… Chẩn) luân phiên mỗi ngày một sao, kèm thất chính (Nhật, Nguyệt, Hỏa, Thủy, Mộc, Kim, Thổ). Hiệp Kỷ chép phép này từ Tây Vực và không dùng để chọn ngày, nên lịch chỉ ghi để đối chiếu.", HK, "Sao ngày"],
  ["Chọn ngày", "Nguyệt Phá", "Ngày có chi xung chi tháng tiết; hung thần lớn.", HK],
  ["Chọn ngày", "Nguyệt Yếm", "Hung thần theo tháng.", HK],
  ["Chọn ngày", "Hoàng đạo", "Sáu thần tốt Thanh Long, Minh Đường, Kim Quỹ, Bảo Quang, Ngọc Đường, Tư Mệnh; sáu thần còn lại là hắc đạo.", HK, "Hắc đạo", "Thanh Long", "Minh Đường", "Kim Quỹ", "Bảo Quang", "Ngọc Đường", "Tư Mệnh"],
  ["Chọn ngày", "Tọa nhà", "Hướng lưng nhà quay về (tọa sơn) theo 12 chi; việc nhà cần biết để xét xung.", HK, "Nhà tọa", "Nhà tọa (hướng lưng nhà)"],
  ["Chọn ngày", "Điểm", "Cách hiện các mức của sách thành 0–10 cho dễ nhìn; không phải xác suất.", "KHK"],
  ["Môn", "Bát Trạch", "Xem hướng nhà theo năm sinh: tìm cung mệnh (Khảm, Ly, Chấn, Tốn thuộc Đông tứ; Càn, Khôn, Cấn, Đoài thuộc Tây tứ), rồi khởi bài Đại Du Niên ra sao của tám phương. Nam số 5 gửi Khôn, nữ số 5 gửi Cấn.", "Dương Trạch Thập Thư", "Hướng nhà"],
  ["Môn", "Đông tứ mệnh", "Người có cung mệnh Khảm, Ly, Chấn, Tốn; ba sao tốt nằm ở ba phương Đông tứ còn lại. Cung Càn, Khôn, Cấn, Đoài là Tây tứ mệnh.", "Dương Trạch Thập Thư", "Tây tứ mệnh"],
  ["Chọn ngày", "Tháng đại lợi", "Tục chọn tháng cưới theo chi năm sinh cô dâu: tuổi dương đếm thuận từ tháng sau chi tuổi, tuổi âm đếm nghịch; tháng thứ nhất và thứ bảy là đại lợi, các tháng kia kỵ một người trong nhà. Hiệp Kỷ chép lại để bác bỏ, nên KHK chỉ báo, không tính điểm.", HK, "Đại lợi"],
  ["Chọn ngày", "Kim Lâu", "Tuổi mụ chia 9 dư 1, 3, 6, 8 thì phạm (Thân, Thê, Tử, Súc). Cưới xét tuổi cô dâu, làm nhà xét tuổi chủ nhà.", TV],
  ["Chọn ngày", "Mượn tuổi", "Chủ nhà phạm tuổi thì nhờ người không phạm đứng lễ động thổ thay; ngày chọn theo tuổi người đó.", TV, "Người mượn tuổi"],
  ["Chọn ngày", "Giờ hoàng đạo", "Sáu giờ trong ngày có thần tốt (Thanh Long, Minh Đường, Kim Quỹ, Bảo Quang, Ngọc Đường, Tư Mệnh), an theo chi ngày.", HK],
  ["Chọn ngày", "Ngày hoàng đạo", "Mỗi ngày ứng một trong 12 thần: Thanh Long khởi theo tháng tiết (tháng Dần, Thân ở ngày Tý…) rồi đi thuận 12 chi. Ngày gặp sáu thần tốt gọi là hoàng đạo.", HK, "Thần ngày"],
  ["Chọn ngày", "Thần sát trong ngày", "Các thần sát mà sách an cho ngày ấy theo tháng, mùa và can chi ngày. Tốt hay xấu còn tùy việc, xem ở mục Chọn ngày.", HK],
  ["Chọn ngày", "Tam Nương", "Sáu ngày âm lịch 3, 7, 13, 18, 22, 27 mỗi tháng; dân gian tránh việc lớn.", TV, "Ngày kỵ dân gian"],
  ["Chọn ngày", "Nguyệt Kỵ", "Ba ngày âm lịch 5, 14, 23 mỗi tháng; dân gian tránh xuất hành, khởi sự.", TV],
  ["Chọn ngày", "Nên tránh mặt", "Người ở vai phụ có tuổi xung với ngày: không đổi điểm của ngày, chỉ nên vắng mặt lúc làm lễ.", TV],
  ["Chọn ngày", "Hoang Ốc", "Đếm tuổi mụ trên 6 cung (10 tuổi ở cung 1); phạm Tam Địa Sát, Ngũ Thọ Tử, Lục Hoang Ốc thì tránh làm nhà.", TV],
  ["Chọn ngày", "Tam Tai", "Ba năm liên tiếp theo nhóm tam hợp của tuổi (vd Thân Tý Thìn gặp năm Dần, Mão, Thìn).", TV],
  ["Chọn ngày", "Tục lệ Việt", "Các tục dân gian Việt khi chọn năm làm việc lớn, không có trong sách cổ Trung Hoa mà KHK dùng.", TV],
];

const GLOSS = new Map();
for (const [group, term, def, src, ...alias] of GLOSS_ROWS) {
  const e = { group, term, def, src };
  for (const k of [term, ...alias]) GLOSS.set(k.toLowerCase(), e);
}
function glossFind(text) {
  const t = (text || "").replace(/\s+/g, " ").trim().toLowerCase();
  if (!t) return null;
  if (GLOSS.has(t)) return GLOSS.get(t);
  const head = t.split(/ · | – |: |\(/)[0].trim();
  return GLOSS.get(head) || null;
}

// Gắn ⓘ: chỉ ở các chỗ là thuật ngữ (đầu cung, nhãn trụ, thập thần, cửa, nhãn lịch…), không quét cả trang.
const GLOSS_SPOTS = [
  ".cung-head b", ".tuvi ul.main li", ".pillar .lbl", ".pillar .god", ".divider", ".qimen .door", ".qimen .cung-head b",
  ".hex small", ".cn-day dt", ".cn-day .chip", ".legend span", "#mon-title",
  ".hn-label", ".chip small", ".hn-mai-chips .chip", ".tuvi .center strong", ".dayun .step small",
  ".tuvi .minor span", ".tuvi .rings span", ".cung-head .tk", ".legend .vn-note", ".bt [data-gloss]", ".lv-day .badge",
];
function glossText(el) {
  // Lấy chữ đầu tiên của phần tử, bỏ phần chữ Hán đi kèm và các nút ⓘ đã gắn.
  for (const n of el.childNodes) {
    if (n.nodeType === 3 && n.textContent.trim()) return n.textContent;
    if (n.nodeType === 1 && !n.classList.contains("gl") && !n.classList.contains("han") && n.textContent.trim()) return n.textContent;
  }
  return "";
}
// Chỗ dày chữ (ô cung, trụ, chip): chạm thẳng vào thuật ngữ, không thêm nút "i" cho đỡ rối.
const GLOSS_INLINE = ".bt [data-gloss], .lv-day .badge, .tuvi .minor span, .tuvi .rings span, .cung-head .tk, .cung-head b, .tuvi ul.main li, .pillar .lbl, .pillar .god, .qimen .door, .hex small, .cn-day .chip, .chip small, .dayun .step small, .hn-mai-chips .chip";
function glossAttach(root) {
  for (const el of (root || document).querySelectorAll(GLOSS_SPOTS.join(","))) {
    if (el.classList.contains("gl-t") || el.querySelector(":scope > .gl") || el.closest(".gl-pop, button, a, summary")) continue;
    let e = glossFind(el.dataset.gloss || glossText(el)); // data-gloss: chỗ gọi chỉ định sẵn mục cần tra
    if (el.matches(".tuvi ul.main li, .tuvi .minor span, .tuvi .rings span")) e = glossFind(glossText(el).trim() + " (sao)") || e;
    if (!e) continue;
    if (el.matches(GLOSS_INLINE)) {
      if (el.closest(".gl-t")) continue;
      el.classList.add("gl-t"); el.tabIndex = 0; el.setAttribute("role", "button");
      el.setAttribute("aria-expanded", "false"); el.dataset.term = e.term.toLowerCase();
      continue;
    }
    const b = document.createElement("button");
    b.type = "button"; b.className = "gl"; b.textContent = "i";
    b.setAttribute("aria-label", `Giải thích: ${e.term}`); b.setAttribute("aria-expanded", "false");
    b.dataset.term = e.term.toLowerCase();
    el.append(" ", b);
  }
}

let glossPop = null;
function glossClose() { if (glossPop) { glossPop.btn.setAttribute("aria-expanded", "false"); glossPop.el.remove(); glossPop = null; } }
function glossOpen(btn) {
  const e = GLOSS.get(btn.dataset.term);
  if (!e) return;
  if (glossPop && glossPop.btn === btn) return glossClose();
  glossClose();
  const el = document.createElement("div");
  el.className = "gl-pop"; el.setAttribute("role", "dialog"); el.setAttribute("aria-label", e.term);
  const t = document.createElement("strong"); t.className = "serif"; t.textContent = e.term.replace(/ \((sao|Bát Tự|thần)\)$/, "");
  const d = document.createElement("p"); d.textContent = e.def;
  const s = document.createElement("small"); s.textContent = `Nguồn: ${e.src}`;
  // Thuật ngữ có kèm chữ Hán: thêm một dòng âm đọc và nghĩa từng chữ (han.js).
  const host = btn.classList.contains("gl") ? btn.parentElement : btn;
  const hz = typeof hanLine === "function" && host ? hanLine((host.querySelector(".han") || host).textContent) : null;
  el.append(t, d, ...(hz ? [hz] : []), s);
  if (typeof hanClose === "function") hanClose();
  document.body.append(el);
  const r = btn.getBoundingClientRect(), w = Math.min(300, window.innerWidth - 24);
  el.style.width = w + "px";
  el.style.left = Math.max(12, Math.min(window.innerWidth - w - 12, r.left + r.width / 2 - w / 2)) + window.scrollX + "px";
  const below = r.bottom + 8 + el.offsetHeight < window.innerHeight;
  el.style.top = (below ? r.bottom + 8 : r.top - el.offsetHeight - 8) + window.scrollY + "px";
  btn.setAttribute("aria-expanded", "true");
  glossPop = { el, btn };
}
document.addEventListener("click", (ev) => {
  const b = ev.target.closest && ev.target.closest("button.gl, .gl-t");
  if (b) { ev.preventDefault(); ev.stopPropagation(); glossOpen(b); return; }
  if (glossPop && !ev.target.closest(".gl-pop")) glossClose();
}, true);
document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && glossPop) { const b = glossPop.btn; glossClose(); b.focus(); return; }
  if ((ev.key === "Enter" || ev.key === " ") && ev.target.classList && ev.target.classList.contains("gl-t")) { ev.preventDefault(); glossOpen(ev.target); }
});
window.addEventListener("resize", glossClose);
new MutationObserver(() => { clearTimeout(glossAttach.t); glossAttach.t = setTimeout(() => glossAttach(document.querySelector("main")), 60); })
  .observe(document.documentElement, { childList: true, subtree: true });

// Mục "Chữ Hán" của trang Từ điển: mỗi ô một chữ và âm đọc; chạm vào chữ để xem nghĩa (han.js lo phần thẻ).
function hanDict(s) {
  if (typeof HAN_GROUPS === "undefined") return "";
  const groups = HAN_GROUPS.map(([g, rows]) => [g, rows.filter(([c, r, m]) => !s || c === s || `${r} ${m}`.toLowerCase().includes(s))]).filter(([, rows]) => rows.length);
  if (!groups.length) return "";
  return h("section", { class: "card dict-group dict-han" }, h("h3", { class: "serif" }, "Chữ Hán"),
    groups.map(([g, rows]) => h("div", { class: "hz-group" }, h("h4", {}, g),
      h("div", { class: "hz-grid" }, rows.map(([c, r]) => h("span", { class: "hz-cell" }, h("b", { class: "han" }, c), h("small", {}, r)))))));
}

// Trang Từ điển: tra nhanh toàn bộ thuật ngữ theo nhóm.
function showTuDien() {
  current = null;
  setNav("tu-dien");
  $("mon-title").textContent = "Từ điển";
  $("mon-desc").textContent = "";
  $("mon-glyph").textContent = "典";
  const form = $("form");
  form.classList.remove("done");
  const q = h("input", { type: "search", placeholder: "Tìm thuật ngữ…", "aria-label": "Tìm thuật ngữ" });
  form.replaceChildren(h("label", { class: "row wide" }, q));
  form.onsubmit = (e) => e.preventDefault(); form.oninput = null; form.onchange = null;
  const groups = [...new Set(GLOSS_ROWS.map((r) => r[0]))];
  const list = h("div", { class: "dict" });
  const draw = () => {
    const s = q.value.trim().toLowerCase();
    list.replaceChildren(...groups.map((g) => {
      const rows = GLOSS_ROWS.filter((r) => r[0] === g && (!s || r.slice(1).join(" ").toLowerCase().includes(s)));
      if (!rows.length) return null;
      return h("section", { class: "card dict-group" }, h("h3", { class: "serif" }, g),
        h("dl", {}, rows.flatMap(([, term, def, src]) => [h("dt", {}, term.replace(/ \((sao|Bát Tự|thần)\)$/, "")), h("dd", {}, def, h("small", {}, ` · ${src}`))])));
    }).filter(Boolean), hanDict(s));
  };
  q.addEventListener("input", draw);
  draw();
  $("result").replaceChildren(list);
}
