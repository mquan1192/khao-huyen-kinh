/* Chú giải: một câu ngắn cho mỗi thuật ngữ. Thuật ngữ có gạch chấm dưới chữ, chạm vào chữ để xem nghĩa.
   Chỉ giải nghĩa thuật ngữ (là gì, tính thế nào), không phán cát hung. Nguồn: tên sách trong sổ nguồn KHK.
   Tự gạch chấm các chỗ có thuật ngữ sau mỗi lần vẽ kết quả; trang #tu-dien liệt kê toàn bộ. */
"use strict";

const SV = "Tử Vi Đẩu Số Tân Biên (sách Việt)";
const TM = "Tam Mệnh Thông Hội";
const DT = "Dương Trạch Thập Thư";
const TT = "Thẩm Thị Huyền Không Học";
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
  // Phụ tinh trong ô: lời sách lấy theo thẻ 諸星問答論 (knowledge/cards.yaml); sao chưa có thẻ thì chỉ ghi cách an.
  ["Tử Vi", "Tam phương tứ chính", "Bốn cung xét cùng nhau: cung đang xem, cung đối diện và hai cung tam hợp (cách bốn cung về mỗi phía).", TS, "Tam phương", "Tứ chính"],
  ["Tử Vi", "Tả Phù", "Phụ tinh an theo tháng sinh. Sách: sao chủ tể của đế cực, ở Thân Mệnh thì các cung được giáng phúc.", TS],
  ["Tử Vi", "Hữu Bật", "Phụ tinh an theo tháng sinh, đi đôi với Tả Phù. Sách: sao chủ tể của đế cực, ở Thân Mệnh thì tinh thông văn mặc.", TS],
  ["Tử Vi", "Văn Xương", "Phụ tinh an theo giờ sinh. Sách: chủ khoa giáp (thi cử, đỗ đạt).", TS],
  ["Tử Vi", "Văn Khúc", "Phụ tinh an theo giờ sinh, đi đôi với Văn Xương. Sách: chủ khoa giáp, văn chương.", TS],
  ["Tử Vi", "Thiên Khôi (sao)", "Phụ tinh an theo can năm sinh, đi đôi với Thiên Việt. Sách: Khôi Việt là sao giữ khoa trong Đẩu, vào Mệnh thì chủ quý. Dấu ° xem mục dị bản.", TS],
  ["Tử Vi", "Thiên Việt (sao)", "Phụ tinh an theo can năm sinh, đi đôi với Thiên Khôi. Sách: Khôi Việt là sao giữ khoa trong Đẩu, vào Mệnh thì chủ quý. Dấu ° xem mục dị bản.", TS],
  ["Tử Vi", "Lộc Tồn", "Phụ tinh an theo can năm sinh. Sách: sao thứ ba của Bắc Đẩu, chủ quý tước, giữ nền thọ.", TS],
  ["Tử Vi", "Thiên Mã", "Phụ tinh an theo chi năm sinh. Sách: tới Thân Mệnh thì gọi là Dịch Mã; mừng gặp Lộc Tồn, Tử Phủ, Xương Khúc.", TS],
  ["Tử Vi", "Kình Dương", "Phụ tinh, luôn ở cung ngay sau Lộc Tồn. Cùng Đà La, Hỏa Tinh, Linh Tinh là tứ sát.", TS],
  ["Tử Vi", "Đà La", "Phụ tinh, luôn ở cung ngay trước Lộc Tồn. Cùng Kình Dương, Hỏa Tinh, Linh Tinh là tứ sát.", TS],
  ["Tử Vi", "Hỏa Tinh (sao)", "Phụ tinh, sách gọi là phù tinh của Nam Đẩu; cùng Kình Dương, Đà La, Linh Tinh là tứ sát. Dấu ° xem mục dị bản.", TS],
  ["Tử Vi", "Linh Tinh (sao)", "Phụ tinh, sách gọi là sao phụ trợ của Nam Đẩu; cùng Kình Dương, Đà La, Hỏa Tinh là tứ sát. Dấu ° xem mục dị bản.", TS],
  ["Tử Vi", "Địa Không", "Phụ tinh an theo giờ sinh, đi đôi với Địa Kiếp. Toàn Thư gọi là 天空; KHK ghi Địa Không để khỏi lẫn với Thiên Không của sách Việt.", TS],
  ["Tử Vi", "Địa Kiếp", "Phụ tinh an theo giờ sinh, đi đôi với Địa Không. Sách: hai sao giữ Thân Mệnh, gặp lành thì lành, gặp dữ thì dữ.", TS],
  ["Tử Vi", "Thiên Hình", "Phụ tinh an theo tháng sinh. Sách xếp vào loại sao chủ hình (hình phạt, kiện tụng).", TS],
  ["Tử Vi", "Thiên Diêu", "Phụ tinh an theo tháng sinh. Sách: chủ phong lưu, khéo về sắc mặt, dáng vẻ.", TS],
  ["Tử Vi", "Long Trì", "Phụ tinh an theo chi năm sinh: khởi Tý tại Thìn, đếm thuận.", TS],
  ["Tử Vi", "Phượng Các", "Phụ tinh an theo chi năm sinh: khởi Tý tại Tuất, đếm nghịch.", TS],
  ["Tử Vi", "Hồng Loan", "Phụ tinh an theo chi năm sinh: khởi Tý tại Mão, đếm nghịch.", TS],
  ["Tử Vi", "Thiên Hỷ (sao)", "Phụ tinh, luôn ở cung đối diện Hồng Loan.", TS],
  ["Tử Vi", "Thai Phụ", "Phụ tinh an theo giờ sinh: khởi giờ Tý tại Ngọ, đếm thuận.", TS],
  ["Tử Vi", "Phong Cáo", "Phụ tinh an theo giờ sinh: khởi giờ Tý tại Dần, đếm thuận.", TS],
  // ----- Bát Tự -----
  ["Bát Tự", "Trụ", "Một cặp can (trên) chi (dưới) của năm, tháng, ngày hoặc giờ.", UH, "Trụ năm", "Trụ tháng", "Trụ ngày", "Trụ giờ"],
  ["Bát Tự", "Nhật chủ", "Can của trụ ngày, đại diện cho người đó; mọi thập thần tính từ đây.", UH, "Nhật nguyên"],
  ["Bát Tự", "Nguyệt lệnh", "Chi tháng sinh, cho biết hành nào đang vượng theo mùa.", UH],
  ["Bát Tự", "Tàng can", "Các can ẩn trong mỗi địa chi; bản khí là can chính, còn lại là trung khí, dư khí.", UH, "Bản khí"],
  ["Bát Tự", "Thập thần", "Mười quan hệ giữa một can và nhật chủ, theo sinh khắc và cùng hay khác âm dương.", UH],
  ["Bát Tự", "Nạp âm", "Hai cặp can chi liền nhau trong 60 hoa giáp mang chung một hành và một tên riêng, ví dụ Giáp Tý, Ất Sửu là Hải Trung Kim. Có 30 tên, mỗi hành 6 tên.", TM],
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
  ["Bát Tự", "Nhận can âm", "Dị bản, chỉ tham khảo, không tính điểm. Nhiều sách cho can âm có Nhận ở chi sau Lộc (Ất Thìn, Đinh Kỷ Mùi, Tân Tuất, Quý Sửu); 滴天髓闡微 đặt ở chi trước Lộc (Ất Dần, Đinh Tỵ, Tân Thân, Quý Hợi). Dòng Tử Bình chỉ tính can dương.", TM],
  ["Bát Tự", "Kim Dư", "Chi đứng sau Lộc hai vị, ví dụ Giáp có Lộc ở Dần thì Kim Dư ở Thìn.", TM],
  ["Bát Tự", "Dịch Mã", "Theo bộ tam hợp của chi năm hoặc chi ngày: Dần Ngọ Tuất ở Thân, Thân Tý Thìn ở Dần, Tỵ Dậu Sửu ở Hợi, Hợi Mão Mùi ở Tỵ.", TM],
  ["Bát Tự", "Tướng Tinh", "Chi đứng giữa bộ tam hợp chứa chi năm hoặc chi ngày: Tý, Ngọ, Mão hoặc Dậu.", TM],
  ["Bát Tự", "Hoa Cái (Bát Tự)", "Chi cuối (mộ khố) của bộ tam hợp chứa chi năm hoặc chi ngày: Thìn, Tuất, Sửu hoặc Mùi.", TM],
  ["Bát Tự", "Hàm Trì", "Chi mộc dục của bộ tam hợp: Dần Ngọ Tuất ở Mão, Tỵ Dậu Sửu ở Ngọ, Thân Tý Thìn ở Dậu, Hợi Mão Mùi ở Tý. Còn gọi Đào Hoa.", TM],
  ["Bát Tự", "Kiếp Sát (Bát Tự)", "Chi tuyệt của bộ tam hợp: Thân Tý Thìn ở Tỵ, Dần Ngọ Tuất ở Hợi, Tỵ Dậu Sửu ở Dần, Hợi Mão Mùi ở Thân.", TM],
  ["Bát Tự", "Vong Thần", "Chi lâm quan của bộ tam hợp: Thân Tý Thìn ở Hợi, Dần Ngọ Tuất ở Tỵ, Tỵ Dậu Sửu ở Thân, Hợi Mão Mùi ở Dần.", TM],
  ["Bát Tự", "Cô Thần (Bát Tự)", "Theo phương của chi năm, chi kế sau phương ấy: Hợi Tý Sửu ở Dần, Dần Mão Thìn ở Tỵ, Tỵ Ngọ Mùi ở Thân, Thân Dậu Tuất ở Hợi.", TM],
  ["Bát Tự", "Quả Tú (Bát Tự)", "Theo phương của chi năm, chi kế trước phương ấy: Hợi Tý Sửu ở Tuất, Dần Mão Thìn ở Sửu, Tỵ Ngọ Mùi ở Thìn, Thân Dậu Tuất ở Mùi.", TM],
  ["Bát Tự", "Thiên Đức (Bát Tự)", "Theo chi tháng sinh: Dần là Đinh, Mão là Thân, Thìn là Nhâm, Tỵ là Tân, Ngọ là Hợi, Mùi là Giáp, Thân là Quý, Dậu là Dần, Tuất là Bính, Hợi là Ất, Tý là Tỵ, Sửu là Canh. Bốn sách chép trùng nhau.", "Thần Phong Thông Khảo"],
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
  ["Kỳ Môn", "Siêu thần", "Ngày mở khối 15 ngày (Giáp Tý, Kỷ Mão, Giáp Ngọ, Kỷ Dậu) tới trước ngày giao tiết; dùng luôn tiết sắp tới từ ngày đó.", KM],
  ["Kỳ Môn", "Tiếp khí", "Tiết khí tới trước ngày mở khối; dùng hết khối cũ rồi mới nhận tiết mới.", KM],
  ["Kỳ Môn", "Chính thụ", "Ngày mở khối trùng ngày giao tiết.", KM],
  ["Kỳ Môn", "Đặt nhuận", "Lặp lại 15 ngày của tiết Mang Chủng hoặc Đại Tuyết khi ngày mở khối đã đi trước tiết quá xa.", KM],
  ["Kỳ Môn", "Sách bổ", "Cách định cục khác: lấy tiết khí đang hành, nguyên theo ngày Giáp hoặc Kỷ gần nhất.", KM],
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
  ["Quẻ", "Dụng thần", "Hào lục thân ứng với điều được hỏi (ví dụ hỏi tiền xem Thê Tài).", TB],
  ["Quẻ", "Nguyệt kiến", "Chi của tháng gieo, dùng xét hào vượng suy.", TB],
  ["Quẻ", "Nhật thần", "Can chi của ngày gieo, dùng xét hào được sinh hay bị khắc.", TB],
  ["Quẻ", "Tuần không", "Hai chi thiếu trong tuần Giáp của ngày gieo; hào gặp tuần không coi như tạm vắng.", TB],
  ["Quẻ", "Phục thần", "Lục thân không hiện trong quẻ, tìm ẩn dưới hào của quẻ thuần cùng cung.", TB],
  ["Quẻ", "Nạp giáp", "Phép gắn can chi vào từng hào của quẻ.", TB],
  // ----- Chọn ngày -----
  ["Chọn ngày", "Nghi", "Thần sát của ngày nói rằng nên làm việc này.", HK, "Nghi khớp"],
  ["Chọn ngày", "Kỵ", "Thần sát của ngày nói rằng nên tránh việc này.", HK, "Kỵ khớp"],
  ["Chọn ngày", "Đủ điều kiện", "Ngày có thần tốt cho việc đang chọn, không có thần xấu cho việc ấy, không xung tuổi, có giờ dùng được.", HK, "Đạt lọc chặt", "đạt lọc chặt (ngày + giờ)", "đủ điều kiện (cả ngày lẫn giờ)"],
  ["Chọn ngày", "Cần xem lại", "Ngày chưa đủ điều kiện (thiếu thần tốt, có cả thần xấu, hoặc chưa khai hướng lưng nhà); sách không tự chọn.", HK],
  ["Chọn ngày", "Thập nhị trực", "12 trực Kiến, Trừ, Mãn, Bình, Định, Chấp, Phá, Nguy, Thành, Thu, Khai, Bế xoay theo ngày trong tháng tiết.", HK, "Trực"],
  ["Chọn ngày", "Thiên Đức", "Cát thần theo tháng; ngày có Thiên Đức được sách xếp vào nhóm tốt cho nhiều việc.", HK, "Thiên Đức Hợp"],
  ["Chọn ngày", "Nguyệt Đức", "Cát thần theo tháng, cùng nhóm với Thiên Đức.", HK, "Nguyệt Đức Hợp"],
  ["Chọn ngày", "Thiên Ân", "Cát thần theo can chi ngày.", HK],
  ["Chọn ngày", "Thiên Xá", "Cát thần theo mùa, mỗi mùa một ngày can chi cố định.", HK],
  ["Chọn ngày", "Thiên Hỷ", "Cát thần theo tháng, hay được xét cho cưới hỏi.", HK],
  ["Chọn ngày", "Mẫu Thương", "Cát thần theo mùa, hay được xét cho việc nhà, kho.", HK],
  ["Chọn ngày", "Thiên Ất Quý Nhân", "Quý nhân định theo can ngày (hoặc can năm sinh), rơi vào hai chi; giờ có chi đó là giờ có quý nhân.", HK, "Quý nhân"],
  ["Chọn ngày", "Tam hợp", "Ba chi cùng cục (ví dụ Thân Tý Thìn): ngày, giờ hoặc tuổi hợp nhau theo nhóm này.", HK],
  ["Chọn ngày", "Lục hợp", "Hai chi hợp đôi (Tý Sửu, Dần Hợi, Mão Tuất, Thìn Dậu, Tỵ Thân, Ngọ Mùi). Trong Kỳ Môn, Lục Hợp còn là một bát thần, chủ hòa hợp.", HK],
  ["Chọn ngày", "Tỷ hòa", "Chi giờ trùng chi ngày.", HK],
  ["Chọn ngày", "Xung mệnh", "Chi ngày xung chi năm sinh (ví dụ Tý xung Ngọ). Lịch ghi năm tuổi bị xung, kèm: thiên khắc (can ngày khắc can năm sinh), thiên tỷ (cùng can), nạp âm khắc (nạp âm ngày khắc nạp âm năm sinh).", HK, "Xung tuổi"],
  ["Chọn ngày", "Thiên khắc địa xung", "Can ngày khắc can năm sinh và chi ngày xung chi năm sinh.", HK],
  ["Chọn ngày", "Thiên tỷ địa xung", "Can ngày cùng can năm sinh, chi ngày xung chi năm sinh (ví dụ năm Giáp Tý gặp ngày Giáp Ngọ).", HK],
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
  ["Chọn ngày", "Tam Tai", "Ba năm liên tiếp theo nhóm tam hợp của tuổi (ví dụ Thân Tý Thìn gặp năm Dần, Mão, Thìn).", TV],
  ["Chọn ngày", "Tục lệ Việt", "Các tục dân gian Việt khi chọn năm làm việc lớn, không có trong sách cổ Trung Hoa mà KHK dùng.", TV],
  // ----- Phong thủy -----
  ["Phong thủy", "Phong thủy", "Môn xét nơi ở theo hướng nhà, thế đất quanh nhà, bố trí trong nhà và thời vận. KHK theo Dương Trạch Thập Thư (nhà ở) và Hiệp Kỷ Biện Phương Thư (la bàn, tam nguyên).", DT],
  ["Phong thủy", "Dương trạch", "Dương trạch là nhà của người sống, âm trạch là mộ phần. KHK chỉ xét dương trạch; âm trạch chỉ có văn khấn và thẻ tri thức.", DT, "Âm trạch"],
  ["Phong thủy", "La bàn", "Đĩa chia nhiều vòng quanh kim nam châm. Vòng 24 sơn dùng để đọc tọa hướng; sách dặn định hướng đọc ở vòng Chính châm.", HK, "La kinh"],
  ["Phong thủy", "24 sơn", "Vòng tròn chia 24 phần đều nhau, mỗi phần 15°, gọi tên theo can, chi và quái (Nhâm, Tý, Quý, Sửu…). Tý ở giữa chính Bắc.", HK, "Hai mươi bốn sơn", "Sơn"],
  ["Phong thủy", "Tọa hướng", "Tọa là phía lưng nhà, hướng là phía mặt nhà nhìn ra; hai phía đối nhau 180°. Gọi theo tên sơn, ví dụ Tọa Tý hướng Ngọ.", HK, "Tọa"],
  ["Phong thủy", "Chính châm", "Vòng 24 sơn chính trên la bàn (正針). Sách dặn định hướng dùng vòng này; vòng Trung châm và Phùng châm lệch nửa sơn, dùng việc khác.", HK],
  ["Phong thủy", "Cung mệnh", "Quái của một người, tính từ năm sinh âm lịch và nam hay nữ (sách gọi 福元, phúc nguyên). Từ cung này khởi ra sao của tám phương.", DT, "Phúc nguyên", "Mệnh quái"],
  ["Phong thủy", "Du niên", "Bài khởi tám sao cho tám phương từ cung mệnh: Sinh Khí, Thiên Ất, Diên Niên, Phục Vị là tốt; Họa Hại, Lục Sát, Ngũ Quỷ, Tuyệt Mệnh là xấu.", DT, "Đại Du Niên"],
  ["Phong thủy", "Sinh Khí", "Sao tốt trong tám sao du niên, ứng Tham Lang, hành Mộc. Sách dặn phương sao tốt để mở cửa, đi lối và ở.", DT],
  ["Phong thủy", "Thiên Ất (Bát Trạch)", "Sao tốt trong tám sao du niên, ứng Cự Môn, hành Thổ. Sách Việt hay gọi là Thiên Y.", DT, "Thiên Ất"],
  ["Phong thủy", "Diên Niên", "Sao tốt trong tám sao du niên, ứng Vũ Khúc, hành Kim.", DT],
  ["Phong thủy", "Phục Vị", "Phương trùng với chính cung mệnh, ứng Phụ Bật, hành Mộc. Sách xếp vào phương tốt và gọi cửa ở đây là cửa Phúc Đức (福德門).", DT],
  ["Phong thủy", "Họa Hại", "Sao xấu trong tám sao du niên, ứng Lộc Tồn, hành Thổ. Sách dặn phương sao xấu để đặt cối xay, chuồng, bếp.", DT],
  ["Phong thủy", "Lục Sát", "Sao xấu trong tám sao du niên, ứng Văn Khúc, hành Thủy.", DT],
  ["Phong thủy", "Ngũ Quỷ", "Sao xấu trong tám sao du niên, ứng Liêm Trinh, hành Hỏa.", DT],
  ["Phong thủy", "Tuyệt Mệnh", "Sao xấu trong tám sao du niên, ứng Phá Quân, hành Kim.", DT],
  ["Phong thủy", "Tứ linh", "Bốn phía quanh nhà theo sách: trái có nước chảy là Thanh Long, phải có đường dài là Bạch Hổ, trước có ao là Chu Tước, sau có gò là Huyền Vũ. Đủ bốn là đất quý nhất.", DT, "Chu Tước"],
  ["Phong thủy", "Loan đầu", "Phép xét hình thế đất, nước, đường đi quanh nhà. KHK làm thành bảng kiểm theo câu sách, chỉ đếm câu khớp.", DT, "Thế đất"],
  ["Phong thủy", "Nội hình", "Hình thế bên trong nhà: cửa, lối đi, dáng nhà, chỗ đặt bếp (thiên 論宅內形 của Dương Trạch Thập Thư).", DT],
  ["Phong thủy", "Minh đường (nhà)", "Khoảng trống sáng sủa trước cửa nhà. Sách dặn đừng dựng thêm nhà che trước cửa làm hỏng minh đường.", DT],
  ["Phong thủy", "Xuyên tâm sát", "Cửa và lối đi đâm thẳng xuyên qua nhà (穿心殺). Sách xếp vào kỵ.", DT],
  ["Phong thủy", "Tiệt lộ phân phòng", "Trong nhà có tường ngăn và mở cửa trên tường đó thì phần bên trong tính lại từ cửa đó (截路分房). Sách gọi là phép quan trọng nhất.", DT, "Ngăn riêng"],
  ["Phong thủy", "Hỏa am", "Tên sách gọi bếp (火唵). Sách dặn bếp chỉ đặt ở phương xấu, không đặt ở phương tốt.", DT],
  ["Phong thủy", "Cửa Quỷ", "Sách dặn không mở cửa đúng sơn Cấn (giữa phía Đông Bắc); phép khác gọi chỗ đó là cửa Quỷ (鬼門).", DT, "Quỷ môn"],
  ["Phong thủy", "Tương sinh", "Mộc sinh Hỏa, Hỏa sinh Thổ, Thổ sinh Kim, Kim sinh Thủy, Thủy sinh Mộc.", UH],
  ["Phong thủy", "Tương khắc", "Mộc khắc Thổ, Thổ khắc Thủy, Thủy khắc Hỏa, Hỏa khắc Kim, Kim khắc Mộc.", UH],
  ["Phong thủy", "Sao sinh phương", "Bài 五行生剋訣: so hành của sao với hành của phương nó rơi vào. Sinh nhau phần nhiều tốt, khắc nhau phần nhiều xấu; vài ca sách nói riêng.", DT, "Phương sinh sao", "Sao khắc phương", "Phương khắc sao", "Cùng hành"],
  ["Phong thủy", "Tam nguyên", "Vòng 180 năm chia ba nguyên, mỗi nguyên 60 năm (một vòng Giáp Tý): Thượng, Trung, Hạ nguyên. 1864 và 2044 mở Thượng nguyên.", HK, "Tam Nguyên Cửu Vận", "Thượng nguyên", "Trung nguyên", "Hạ nguyên"],
  ["Phong thủy", "Vận", "Mỗi nguyên chia ba vận, mỗi vận 20 năm, cả vòng 9 vận; 1864 vào vận 1. Cách chia 20 năm theo Thẩm Thị Huyền Không Học (một sách nói thẳng). Vận 9: 2024–2043.", TT, "Cửu vận", "Vận 9"],
  ["Phong thủy", "Sao năm", "Chín sao Nhất Bạch tới Cửu Tử. Mỗi năm một sao vào giữa rồi bay thuận chín cung theo Lạc thư; đổi sao ở Lập Xuân.", HK, "Tử Bạch", "Nhất Bạch", "Nhị Hắc", "Tam Bích", "Tứ Lục", "Ngũ Hoàng", "Lục Bạch", "Thất Xích", "Bát Bạch", "Cửu Tử"],
  ["Phong thủy", "Trung cung", "Ô giữa của chín cung Lạc thư; sao năm vào ô này trước rồi mới bay ra tám phương.", HK],
  ["Phong thủy", "Huyền Không", "Phái phong thủy xét nhà theo vận 20 năm và sao bay (vận bàn, sơn tinh, hướng tinh). KHK theo Thẩm Thị Huyền Không Học, một sách, một phái.", TT],
  ["Phong thủy", "Kiêm hướng", "Hướng lệch khỏi giữa sơn sang sơn bên cạnh. Lệch từ 3 độ thì dùng sao thế; lệch sang sơn khác âm dương là sai âm dương (差錯), sang quái khác là ra khỏi quái (出卦), sách dặn tránh.", TT, "Kiêm", "Sai âm dương", "Ra khỏi quái"],
  ["Phong thủy", "Phi tinh", "Sao bay: số của vận lúc xây đặt vào ô giữa rồi đi ra tám phương (vận bàn); số rơi vào sau lưng và trước mặt nhà lại lập hai bàn nữa (sơn tinh, hướng tinh). Dương đi thuận, âm đi nghịch.", TT, "Huyền Không phi tinh", "Phi tinh của căn nhà"],
  ["Phong thủy", "Vận bàn", "Bàn chín ô lập bằng số vận lúc xây đặt vào giữa, đi thuận ra tám phương.", TT],
  ["Phong thủy", "Thành môn", "Hai cung nằm hai bên cung trước mặt nhà (城門). Phương đó có nước sáng hoặc chỗ trống, lại gặp vận dùng được, thì sách nói đón được khí vượng; qua vận thì hết.", TT, "Thành môn chính"],
  ["Phong thủy", "Chính thần", "Phương mang số của vận đang chạy (正神). Sách nói phương này hợp đất cao, đất đặc. Vận 9 là phương Nam.", TT],
  ["Phong thủy", "Linh thần", "Phương đối diện với chính thần (零神). Sách nói phương này hợp chỗ thấp, có nước. Vận 9 là phương Bắc.", TT],
  ["Phong thủy", "Thái Tuế (phương)", "Phương ứng với chi của năm: năm Tý ở Bắc, Ngọ ở Nam, Mão ở Đông, Dậu ở Tây; các chi khác ở bốn góc. Sách dặn xây sửa không phạm phương này.", TT, "Phương Thái Tuế"],
  ["Phong thủy", "Sơn tinh", "Bàn sao lập từ số của vận bàn ở ô sau lưng nhà. Sách dẫn câu 山管人丁: sơn lo về người.", TT, "Bàn sơn"],
  ["Phong thủy", "Hướng tinh", "Bàn sao lập từ số của vận bàn ở ô trước mặt nhà. Sách dẫn câu 水管財: phía nước, cửa lo về của.", TT, "Bàn hướng"],
  ["Phong thủy", "Thất tinh đả kiếp", "Hai sao vượng cùng tới trước mặt nhà, ba cung một nhóm hợp bộ 1-4-7, 2-5-8, 3-6-9 (七星打劫): mượn trước khí vận sau. Nhóm Ly, Càn, Chấn là thật; Khảm, Tốn, Đoài là giả.", TT, "Đả kiếp", "Bắc đẩu đả kiếp"],
  ["Phong thủy", "Hợp thập", "Ở cả tám phương, số vận bàn cộng số bàn sơn hoặc bàn hướng đều bằng 10 (全局合十). Sách nói vận nào cũng tốt.", TT, "Toàn cục hợp thập"],
  ["Phong thủy", "Tam ban", "Ở cả chín ô, ba số hợp thành bộ 1-4-7, 2-5-8 hoặc 3-6-9 (三般卦). Sách nói tốt ngang hợp thập.", TT, "Hợp tam ban", "Tam ban quái"],
  ["Phong thủy", "Sao tháng", "Mỗi tháng một sao vào giữa, rồi bay ra tám phương như sao năm (月紫白). Tháng tính theo tiết, tháng 1 từ Lập Xuân. Năm Tý Ngọ Mão Dậu tháng 1 là Bát Bạch, Thìn Tuất Sửu Mùi là Ngũ Hoàng, Dần Thân Tỵ Hợi là Nhị Hắc; mỗi tháng lùi một sao.", HK, "Nguyệt tinh"],
  ["Phong thủy", "Đáo sơn đáo hướng", "Sao vượng của vận lúc xây: của bàn sơn nằm sau lưng nhà, của bàn hướng nằm trước mặt nhà. Sách coi là cách đặt hướng tốt.", TT, "Vượng sơn vượng hướng"],
  ["Phong thủy", "Thượng sơn hạ thủy", "Sao vượng của bàn sơn chạy ra trước mặt, của bàn hướng chạy ra sau lưng. Sách nói đặt hướng kỵ nhất là cách này. Chỉ phạm một nửa thì sách ghi phạm thượng sơn hoặc phạm hạ thủy.", TT, "Phạm thượng sơn", "Phạm hạ thủy"],
  ["Phong thủy", "Nhập tù", "Tới vận mà số ở giữa bàn hướng là sao vượng thì khí nhà suy. Số 5 ở giữa thì không tù. Thời hạn tốt của nhà tính tới lúc này.", TT, "Lệnh tinh nhập tù", "Địa vận"],
  ["Phong thủy", "Phục ngâm", "Bàn sơn hay bàn hướng có số 5 vào giữa mà đi thuận, ô nào cũng gặp lại số của mình. Sách nói họa nặng hơn thượng sơn hạ thủy.", TT, "Phản ngâm"],
  ["Phong thủy", "Sao thế", "Khi hướng lệch từ 3 độ, đổi số đặt vào giữa theo khẩu quyết 子癸并甲申，贪狼一路行… (thế quái); chiều đi giữ nguyên. Số 5 không có sao thế.", TT, "Thế quái", "Thế tinh"],
  ["Phong thủy", "Thước Lỗ Ban", "Thước cửa (魯般尺) chia 8 cung: Tài, Bệnh, Ly, Nghĩa, Quan, Kiếp, Hại, Cát (có bản ghi Bản). Theo Lỗ Ban Kinh, thước dài 1 thước 4 tấc 4 phân thước thợ, mỗi cung 1 tấc 8 phân. Mặt sau từ Quý Nhân tới Tể Tướng. Sách không đổi ra cm.", "Sự Lâm Quảng Ký, Lỗ Ban Kinh, Dương Trạch Thập Thư", "Môn xích"],
  ["Phong thủy", "Môn Quang", "Sao xem ngày làm cửa (門光星). Sách dặn làm, sửa, đặt cửa nên dùng sao này; tháng đủ đếm từ dưới lên, tháng thiếu đếm từ trên xuống.", DT, "Môn quang tinh"],
  ["Phong thủy", "Vật trấn", "Vật đặt để đè chỗ xấu của nhà khi chưa sửa được (鎮物). Thiên 10 Luận phù trấn của Dương Trạch Thập Thư dùng đá có chữ và bùa; gương bát quái, tỳ hưu không có trong sách này.", DT, "Phù trấn"],
  ["Phong thủy", "Long mạch", "Sách ví dải đất cao chạy liền nhau như con rồng (龍), khí đi theo dải đất đó gọi là mạch (脈). Sách nói long và chỗ khí tụ là trời sinh, người không dời, không làm giả được.", "Táng Kinh Dực, Quản Thị Địa Lý Chỉ Mông", "Mạch đất", "Đứt mạch"],
  ["Phong thủy", "Tài thành", "Việc người sửa thế đất: cắt chỗ thừa, bù chỗ thiếu, hạ chỗ cao, bồi chỗ thấp (裁成). Phát Vi Luận có riêng một thiên; Táng Thư gọi là 增高益下.", "Phát Vi Luận", "Bồi bổ"],
  ["Phong thủy", "Sa thủy", "Sa (砂) là gò, bờ đất bao quanh; thủy là nước. Táng Kinh Dực nói đắp vá, trồng cây chỉ làm được với sa, thủy và thủy khẩu.", "Táng Kinh Dực"],
  ["Phong thủy", "Thủy khẩu", "Chỗ nước của cả khu chảy ra (水口). Sách quý thủy khẩu kín, có gò hay cây che; trống trải thì khí tản.", "Táng Kinh Dực, Thần Bảo Kinh", "Cửa nước"],
  ["Phong thủy", "Hãn môn", "Hai gò đứng hai bên cửa nước như hai cánh cổng (捍門). Cùng nhóm có hoa biểu (trụ, gò cao) và la tinh (cồn đất, đá giữa dòng).", "Quản Thị Địa Lý Chỉ Mông", "La tinh", "Hoa biểu"],
  ["Phong thủy", "Nội đường", "Khoảng trống sát ngay phía trước (內堂). Quản Thị Địa Lý Chỉ Mông răn không đào khoét chỗ này.", "Quản Thị Địa Lý Chỉ Mông"],
  ["Phong thủy", "Trấn yểm", "Chuyện dân gian về chôn bùa, chôn vật hay đào đứt mạch để khóa khí một vùng. Sách phong thủy KHK đã đọc không dạy; KHK ghi là truyền thuyết, chưa có sách.", "Chưa có sách", "Khai mở long mạch"],
  ["Phong thủy", "Thạch Cảm Đương", "Đá khắc chữ 泰山石敢當 đặt nơi đường đâm thẳng vào nhà. Dương Trạch Thập Thư, thiên 10: 凡道路衝宅，用大石一塊，書泰山石敢當.", DT, "Thái Sơn Thạch Cảm Đương"],
];

// Lời thường: một hai câu ngắn bằng chữ quen thuộc, cho người chưa học thuật số. Hiện trước, phần chú giải
// theo sách (cột thứ ba ở trên) để dưới "Xem thêm". Chỉ nói lại ý của chú giải và của sách, không thêm ý mới,
// không đoán tốt xấu cho lá số. Mỗi thuật ngữ trong GLOSS_ROWS phải có đúng một dòng ở đây (test_glossary.py).
const GLOSS_PLAIN = {
  // Môn
  "Chữ Hán": "Chạm vào một chữ Hán để xem cách đọc và nghĩa của chữ.",
  "Tử Vi Đẩu Số": "Cách xem số bằng một lá số 12 ô, lập từ ngày giờ sinh âm lịch.",
  "Bát Tự": "Cách xem số bằng 8 chữ can chi của năm, tháng, ngày, giờ sinh.",
  "Lục Hào": "Cách gieo quẻ 6 vạch để hỏi về một việc.",
  "Mai Hoa Dịch Số": "Cách lập quẻ nhanh từ giờ hỏi hoặc từ một con số, để hỏi về một việc.",
  "Trạch Nhật": "Chọn ngày giờ cho một việc như cưới hỏi, làm nhà, khai trương.",
  "Tam Thức": "Ba phép xem lớn của người xưa. KHK có Kỳ Môn, Thái Ất và Thất Chính.",
  "Kỳ Môn Độn Giáp": "Bày 9 ô theo giờ, mỗi ô có sao, cửa và thần, để xem một thời điểm.",
  "Sổ vận mệnh": "Sổ gộp lá số và những việc đã xảy ra trong đời một người, để so theo thời gian.",
  "Lịch tiết khí": "Tra 24 tiết khí trong năm và can chi của một thời điểm.",
  // Lịch
  "Can chi": "Cách gọi năm, tháng, ngày, giờ bằng hai chữ, ví dụ Giáp Tý. Đủ 60 cặp thì lặp lại.",
  "Tiết khí": "24 mốc thời tiết trong năm, tính theo Mặt Trời, như Lập Xuân, Hạ Chí.",
  "Lập Xuân": "Mốc đầu xuân, khoảng ngày 4/2 dương lịch. Bát Tự đổi năm ở mốc này, không đổi ở Tết.",
  "Canh giờ": "Một ngày chia 12 giờ, mỗi giờ dài 2 tiếng. Giờ Tý từ 23 giờ tới trước 1 giờ sáng.",
  "Ngũ hành": "Năm hành Mộc, Hỏa, Thổ, Kim, Thủy. Hành này sinh ra hoặc khắc chế hành kia.",
  "Lịch vạn niên": "Lịch tra từng ngày: âm lịch, can chi, tiết khí, giờ hoàng đạo. Lịch không chọn ngày thay.",
  "Âm lịch": "Lịch theo Mặt Trăng: mùng 1 là ngày không có trăng, năm nhuận có 13 tháng.",
  "Giao tiết": "Ngày chuyển sang tiết khí mới. Tháng can chi đổi từ đúng giờ ấy.",
  "Tuổi mụ": "Tuổi tính theo âm lịch: lấy năm đang xem trừ năm sinh, rồi cộng thêm 1.",
  // Tử Vi: 12 cung
  "Mệnh": "Ô quan trọng nhất, nói về chính người xem: tính tình, nền tảng cả đời. Nên đọc ô này trước.",
  "Thân": "Nói về bản thân lúc về sau. Thân không có ô riêng, luôn nằm chung với một ô khác.",
  "Phụ Mẫu": "Ô nói về cha mẹ, người bề trên.",
  "Phúc Đức": "Ô nói về phúc phần, đời sống tinh thần, họ hàng.",
  "Điền Trạch": "Ô nói về nhà cửa, đất đai.",
  "Quan Lộc": "Ô nói về công việc, sự nghiệp.",
  "Nô Bộc": "Ô nói về bạn bè, người giúp việc, người dưới.",
  "Thiên Di": "Ô nói về việc đi xa, ra ngoài, quan hệ bên ngoài.",
  "Tật Ách": "Ô nói về sức khỏe, bệnh tật.",
  "Tài Bạch": "Ô nói về tiền bạc: cách kiếm tiền và giữ tiền.",
  "Tử Tức": "Ô nói về con cái.",
  "Phu Thê": "Ô nói về vợ chồng.",
  "Huynh Đệ": "Ô nói về anh chị em.",
  "Ngũ hành cục": "Hành và số của lá số, ví dụ Thổ ngũ cục là số 5. Vận 10 năm đầu bắt đầu từ tuổi bằng số này.",
  "Chính tinh": "14 sao lớn của lá số, in chữ đậm. Các sao còn lại là sao phụ.",
  "Tứ hóa": "Bốn sao được đổi thành Lộc, Quyền, Khoa, Kỵ theo năm sinh. Trên lá số là bốn nhãn màu.",
  "Tứ hóa lưu niên": "Lộc, Quyền, Khoa, Kỵ tính theo năm đang xem, không theo năm sinh. Trên lá số có viền đứt.",
  "° dị bản": "Dấu °: sao này có nhiều cách an. KHK theo cách thông dụng; sách Việt có thể đặt ở ô khác.",
  "Lộc": "Nhãn Lộc: sách xem là chủ tiền bạc, việc thuận lợi.",
  "Quyền": "Nhãn Quyền: sách xem là chủ quyền hành.",
  "Khoa": "Nhãn Khoa: sách xem là chủ danh tiếng, học hành.",
  "Hóa Kỵ": "Nhãn Kỵ: sách xem là chủ trở ngại, vướng mắc.",
  "Độ sáng": "Chữ nhỏ cạnh sao cho biết sao sáng (mạnh) hay tối (yếu) ở ô đó. 7 bậc, từ sáng nhất: Miếu, Vượng, Đắc địa, Lợi ích, Bình hòa, Bất đắc địa, Hãm.",
  "Đại hạn": "Vận 10 năm. Con số cuối mỗi ô (như 5–14) là các tuổi của vận ấy. Nhãn ĐH là vận đang đi.",
  "Tiểu hạn": "Vận từng năm, mỗi năm rơi vào một ô. Nhãn TH là ô của năm đang xem.",
  "Thái Tuế": "Nhãn TT: ô mang chi của năm đang xem.",
  "Lưu niên": "Các sao và nhãn tính theo năm đang xem, không theo năm sinh.",
  "Tràng Sinh": "Vòng 12 chữ ở góc dưới mỗi ô. Tên gọi theo các chặng của một đời: sinh, lớn, mạnh, suy, mất, rồi thai, dưỡng.",
  "Tuần": "Nhãn Tuần: hai ô bị coi là \"trống\", tính theo năm sinh. Sách nói Hóa Khoa ngại gặp Tuần.",
  "Triệt": "Nhãn Triệt: hai ô bị coi là \"trống\", tính theo can năm sinh. Sách nói Thiên Mã rất kỵ gặp Triệt.",
  "Mệnh chủ": "Sao chủ của ô Mệnh, định theo vị trí ô Mệnh.",
  "Thân chủ": "Sao chủ của ô Thân, định theo năm sinh.",
  "Vòng Bác Sĩ": "Vòng 12 sao nhỏ, bắt đầu từ ô có Lộc Tồn. Chỉ hiện khi chọn Đủ sao.",
  "Bác Sĩ": "Sao nhỏ đầu vòng Bác Sĩ. Sách: chủ thông minh.",
  "Lực Sĩ": "Sao nhỏ vòng Bác Sĩ. Sách: chủ quyền.",
  "Thanh Long (sao)": "Sao nhỏ vòng Bác Sĩ. Sách: chủ việc vui.",
  "Tiểu Hao": "Sao nhỏ vòng Bác Sĩ. Sách: chủ hao tiền.",
  "Tướng Quân": "Sao nhỏ vòng Bác Sĩ. Sách: chủ uy vũ.",
  "Tấu Thư": "Sao nhỏ vòng Bác Sĩ. Sách: chủ phúc.",
  "Phi Liêm": "Sao nhỏ vòng Bác Sĩ. Sách: chủ lẻ loi.",
  "Hỷ Thần": "Sao nhỏ vòng Bác Sĩ. Sách: chủ việc mừng.",
  "Bệnh Phù": "Sao nhỏ vòng Bác Sĩ. Sách: chủ mang bệnh.",
  "Đại Hao": "Sao nhỏ vòng Bác Sĩ. Sách: chủ hao tán của tổ.",
  "Phục Binh": "Sao nhỏ vòng Bác Sĩ. Sách: chủ chuyện điều tiếng, cãi cọ.",
  "Quan Phủ": "Sao nhỏ cuối vòng Bác Sĩ. Sách: chủ chuyện điều tiếng, cãi cọ.",
  "Thiên Thương": "Sao nhỏ, luôn ở ô Nô Bộc. Sách gọi là thần hao hụt.",
  "Thiên Sứ": "Sao nhỏ, luôn ở ô Tật Ách. Sách gọi là thần đưa tin.",
  "Tam Thai": "Sao nhỏ an theo ngày sinh. Sách kể cùng các sao tốt khi nói về người thông minh, sang quý.",
  "Bát Tọa": "Sao nhỏ an theo ngày sinh, đi đôi với Tam Thai. Sách kể khi nói về người sang quý.",
  "Thiên Khốc": "Sao nhỏ an theo năm sinh. Sách xếp vào loại sao xấu, chủ buồn phiền.",
  "Thiên Hư": "Sao nhỏ an theo năm sinh, đi đôi với Thiên Khốc. Sách xếp vào loại sao xấu, chủ buồn phiền.",
  "Giải Thần": "Sao nhỏ an theo năm sinh. Sách chỉ ghi cách an, không nói tốt xấu.",
  "ᵛ sách Việt": "Dấu ᵛ: sao an theo sách Việt (Tân Biên). Sách gốc KHK dùng không có bài an sao này, nên KHK không nói tốt xấu.",
  "Vòng Thái Tuế": "Vòng 12 sao nhỏ theo sách Việt, bắt đầu từ ô mang chi năm sinh.",
  "Thái Tuế (sao)": "Sao nhỏ đầu vòng Thái Tuế (sách Việt), ở ô mang chi năm sinh.",
  "Thiếu Dương": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 2 tính từ ô năm sinh.",
  "Tang Môn": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 3 tính từ ô năm sinh.",
  "Thiếu Âm": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 4 tính từ ô năm sinh.",
  "Quan Phù": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 5 tính từ ô năm sinh.",
  "Tử Phù": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 6 tính từ ô năm sinh.",
  "Tuế Phá": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 7, đối diện ô năm sinh.",
  "Long Đức": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 8 tính từ ô năm sinh.",
  "Bạch Hổ (sao)": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 9 tính từ ô năm sinh.",
  "Phúc Đức (sao)": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 10. Khác với ô Phúc Đức.",
  "Điếu Khách": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 11 tính từ ô năm sinh.",
  "Trực Phù (sao)": "Sao nhỏ vòng Thái Tuế (sách Việt), ô thứ 12 tính từ ô năm sinh.",
  "Thiên Đức (sao)": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Nguyệt Đức (sao)": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Thiên Không": "Sao nhỏ theo sách Việt, ở ngay sau ô Thái Tuế. Khác với sao Địa Không.",
  "Cô Thần": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Quả Tú": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Đào Hoa": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Hoa Cái": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Kiếp Sát": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Phá Toái": "Sao nhỏ theo sách Việt, an theo năm sinh.",
  "Thiên Quan (sao)": "Sao nhỏ theo sách Việt, an theo can năm sinh.",
  "Thiên Phúc": "Sao nhỏ theo sách Việt, an theo can năm sinh.",
  "Lưu Hà": "Sao nhỏ theo sách Việt, an theo can năm sinh.",
  "Thiên Trù": "Sao nhỏ theo sách Việt, an theo can năm sinh.",
  "Lưu Niên Văn Tinh": "Sao nhỏ theo sách Việt, an theo can năm sinh.",
  "Thiên La": "Sao nhỏ theo sách Việt, luôn ở ô Thìn.",
  "Địa Võng": "Sao nhỏ theo sách Việt, luôn ở ô Tuất.",
  "Thiên Tài (sao)": "Sao nhỏ theo sách Việt, đếm từ ô Mệnh theo năm sinh.",
  "Thiên Thọ": "Sao nhỏ theo sách Việt, đếm từ ô Thân theo năm sinh.",
  "Quốc Ấn": "Sao nhỏ theo sách Việt, đếm từ ô có Lộc Tồn.",
  "Đường Phù": "Sao nhỏ theo sách Việt, đếm từ ô có Lộc Tồn.",
  "Ân Quang": "Sao nhỏ theo sách Việt, đếm từ ô Văn Xương theo ngày sinh.",
  "Thiên Quý": "Sao nhỏ theo sách Việt, đếm từ ô Văn Khúc theo ngày sinh.",
  "Thiên Y": "Sao nhỏ theo sách Việt, an theo tháng sinh.",
  "Thiên Giải": "Sao nhỏ theo sách Việt, an theo tháng sinh.",
  "Địa Giải": "Sao nhỏ theo sách Việt, an theo tháng sinh.",
  "Đẩu Quân": "Sao nhỏ theo sách Việt, đếm từ ô Thái Tuế theo tháng và giờ sinh.",
  // Tử Vi: 14 chính tinh
  "Tử Vi (sao)": "Sao chính đứng đầu. Sách gọi là đế tinh (sao vua), chủ sự tôn quý.",
  "Thiên Cơ": "Sao chính. Sách xem là sao của mưu trí, hay đổi thay.",
  "Thái Dương": "Sao chính, là Mặt Trời. Sách xem là chủ công danh, đàn ông, người cha.",
  "Vũ Khúc": "Sao chính. Sách gọi là sao tiền tài.",
  "Thiên Đồng": "Sao chính. Sách gọi là sao phúc.",
  "Liêm Trinh": "Sao chính. Sách nói sao này đổi tính theo các sao đi cùng.",
  "Thiên Phủ": "Sao chính. Sách xem là sao giữ kho, giữ của.",
  "Thái Âm": "Sao chính, là Mặt Trăng. Sách xem là chủ nhà đất, phụ nữ, người mẹ.",
  "Tham Lang": "Sao chính. Sách xem là sao của ham muốn, giao tiếp.",
  "Cự Môn": "Sao chính. Sách xem là sao của lời ăn tiếng nói, thị phi.",
  "Thiên Tướng": "Sao chính. Sách gọi là sao ấn (giữ ấn, giữ chức).",
  "Thiên Lương": "Sao chính. Sách xem là sao che chở, chủ sống lâu.",
  "Thất Sát": "Sao chính. Sách gọi là sao tướng, chủ quyết liệt.",
  "Phá Quân": "Sao chính. Sách xem là sao phá cái cũ, chủ hao tán.",
  // Tử Vi: phụ tinh
  "Tam phương tứ chính": "Khi xem một ô, sách xét cùng ô đối diện và hai ô tam hợp (cách 4 ô về mỗi phía). Chạm một ô thì bốn ô này sáng lên.",
  "Tả Phù": "Sao phụ thuộc nhóm sao tốt. Sách nói sao này ở ô Mệnh hoặc ô Thân thì các ô đều được thêm phúc.",
  "Hữu Bật": "Sao phụ thuộc nhóm sao tốt, đi đôi với Tả Phù. Sách nói sao này ở ô Mệnh hoặc ô Thân thì giỏi chữ nghĩa.",
  "Văn Xương": "Sao phụ thuộc nhóm sao tốt. Sách xem là sao của học hành, thi cử.",
  "Văn Khúc": "Sao phụ thuộc nhóm sao tốt, đi đôi với Văn Xương. Sách xem là sao của học hành, văn chương.",
  "Thiên Khôi (sao)": "Sao phụ, đi đôi với Thiên Việt. Sách nói sao này vào ô Mệnh thì chủ sang quý.",
  "Thiên Việt (sao)": "Sao phụ, đi đôi với Thiên Khôi. Sách nói sao này vào ô Mệnh thì chủ sang quý.",
  "Lộc Tồn": "Sao phụ thuộc nhóm sao tốt. Sách xem là sao của tước lộc, tuổi thọ.",
  "Thiên Mã": "Sao phụ thuộc nhóm sao tốt. Sách nói sao này mừng gặp Lộc Tồn.",
  "Kình Dương": "Sao phụ thuộc nhóm sao dữ (sát tinh). Luôn ở ngay sau ô có Lộc Tồn.",
  "Đà La": "Sao phụ thuộc nhóm sao dữ (sát tinh). Luôn ở ngay trước ô có Lộc Tồn.",
  "Hỏa Tinh (sao)": "Sao phụ thuộc nhóm sao dữ (sát tinh).",
  "Linh Tinh (sao)": "Sao phụ thuộc nhóm sao dữ (sát tinh).",
  "Địa Không": "Sao phụ thuộc nhóm sao dữ (sát tinh), đi đôi với Địa Kiếp.",
  "Địa Kiếp": "Sao phụ thuộc nhóm sao dữ (sát tinh), đi đôi với Địa Không.",
  "Thiên Hình": "Sao phụ. Sách xếp vào loại sao chủ về hình phạt, kiện tụng.",
  "Thiên Diêu": "Sao phụ. Sách nói sao này chủ phong lưu, sắc đẹp.",
  "Long Trì": "Sao phụ nhỏ. KHK chưa có lời sách về sao này nên chỉ ghi cách an.",
  "Phượng Các": "Sao phụ nhỏ. KHK chưa có lời sách về sao này nên chỉ ghi cách an.",
  "Hồng Loan": "Sao phụ nhỏ. KHK chưa có lời sách về sao này nên chỉ ghi cách an.",
  "Thiên Hỷ (sao)": "Sao phụ nhỏ, luôn ở ô đối diện Hồng Loan. KHK chưa có lời sách về sao này.",
  "Thai Phụ": "Sao phụ nhỏ. KHK chưa có lời sách về sao này nên chỉ ghi cách an.",
  "Phong Cáo": "Sao phụ nhỏ. KHK chưa có lời sách về sao này nên chỉ ghi cách an.",
  // Bát Tự
  "Trụ": "Một cột 2 chữ: chữ trên là can, chữ dưới là chi. Bát Tự có 4 cột: năm, tháng, ngày, giờ.",
  "Nhật chủ": "Chữ trên của cột ngày, đại diện cho chính người xem. Các chữ khác đều xét so với chữ này.",
  "Nguyệt lệnh": "Chữ dưới của cột tháng. Cho biết hành nào đang mạnh theo mùa sinh.",
  "Tàng can": "Các chữ nhỏ ẩn trong mỗi chữ dưới (chi). Chữ chính gọi là bản khí.",
  "Thập thần": "Mười tên gọi cho biết một chữ đứng thế nào với Nhật chủ: cùng hành, sinh ra, khắc, hay được sinh. Ví dụ Nhật chủ Giáp gặp chữ Kỷ thì Kỷ là Chính Tài.",
  "Nạp âm": "Tên hành của mỗi cặp can chi, ví dụ Giáp Tý, Ất Sửu là Hải Trung Kim (vàng trong biển).",
  "Trường Sinh (Bát Tự)": "12 chặng của Nhật chủ khi gặp từng chi, từ Trường Sinh tới Dưỡng.",
  "Tuần không (Bát Tự)": "Chi bị coi là \"trống\" (không vong), tính theo cột ngày hoặc cột năm.",
  "Triệt Lộ Không Vong": "Giờ sinh bị coi là \"trống\", tính theo can của ngày sinh.",
  "Can hợp": "Năm cặp chữ can hợp nhau, như Giáp với Kỷ.",
  "Lục xung": "Hai chi đối nhau, như Tý với Ngọ. Có 6 cặp.",
  "Tam hình": "Các nhóm chi \"hình\" nhau, như Dần, Tỵ, Thân.",
  "Lục hại": "Sáu cặp chi hại nhau, như Tý với Mùi.",
  "Thần sát": "Các sao tính theo năm, tháng, ngày sinh. KHK chỉ ghi sao ở cột nào, không nói tốt xấu.",
  "Lộc (Bát Tự)": "Chi ứng với \"lộc\" của một can, ví dụ can Giáp có Lộc ở Dần.",
  "Dương Nhận": "Chi đứng ngay sau Lộc, chỉ tính cho can dương (Giáp, Bính, Mậu, Canh, Nhâm).",
  "Nhận can âm": "Dị bản về Nhận của can âm. Chỉ để tham khảo, không tính điểm.",
  "Kim Dư": "Chi đứng sau Lộc hai bậc.",
  "Dịch Mã": "Sao tính theo chi năm hoặc chi ngày, rơi vào Dần, Thân, Tỵ hoặc Hợi.",
  "Tướng Tinh": "Sao tính theo chi năm hoặc chi ngày, rơi vào Tý, Ngọ, Mão hoặc Dậu.",
  "Hoa Cái (Bát Tự)": "Sao tính theo chi năm hoặc chi ngày, rơi vào Thìn, Tuất, Sửu hoặc Mùi.",
  "Hàm Trì": "Sao tính theo nhóm ba chi hợp nhau (tam hợp). Còn gọi là Đào Hoa.",
  "Kiếp Sát (Bát Tự)": "Sao tính theo nhóm ba chi hợp nhau (tam hợp).",
  "Vong Thần": "Sao tính theo nhóm ba chi hợp nhau (tam hợp).",
  "Cô Thần (Bát Tự)": "Sao tính theo chi năm sinh.",
  "Quả Tú (Bát Tự)": "Sao tính theo chi năm sinh.",
  "Thiên Đức (Bát Tự)": "Sao tính theo chi tháng sinh. Tùy tháng mà xét chữ trên hoặc chữ dưới của bốn cột.",
  "Nguyệt Đức (Bát Tự)": "Sao tính theo chi tháng sinh, xét trên chữ trên của bốn cột.",
  "Tỷ Kiên": "Chữ giống Nhật chủ: cùng hành, cùng âm dương. Ví dụ Nhật chủ Giáp gặp một chữ Giáp khác.",
  "Kiếp Tài": "Chữ cùng hành với Nhật chủ nhưng khác âm dương. Ví dụ Nhật chủ Giáp (Mộc dương) gặp Ất (Mộc âm).",
  "Thực Thần": "Chữ do Nhật chủ sinh ra, cùng âm dương. Ví dụ Nhật chủ Giáp (Mộc) gặp Bính (Hỏa dương), vì Mộc sinh Hỏa.",
  "Thương Quan": "Chữ do Nhật chủ sinh ra, khác âm dương. Ví dụ Nhật chủ Giáp gặp Đinh (Hỏa âm).",
  "Thiên Tài": "Chữ bị Nhật chủ khắc, cùng âm dương. Ví dụ Nhật chủ Giáp (Mộc) gặp Mậu (Thổ dương), vì Mộc khắc Thổ.",
  "Chính Tài": "Chữ bị Nhật chủ khắc, khác âm dương. Ví dụ Nhật chủ Giáp gặp Kỷ (Thổ âm).",
  "Thất Sát (Bát Tự)": "Chữ khắc Nhật chủ, cùng âm dương. Còn gọi Thiên Quan. Ví dụ Nhật chủ Giáp (Mộc) gặp Canh (Kim dương), vì Kim khắc Mộc.",
  "Chính Quan": "Chữ khắc Nhật chủ, khác âm dương. Ví dụ Nhật chủ Giáp gặp Tân (Kim âm).",
  "Thiên Ấn": "Chữ sinh ra Nhật chủ, cùng âm dương. Còn gọi Kiêu. Ví dụ Nhật chủ Giáp (Mộc) gặp Nhâm (Thủy dương), vì Thủy sinh Mộc.",
  "Chính Ấn": "Chữ sinh ra Nhật chủ, khác âm dương. Ví dụ Nhật chủ Giáp gặp Quý (Thủy âm).",
  "Đại vận": "Vận 10 năm của Bát Tự, nối nhau đi từ cột tháng.",
  "Khởi vận": "Tuổi bắt đầu vận 10 năm đầu tiên.",
  "Lưu niên (Bát Tự)": "Can chi của năm đang xem, xét cùng vận 10 năm đang đi.",
  // Kỳ Môn
  "Độn": "Nửa năm từ Đông chí là Dương độn, nửa năm từ Hạ chí là Âm độn. Định chiều xếp các ô.",
  "Cục": "Số từ 1 tới 9 của bàn Kỳ Môn, định theo tiết khí.",
  "Nguyên": "Mỗi tiết chia 3 phần (Thượng, Trung, Hạ nguyên), mỗi phần 5 ngày.",
  "Siêu thần": "Khối 15 ngày bắt đầu trước khi tiết khí tới, nên dùng sớm tiết sắp tới.",
  "Tiếp khí": "Tiết khí đã tới nhưng khối 15 ngày cũ chưa hết, nên còn dùng tiết cũ.",
  "Chính thụ": "Khối 15 ngày bắt đầu đúng ngày tiết khí tới.",
  "Đặt nhuận": "Dùng lại một tiết thêm 15 ngày để ngày và tiết khí khớp nhau trở lại.",
  "Sách bổ": "Một cách tính cục khác của Kỳ Môn, theo tiết khí đang hành.",
  "Trực Phù": "Sao dẫn đầu của bàn, theo giờ.",
  "Trực Sử": "Cửa dẫn đầu của bàn, theo giờ.",
  "Bát môn": "Tám cửa Hưu, Sinh, Thương, Đỗ, Cảnh, Tử, Kinh, Khai, xoay theo giờ.",
  "Cửu tinh": "Chín sao từ Thiên Bồng tới Thiên Anh, gắn với 9 ô.",
  "Bát thần": "Tám thần từ Trực Phù tới Cửu Thiên, xếp theo giờ.",
  "Cửu cung": "Chín ô xếp theo hình vuông Lạc Thư, mỗi ô ứng một quẻ.",
  "Thiên bàn": "Lớp chữ trên, xoay theo giờ. Lớp dưới (địa bàn) đứng yên.",
  // Quẻ
  "Bát quái": "Tám quẻ gốc: Càn, Đoài, Ly, Chấn, Tốn, Khảm, Cấn, Khôn. Mỗi quẻ 3 vạch.",
  "Thể": "Nửa quẻ không có vạch động, đại diện cho người hỏi.",
  "Dụng": "Nửa quẻ có vạch động, đại diện cho việc được hỏi.",
  "Quẻ hỗ": "Quẻ ghép từ các vạch ở giữa của quẻ chủ. Sách dùng để xem việc diễn ra giữa chừng.",
  "Quẻ biến": "Quẻ có được sau khi đổi các vạch động, sách dùng để xem kết cục.",
  "Quẻ chủ": "Quẻ có được lúc đầu.",
  "Hào động": "Vạch đổi từ âm sang dương hoặc ngược lại.",
  "Thế": "Vạch đại diện cho người hỏi. Vạch Ứng đối diện là người hoặc việc bên kia.",
  "Lục thân": "Năm tên gọi của các vạch: Phụ Mẫu, Huynh Đệ, Quan Quỷ, Thê Tài, Tử Tôn.",
  "Lục thần": "Sáu thần như Thanh Long, Chu Tước, gắn vào 6 vạch theo ngày gieo.",
  "Dụng thần": "Vạch ứng với điều mình hỏi, ví dụ hỏi tiền thì xem vạch Thê Tài.",
  "Nguyệt kiến": "Chi của tháng gieo quẻ, dùng để xét vạch mạnh hay yếu.",
  "Nhật thần": "Can chi của ngày gieo quẻ, dùng để xét vạch được giúp hay bị khắc.",
  "Tuần không": "Hai chi \"trống\" theo ngày gieo. Vạch gặp chi này coi như tạm vắng.",
  "Phục thần": "Tên lục thân không có trong quẻ. Sách tìm nó ẩn dưới một vạch của quẻ gốc cùng nhóm.",
  "Nạp giáp": "Cách gắn can chi vào từng vạch của quẻ.",
  // Chọn ngày
  "Nghi": "Sách nói ngày này nên làm việc đang chọn.",
  "Kỵ": "Sách nói ngày này nên tránh việc đang chọn.",
  "Đủ điều kiện": "Ngày đủ điều kiện theo sách: có thần tốt cho việc đang chọn, không có thần xấu, không xung tuổi, có giờ dùng được.",
  "Cần xem lại": "Ngày chưa đủ điều kiện: thiếu thần tốt, có cả thần xấu, hoặc chưa khai hướng lưng nhà. Trang không tự chọn những ngày này.",
  "Thập nhị trực": "12 tên Kiến, Trừ, Mãn… Bế, xoay vòng theo từng ngày trong tháng.",
  "Thiên Đức": "Thần tốt theo tháng. Sách xếp ngày có Thiên Đức vào nhóm tốt cho nhiều việc.",
  "Nguyệt Đức": "Thần tốt theo tháng, cùng nhóm với Thiên Đức.",
  "Thiên Ân": "Thần tốt theo can chi của ngày.",
  "Thiên Xá": "Thần tốt theo mùa, mỗi mùa có một ngày.",
  "Thiên Hỷ": "Thần tốt theo tháng, hay được xét khi cưới hỏi.",
  "Mẫu Thương": "Thần tốt theo mùa, hay được xét cho việc nhà, kho.",
  "Thiên Ất Quý Nhân": "Sao quý nhân theo can của ngày. Giờ có sao này là giờ có quý nhân.",
  "Tam hợp": "Ba chi hợp nhau thành một nhóm, như Thân, Tý, Thìn.",
  "Lục hợp": "Hai chi hợp đôi, như Tý với Sửu. Có 6 cặp.",
  "Tỷ hòa": "Chi của giờ trùng chi của ngày.",
  "Xung mệnh": "Ngày xung với tuổi người làm việc, như ngày Tý xung tuổi Ngọ.",
  "Thiên khắc địa xung": "Can ngày khắc can năm sinh, chi ngày xung chi năm sinh.",
  "Thiên tỷ địa xung": "Can ngày trùng can năm sinh, chi ngày xung chi năm sinh.",
  "Nhị thập bát tú": "28 sao luân phiên, mỗi ngày một sao. Sách không dùng để chọn ngày, lịch chỉ ghi để đối chiếu.",
  "Nguyệt Phá": "Ngày xung với tháng. Sách xếp là thần xấu lớn.",
  "Nguyệt Yếm": "Thần xấu theo tháng.",
  "Hoàng đạo": "Sáu thần tốt như Thanh Long, Minh Đường. Sáu thần còn lại là hắc đạo.",
  "Tọa nhà": "Hướng lưng nhà quay về. Làm việc nhà cần biết để xét xung.",
  "Điểm": "Điểm 0–10 chỉ để dễ so các mức của sách, không phải phần trăm may rủi.",
  "Bát Trạch": "Xem hướng nhà theo năm sinh: tìm cung mệnh, rồi xem 8 hướng tốt hay xấu.",
  "Đông tứ mệnh": "Người nhóm Đông (Khảm, Ly, Chấn, Tốn) hợp các hướng nhóm Đông. Nhóm Tây là Càn, Khôn, Cấn, Đoài.",
  "Tháng đại lợi": "Tục chọn tháng cưới theo tuổi cô dâu. Sách cổ chép lại để bác bỏ, nên KHK chỉ báo, không tính điểm.",
  "Kim Lâu": "Tục tránh cưới hỏi, làm nhà vào năm tuổi mụ chia 9 dư 1, 3, 6 hoặc 8.",
  "Mượn tuổi": "Chủ nhà phạm tuổi thì nhờ người không phạm đứng lễ động thổ thay.",
  "Giờ hoàng đạo": "Sáu giờ trong ngày có thần tốt, tính theo chi của ngày.",
  "Ngày hoàng đạo": "Ngày gặp một trong sáu thần tốt.",
  "Thần sát trong ngày": "Các thần tốt, thần xấu của ngày. Tốt hay xấu còn tùy việc, xem ở mục Chọn ngày.",
  "Tam Nương": "Sáu ngày âm lịch 3, 7, 13, 18, 22, 27. Dân gian tránh làm việc lớn.",
  "Nguyệt Kỵ": "Ba ngày âm lịch 5, 14, 23. Dân gian tránh đi xa, khởi sự.",
  "Nên tránh mặt": "Người phụ có tuổi xung với ngày thì nên vắng mặt lúc làm lễ. Điểm của ngày không đổi.",
  "Hoang Ốc": "Tục tính tuổi mụ để biết năm nên tránh làm nhà.",
  "Tam Tai": "Tục dân gian: ba năm liền tính theo tuổi, như tuổi Thân, Tý, Thìn gặp năm Dần, Mão, Thìn.",
  "Tục lệ Việt": "Các tục dân gian Việt khi chọn năm làm việc lớn. Sách cổ Trung Hoa mà KHK dùng không có các tục này.",
  // Phong thủy
  "Phong thủy": "Cách người xưa xét nhà ở: hướng nhà, đất quanh nhà, bố trí trong nhà và thời vận.",
  "Dương trạch": "Dương trạch là nhà ở của người sống. Âm trạch là mộ phần.",
  "La bàn": "Đồ đo hướng. Ứng dụng la bàn trên điện thoại cũng cho ra số độ.",
  "24 sơn": "La bàn chia 24 phần bằng nhau, mỗi phần 15 độ, mỗi phần có một tên như Tý, Ngọ.",
  "Tọa hướng": "Tọa là phía sau lưng nhà, hướng là phía mặt nhà nhìn ra. Hai phía đối nhau.",
  "Chính châm": "Vòng chính trên la bàn, dùng để đọc hướng nhà.",
  "Cung mệnh": "Một trong tám quẻ, tính từ năm sinh và nam hay nữ. Cho biết phương nào hợp với người đó.",
  "Du niên": "Cách gắn tám sao tốt xấu cho tám phương, tính từ cung mệnh của người.",
  "Sinh Khí": "Sao tốt. Phương có sao này hợp để mở cửa và ở.",
  "Thiên Ất (Bát Trạch)": "Sao tốt, sách Việt hay gọi là Thiên Y.",
  "Diên Niên": "Sao tốt, ứng sao Vũ Khúc.",
  "Phục Vị": "Phương trùng với cung mệnh của người. Sách xếp vào phương tốt.",
  "Họa Hại": "Sao xấu. Sách dặn phương sao xấu để đặt bếp, cối xay, chuồng.",
  "Lục Sát": "Sao xấu, ứng sao Văn Khúc. Phương sao xấu sách dặn để đặt chỗ phụ.",
  "Ngũ Quỷ": "Sao xấu, ứng sao Liêm Trinh. Phương sao xấu sách dặn để đặt chỗ phụ.",
  "Tuyệt Mệnh": "Sao xấu, ứng sao Phá Quân. Phương sao xấu sách dặn để đặt chỗ phụ.",
  "Tứ linh": "Bốn phía quanh nhà: trái, phải, trước, sau. Sách nói đủ cả bốn là đất quý nhất.",
  "Loan đầu": "Xét hình đất, nước, đường đi quanh nhà.",
  "Nội hình": "Hình thế bên trong nhà: cửa, lối đi, dáng nhà, chỗ đặt bếp.",
  "Minh đường (nhà)": "Khoảng trống sáng sủa trước cửa nhà.",
  "Xuyên tâm sát": "Cửa trước và cửa sau thẳng một đường xuyên qua nhà. Sách xếp vào kỵ.",
  "Tiệt lộ phân phòng": "Ngăn nhà bằng tường và mở cửa riêng, thì phần bên trong được xét riêng từ cửa đó.",
  "Hỏa am": "Tên sách gọi bếp. Sách dặn đặt bếp ở phương xấu, không đặt ở phương tốt.",
  "Cửa Quỷ": "Đúng giữa phía Đông Bắc. Sách dặn không mở cửa ngay chỗ này.",
  "Tương sinh": "Hành này nuôi hành kia: cây cháy thành lửa, lửa thành tro đất, đất chứa kim, kim tụ nước, nước nuôi cây.",
  "Tương khắc": "Hành này chế hành kia: rễ cây xuyên đất, đất ngăn nước, nước dập lửa, lửa nung kim, dao chặt cây.",
  "Sao sinh phương": "So hành của sao với hành của phương. Sinh nhau thường tốt, khắc nhau thường xấu.",
  "Tam nguyên": "Vòng 180 năm, gồm ba chặng 60 năm: Thượng, Trung, Hạ nguyên.",
  "Vận": "Một chặng 20 năm trong vòng 180 năm. Hiện là vận 9, từ 2024 đến 2043.",
  "Sao năm": "Mỗi năm một trong chín sao vào giữa nhà, tám sao kia rải ra tám phương. Đổi sao ở Lập Xuân.",
  "Trung cung": "Ô ở giữa trong lưới chín ô.",
  "Huyền Không": "Một phái phong thủy xét nhà theo thời vận: nhà xây năm nào thì sao của vận đó bay quanh nhà.",
  "Kiêm hướng": "Hướng nhà lệch sang phần bên cạnh của la bàn. Lệch nhiều thì phải tính khác; nên đo lại ở vài chỗ.",
  "Phi tinh": "Chín con số bay quanh nhà theo năm nhà xây. Mỗi ô có ba số: vận, sơn, hướng.",
  "Vận bàn": "Số to giữa mỗi ô: lấy từ vận lúc nhà xây.",
  "Sơn tinh": "Số nhỏ bên trái mỗi ô. Sách cho là lo về người trong nhà.",
  "Hướng tinh": "Số nhỏ bên phải mỗi ô. Sách cho là lo về tiền của.",
  "Thất tinh đả kiếp": "Cách mượn trước khí vận sau khi hai sao mạnh cùng ở trước mặt nhà. Kém hơn đáo sơn đáo hướng.",
  "Hợp thập": "Mỗi phương hai số cộng lại bằng 10. Sách nói cách này tốt lâu dài.",
  "Tam ban": "Ba số trong mỗi ô thuộc cùng một bộ 1-4-7, 2-5-8 hoặc 3-6-9.",
  "Sao tháng": "Mỗi tháng một sao vào giữa nhà. Tháng Ngũ Hoàng vào giữa thì cả tháng không nên động thổ.",
  "Đáo sơn đáo hướng": "Sao mạnh nằm đúng chỗ: sau lưng cho người, trước mặt cho của. Sách nói tốt.",
  "Thượng sơn hạ thủy": "Sao mạnh nằm ngược chỗ. Sách nói kỵ nhất khi đặt hướng.",
  "Nhập tù": "Lúc khí của căn nhà suy, tính theo số ở giữa bàn hướng.",
  "Phục ngâm": "Bàn sao trùng khít với vị trí gốc. Sách nói rất xấu.",
  "Sao thế": "Số thay vào khi hướng nhà lệch nhiều sang phần bên cạnh.",
  "Thước Lỗ Ban": "Thước đo cửa chia 8 cung tốt xấu; đo cửa cho rơi vào cung tốt. Sách tính theo thước thợ, không ghi ra cm.",
  "Môn Quang": "Sao dùng để chọn ngày làm hoặc sửa cửa.",
  "Vật trấn": "Vật đặt để đè chỗ xấu khi chưa sửa nhà được, ví dụ tảng đá có chữ.",
  "Thành môn": "Hai phương nằm hai bên phía trước mặt nhà, nơi sách nói có thể đón thêm khí.",
  "Chính thần": "Phương mang số của vận đang chạy; sách nói hợp đất cao.",
  "Linh thần": "Phương đối diện chính thần; sách nói hợp chỗ thấp, có nước.",
  "Thái Tuế (phương)": "Phương ứng với con giáp của năm; sách dặn không xây sửa phạm vào.",
  "Long mạch": "Dải đất cao chạy liền nhau, sách ví như con rồng; khí đi theo dải đất đó.",
  "Tài thành": "Việc người sửa thế đất: cắt chỗ thừa, bù chỗ thiếu.",
  "Sa thủy": "Sa là gò, bờ đất bao quanh nhà; thủy là nước.",
  "Thủy khẩu": "Chỗ nước của cả khu chảy ra ngoài.",
  "Hãn môn": "Hai gò đứng hai bên cửa nước như hai cánh cổng.",
  "Nội đường": "Khoảng trống sát ngay phía trước nhà.",
  "Trấn yểm": "Chuyện dân gian về chôn vật để khóa khí một vùng; chưa có sách.",
  "Thạch Cảm Đương": "Tảng đá khắc chữ, đặt ở chỗ đường đâm thẳng vào nhà.",
};

// Một tên có thể thuộc hai nhóm (ví dụ "Thượng nguyên" ở Kỳ Môn là 5 ngày, ở Phong thủy là 60 năm).
// GLOSS giữ mục đầu tiên; GLOSS_ALL giữ hết để chọn theo nhóm của trang (thuộc tính data-gloss-group).
const GLOSS = new Map(), GLOSS_ALL = new Map();
for (const [group, term, def, src, ...alias] of GLOSS_ROWS) {
  const e = { group, term, def, src, plain: GLOSS_PLAIN[term] || def };
  for (const k of [term, ...alias]) {
    const key = k.toLowerCase();
    if (!GLOSS.has(key)) GLOSS.set(key, e);
    GLOSS_ALL.set(key, [...(GLOSS_ALL.get(key) || []), e]);
  }
}
function glossPick(key, el) {
  const all = GLOSS_ALL.get(key);
  if (!all) return null;
  const g = el && el.closest && el.closest("[data-gloss-group]");
  return (g && all.find((e) => e.group === g.dataset.glossGroup)) || all[0];
}
function glossFind(text, el) {
  const t = (text || "").replace(/\s+/g, " ").trim().toLowerCase();
  if (!t) return null;
  if (GLOSS.has(t)) return glossPick(t, el);
  const head = t.split(/ · | – |: |\(/)[0].trim();
  return GLOSS.has(head) ? glossPick(head, el) : null;
}

// Gắn ⓘ (nay là gạch chấm dưới chữ): các chỗ là thuật ngữ (đầu cung, nhãn trụ, thập thần, cửa, nhãn lịch…).
const GLOSS_SPOTS = [
  ".cung-head b", ".tuvi ul.main li", ".pillar .lbl", ".pillar .god", ".divider", ".qimen .door", ".qimen .cung-head b",
  ".hex small", ".cn-day dt", ".cn-day .chip", ".legend span", "#mon-title",
  ".hn-label", ".chip small", ".hn-mai-chips .chip", ".tuvi .center strong", ".dayun .step small",
  ".tuvi .minor span", ".tuvi .rings span", ".cung-head .tk", ".legend .vn-note", ".bt [data-gloss]", ".lv-day .badge",
  ".tuvi .aux > span", ".pc [data-gloss]", ".mh [data-gloss]", ".pt [data-gloss]", ".lv-day .lv-tiet",
];
function glossText(el) {
  // Lấy chữ đầu tiên của phần tử, bỏ phần chữ Hán đi kèm (và nút ⓘ kiểu cũ, lớp .gl, nếu còn).
  for (const n of el.childNodes) {
    if (n.nodeType === 3 && n.textContent.trim()) return n.textContent;
    if (n.nodeType === 1 && !n.classList.contains("gl") && !n.classList.contains("han") && n.textContent.trim()) return n.textContent;
  }
  return "";
}
// Mọi chỗ thuật ngữ đều chạm thẳng vào chữ (gạch chấm mảnh bên dưới), không còn nút "i" riêng.
// Đoạn văn có data-gloss-scan: tự tìm thuật ngữ trong câu và gạch chấm lần xuất hiện đầu của mỗi thuật ngữ.
const GLOSS_DENSE = ".tuvi, .pillars, .qimen, .cn-grid, .lv-grid, .hex, .pt-ring, .pt-nien";
let GLOSS_RE = null;
function glossRe() {
  if (GLOSS_RE) return GLOSS_RE;
  // Chỉ tự tìm tên có từ hai chữ trở lên: tên một chữ (Mệnh, Sinh, Vận…) dễ khớp nhầm, chỉ tra qua data-gloss.
  // Tên có ngoặc (ví dụ "Thiên Ất (Bát Trạch)") cũng chỉ tra qua data-gloss.
  const keys = [...GLOSS.keys()].filter((k) => !k.includes("(") && k.includes(" "))
    .sort((a, b) => b.length - a.length).map((k) => k.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  GLOSS_RE = new RegExp(`(?<![\\p{L}\\p{N}])(${keys.join("|")})(?![\\p{L}\\p{N}])`, "giu");
  return GLOSS_RE;
}
function glossMark(el, e) {
  if (el.classList.contains("gl-t")) return;
  el.classList.add("gl-t"); el.tabIndex = 0; el.setAttribute("role", "button");
  el.setAttribute("aria-expanded", "false"); el.dataset.term = e.term.toLowerCase();
  glossShort(el, e);
}
// Chế độ "Kèm nghĩa": một dòng nghĩa nhỏ ngay dưới thuật ngữ (trừ chỗ dày chữ như ô lá số, trụ, lưới lịch).
function glossShort(el, e) {
  const has = el.nextElementSibling && el.nextElementSibling.classList.contains("gl-short");
  const want = document.documentElement.dataset.gloss === "kem" && !el.closest(GLOSS_DENSE + ", .gl-pop, .gl-short, summary, h1, h2");
  if (want && !has) {
    const s = document.createElement("span"); s.className = "gl-short"; s.setAttribute("aria-hidden", "true");
    s.textContent = e.plain.split(/(?<=\.)\s/)[0];
    el.after(s);
  } else if (!want && has) el.nextElementSibling.remove();
}
function glossScan(host, seen) {
  const re = glossRe();
  const walk = document.createTreeWalker(host, NodeFilter.SHOW_TEXT, { acceptNode: (n) =>
    n.parentElement.closest(".gl-t, .gl-short, button, a, summary, input, textarea, select, .hanzi, [lang='zh-Hant'], svg") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT });
  const nodes = [];
  for (let n = walk.nextNode(); n; n = walk.nextNode()) nodes.push(n);
  for (const n of nodes) {
    const text = n.textContent;
    re.lastIndex = 0;
    let m, last = 0;
    const frag = document.createDocumentFragment();
    while ((m = re.exec(text))) {
      const e = glossPick(m[1].toLowerCase(), host);
      if (!e || seen.has(e.term)) continue;
      seen.add(e.term);
      frag.append(text.slice(last, m.index));
      const sp = document.createElement("span"); sp.textContent = m[1]; glossMark(sp, e);
      frag.append(sp); last = m.index + m[1].length;
    }
    if (last) { frag.append(text.slice(last)); n.replaceWith(frag); }
  }
}
function glossAttach(root) {
  root = root || document;
  for (const el of root.querySelectorAll(GLOSS_SPOTS.join(","))) {
    if (el.classList.contains("gl-t") || el.closest(".gl-pop, button, a, summary")) continue;
    let e = glossFind(el.dataset.gloss || glossText(el), el); // data-gloss: chỗ gọi chỉ định sẵn mục cần tra
    if (el.matches(".tuvi ul.main li, .tuvi .aux > span, .tuvi .minor span, .tuvi .rings span")) e = glossFind(glossText(el).trim() + " (sao)") || e;
    if (e) glossMark(el, e);
  }
  for (const host of root.querySelectorAll("[data-gloss-scan]")) {
    if (host.dataset.glossDone) continue;
    host.dataset.glossDone = "1";
    glossScan(host, new Set([...host.querySelectorAll(".gl-t")].map((x) => (GLOSS.get(x.dataset.term) || {}).term)));
  }
  glossFab();
}

// Thẻ nghĩa. Màn hẹp: tấm kính trượt lên từ đáy, kéo xuống để đóng. Màn rộng: thẻ nổi cạnh chữ.
// Ba tầng: nghĩa một câu; "Ở đây" (data-ctx của chỗ đang xem, nếu có); chi tiết và nguồn. Thuật ngữ nhắc tới trong thẻ
// cũng chạm được, có nút quay lại.
let glossPop = null;
// Thẻ rộng theo cỡ chữ đang chọn (cụm nút chữ), để chữ to không làm thẻ quá dài.
function glossScale() { return { to: 1.15, "rat-to": 1.3 }[document.documentElement.dataset.text] || 1; }
const glossNarrow = () => window.matchMedia("(max-width: 720px)").matches;
function glossClose() {
  if (!glossPop) return;
  if (glossPop.btn) glossPop.btn.setAttribute("aria-expanded", "false");
  glossPop.el.remove(); glossPop = null;
}
function glossEl(tag, cls, text) { const x = document.createElement(tag); if (cls) x.className = cls; if (text != null) x.textContent = text; return x; }
function glossBody(pop, e, host) {
  const top = glossEl("div", "gl-top");
  if (pop.stack.length) {
    const back = glossEl("button", "gl-back", "‹ " + pop.stack[pop.stack.length - 1].term.replace(/ \((.*)\)$/, ""));
    back.type = "button"; back.setAttribute("aria-label", "Quay lại");
    back.onclick = () => { const prev = pop.stack.pop(); glossBody(pop, prev, null); };
    top.append(back);
  }
  const t = glossEl("strong", "serif", e.term.replace(/ \((sao|Bát Tự|thần|Bát Trạch|nhà)\)$/, ""));
  top.append(t);
  const kids = [top, glossEl("p", "gl-plain", e.plain)];
  const ctx = host && host.closest && host.closest("[data-ctx]");
  if (ctx && ctx.dataset.ctx) { const c = glossEl("p", "gl-ctx"); c.append(glossEl("b", null, "Ở đây "), ctx.dataset.ctx); kids.push(c); }
  if (e.def !== e.plain) {
    const more = glossEl("details", "gl-more");
    more.append(glossEl("summary", null, "Xem chi tiết"), glossEl("p", null, e.def));
    kids.push(more);
  }
  // Thuật ngữ liên quan có trong lời giải: chạm để xem tiếp.
  const rel = [];
  const re = glossRe(); re.lastIndex = 0;
  for (const m of `${e.plain} ${e.def}`.matchAll(re)) {
    const all = GLOSS_ALL.get(m[1].toLowerCase()) || [];
    const x = all.find((y) => y.group === e.group) || all[0]; // tên trùng hai nhóm: lấy mục cùng nhóm
    if (x && x.term !== e.term && !rel.includes(x)) rel.push(x);
  }
  if (rel.length) {
    const r = glossEl("div", "gl-rel");
    for (const x of rel.slice(0, 6)) {
      const b = glossEl("button", "chip", x.term.replace(/ \((.*)\)$/, "")); b.type = "button";
      b.onclick = () => { pop.stack.push(pop.e); glossBody(pop, x, null); };
      r.append(b);
    }
    kids.push(r);
  }
  const hz = typeof hanLine === "function" && host ? hanLine((host.querySelector(".han") || host).textContent) : null;
  if (hz) kids.push(hz);
  kids.push(glossEl("small", null, `Nguồn: ${e.src}`));
  pop.e = e;
  pop.body.replaceChildren(...kids);
  pop.el.setAttribute("aria-label", e.term);
}
function glossOpen(btn, entry) {
  const e = entry || GLOSS.get(btn && btn.dataset.term);
  if (!e) return;
  if (glossPop && btn && glossPop.btn === btn) return glossClose();
  glossClose();
  if (typeof hanClose === "function") hanClose();
  const sheet = glossNarrow() || !btn;
  const el = glossEl("div", "gl-pop" + (sheet ? " gl-sheet" : ""));
  el.setAttribute("role", "dialog");
  const body = glossEl("div", "gl-body");
  if (sheet) {
    const grip = glossEl("span", "gl-grip"); grip.setAttribute("aria-hidden", "true");
    const x = glossEl("button", "gl-x", "×"); x.type = "button"; x.setAttribute("aria-label", "Đóng");
    x.onclick = glossClose;
    el.append(grip, x);
  }
  el.append(body);
  glossPop = { el, btn, body, stack: [], e };
  glossBody(glossPop, e, btn);
  document.body.append(el);
  if (sheet) {
    // Kéo tấm xuống quá 70px thì đóng.
    let y0 = null;
    el.addEventListener("touchstart", (ev) => { y0 = el.scrollTop <= 0 ? ev.touches[0].clientY : null; }, { passive: true });
    el.addEventListener("touchmove", (ev) => { if (y0 != null) el.style.transform = `translateY(${Math.max(0, ev.touches[0].clientY - y0)}px)`; }, { passive: true });
    el.addEventListener("touchend", (ev) => {
      if (y0 != null && ev.changedTouches[0].clientY - y0 > 70) glossClose(); else el.style.transform = "";
      y0 = null;
    });
  } else {
    const r = btn.getBoundingClientRect(), w = Math.min(Math.round(340 * glossScale()), window.innerWidth - 24);
    el.style.width = w + "px";
    el.style.left = Math.max(12, Math.min(window.innerWidth - w - 12, r.left + r.width / 2 - w / 2)) + window.scrollX + "px";
    const below = r.bottom + 8 + el.offsetHeight < window.innerHeight;
    el.style.top = (below ? r.bottom + 8 : r.top - el.offsetHeight - 8) + window.scrollY + "px";
  }
  if (btn) btn.setAttribute("aria-expanded", "true");
}

// Nút nổi "典": mở danh sách thuật ngữ có trên trang đang xem, kèm cụm hai nút Gọn / Kèm nghĩa.
const GLOSS_MODE_KEY = "khk.gloss";
function glossMode(m) {
  const root = document.documentElement;
  if (m) { root.dataset.gloss = m; try { localStorage.setItem(GLOSS_MODE_KEY, m); } catch (_) { /* máy chặn lưu */ } }
  else { try { root.dataset.gloss = localStorage.getItem(GLOSS_MODE_KEY) === "kem" ? "kem" : "gon"; } catch (_) { root.dataset.gloss = "gon"; } }
  for (const el of document.querySelectorAll(".gl-t")) { const e = GLOSS.get(el.dataset.term); if (e) glossShort(el, e); }
}
function glossFab() {
  const main = document.querySelector("main");
  const terms = main ? [...new Set([...main.querySelectorAll(".gl-t")].map((x) => x.dataset.term))] : [];
  let fab = document.getElementById("gloss-fab");
  if (!fab) {
    fab = glossEl("button", "gloss-fab"); fab.id = "gloss-fab"; fab.type = "button";
    fab.setAttribute("aria-label", "Nghĩa các từ trên trang này");
    const g = glossEl("span", "serif", "典"); g.setAttribute("aria-hidden", "true");
    fab.append(g, glossEl("b", "gloss-n"));
    fab.onclick = (ev) => { ev.stopPropagation(); glossList(); };
    document.body.append(fab);
    // K-14: trên điện thoại nút che chữ khi đọc. Cuộn xuống thì nút lui khỏi màn hình (CSS chỉ áp ở màn hẹp),
    // cuộn lên một chút là hiện lại.
    let lastY = window.scrollY;
    window.addEventListener("scroll", () => {
      const y = window.scrollY, d = y - lastY;
      if (Math.abs(d) < 8) return;
      fab.classList.toggle("is-away", d > 0 && y > 80);
      lastY = y;
    }, { passive: true });
  }
  // Chỉ ghi khi đổi, để không tự gây thêm thay đổi DOM (MutationObserver sẽ gọi lại vòng lặp).
  if (fab.hidden !== terms.length < 2) fab.hidden = terms.length < 2;
  const n = fab.querySelector(".gloss-n");
  if (n.textContent !== String(terms.length)) n.textContent = String(terms.length);
}
function glossList() {
  const main = document.querySelector("main");
  const terms = [...new Set([...main.querySelectorAll(".gl-t")].map((x) => x.dataset.term))].map((k) => GLOSS.get(k)).filter(Boolean);
  glossClose();
  const el = glossEl("div", "gl-pop gl-sheet gl-list"); el.setAttribute("role", "dialog"); el.setAttribute("aria-label", "Từ trên trang này");
  const x = glossEl("button", "gl-x", "×"); x.type = "button"; x.setAttribute("aria-label", "Đóng"); x.onclick = glossClose;
  const seg = glossEl("div", "gl-seg"); seg.setAttribute("role", "group"); seg.setAttribute("aria-label", "Cách hiện nghĩa");
  for (const [m, t] of [["gon", "Gọn"], ["kem", "Kèm nghĩa"]]) {
    const b = glossEl("button", null, t); b.type = "button";
    b.setAttribute("aria-pressed", String(document.documentElement.dataset.gloss === m));
    b.onclick = (ev) => { ev.stopPropagation(); glossMode(m); for (const y of seg.children) y.setAttribute("aria-pressed", String(y === b)); };
    seg.append(b);
  }
  const list = glossEl("dl", "gl-terms");
  for (const e of terms) {
    const dt = glossEl("dt"); const b = glossEl("button", "chip", e.term.replace(/ \((.*)\)$/, "")); b.type = "button";
    b.onclick = (ev) => { ev.stopPropagation(); glossOpen(null, e); };
    dt.append(b); list.append(dt, glossEl("dd", null, e.plain));
  }
  const body = glossEl("div", "gl-body");
  body.append(glossEl("strong", "serif", "Từ trên trang này"), seg, list);
  el.append(glossEl("span", "gl-grip"), x, body);
  document.body.append(el);
  glossPop = { el, btn: null, body, stack: [], e: null };
}

document.addEventListener("click", (ev) => {
  const b = ev.target.closest && ev.target.closest(".gl-t");
  if (b) { ev.preventDefault(); ev.stopPropagation(); glossOpen(b); return; }
  if (glossPop && !ev.target.closest(".gl-pop")) glossClose();
}, true);
document.addEventListener("keydown", (ev) => {
  // preventDefault: báo cho bảng giải thích ô (huong-dan.js) biết phím Escape này đã dùng để đóng thẻ chú giải.
  if (ev.key === "Escape" && glossPop) { const b = glossPop.btn || document.getElementById("gloss-fab") || document.body; glossClose(); b.focus({ preventScroll: true }); ev.preventDefault(); return; }
  if ((ev.key === "Enter" || ev.key === " ") && ev.target.classList && ev.target.classList.contains("gl-t")) { ev.preventDefault(); glossOpen(ev.target); }
});
window.addEventListener("resize", () => { if (glossPop && !glossPop.el.classList.contains("gl-sheet")) glossClose(); });
glossMode();
new MutationObserver(() => { clearTimeout(glossAttach.t); glossAttach.t = setTimeout(() => glossAttach(document.querySelector("main")), 60); })
  .observe(document.documentElement, { childList: true, subtree: true });

// Mục "Chữ Hán" của trang Từ điển: mỗi ô một chữ và âm đọc; chạm vào chữ để xem nghĩa (han.js lo phần thẻ).
function hanDict(s) {
  if (typeof HAN_GROUPS === "undefined") return "";
  const groups = HAN_GROUPS.map(([g, rows]) => [g, rows.filter(([c, r, m]) => !s || c === s || `${r} ${m}`.toLowerCase().includes(s))]).filter(([, rows]) => rows.length);
  if (!groups.length) return "";
  return h("details", { class: "card dict-group dict-han", open: !!s },
    h("summary", {}, h("span", { class: "serif" }, "Chữ Hán"), h("small", {}, `${groups.reduce((n, [, rows]) => n + rows.length, 0)} chữ`)),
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
      const rows = GLOSS_ROWS.filter((r) => r[0] === g && (!s || [...r.slice(1), GLOSS_PLAIN[r[1]] || ""].join(" ").toLowerCase().includes(s)));
      if (!rows.length) return null;
      // Mỗi nhóm là một ngăn gấp: mở trang chỉ thấy danh sách nhóm (trước đây trang dài hơn 50 màn điện thoại); đang tìm thì mở sẵn.
      return h("details", { class: "card dict-group", open: !!s }, h("summary", {}, h("span", { class: "serif" }, g), h("small", {}, `${rows.length} mục`)),
        h("dl", {}, rows.flatMap(([, term, def, src]) => {
          const plain = GLOSS_PLAIN[term] || def;
          return [h("dt", {}, term.replace(/ \((sao|Bát Tự|thần)\)$/, "")),
            h("dd", {}, plain, h("small", { class: "dict-src" }, plain === def ? `Nguồn: ${src}` : `Chi tiết: ${def} · Nguồn: ${src}`))];
        })));
    }).filter(Boolean), hanDict(s));
  };
  q.addEventListener("input", draw);
  draw();
  $("result").replaceChildren(list);
}
