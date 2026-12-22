/* Chữ Hán: chạm (hoặc rê chuột) vào chữ Hán trên trang để xem âm Hán Việt và nghĩa ngắn của chữ.
   Chỉ giải nghĩa CHỮ theo tự điển Hán Việt thông dụng, không luận cát hung. Âm đọc phải khớp web/han_viet.py
   và các bảng tên của skill (ca kiểm web/tests/test_han.py). Chữ nào chưa có trong bảng thì để nguyên, không đoán.
   Tệp tự đứng được (trang hom-nay.html nạp riêng, không có app.js). */
"use strict";

// Mỗi dòng: chữ, âm Hán Việt, nghĩa ngắn. Xếp theo nhóm; trang Từ điển in đúng thứ tự này.
const HAN_GROUPS = [
  ["Thiên can", [
    ["甲", "Giáp", "can thứ 1, dương Mộc"], ["乙", "Ất", "can thứ 2, âm Mộc"], ["丙", "Bính", "can thứ 3, dương Hỏa"],
    ["丁", "Đinh", "can thứ 4, âm Hỏa"], ["戊", "Mậu", "can thứ 5, dương Thổ"], ["己", "Kỷ", "can thứ 6, âm Thổ"],
    ["庚", "Canh", "can thứ 7, dương Kim"], ["辛", "Tân", "can thứ 8, âm Kim"], ["壬", "Nhâm", "can thứ 9, dương Thủy"],
    ["癸", "Quý", "can thứ 10, âm Thủy"],
  ]],
  ["Địa chi", [
    ["子", "Tý", "chi thứ 1, con chuột, 23 đến 1 giờ; đọc Tử là con"], ["丑", "Sửu", "chi thứ 2, con trâu, 1 đến 3 giờ"],
    ["寅", "Dần", "chi thứ 3, con hổ, 3 đến 5 giờ"], ["卯", "Mão", "chi thứ 4, con mèo, 5 đến 7 giờ"],
    ["辰", "Thìn", "chi thứ 5, con rồng, 7 đến 9 giờ"], ["巳", "Tỵ", "chi thứ 6, con rắn, 9 đến 11 giờ"],
    ["午", "Ngọ", "chi thứ 7, con ngựa, 11 đến 13 giờ"], ["未", "Mùi", "chi thứ 8, con dê, 13 đến 15 giờ; đọc Vị là chưa"],
    ["申", "Thân", "chi thứ 9, con khỉ, 15 đến 17 giờ"], ["酉", "Dậu", "chi thứ 10, con gà, 17 đến 19 giờ"],
    ["戌", "Tuất", "chi thứ 11, con chó, 19 đến 21 giờ"], ["亥", "Hợi", "chi thứ 12, con lợn, 21 đến 23 giờ"],
  ]],
  ["Ngũ hành, bát quái", [
    ["木", "Mộc", "cây, gỗ; hành Mộc"], ["火", "Hỏa", "lửa; hành Hỏa"], ["土", "Thổ", "đất; hành Thổ"],
    ["金", "Kim", "vàng, kim loại; hành Kim"], ["水", "Thủy", "nước; hành Thủy"],
    ["陰", "Âm", "âm, bóng râm"], ["隂", "Âm", "âm, bóng râm (lối viết khác của 陰)"], ["陽", "Dương", "dương, mặt trời"],
    ["乾", "Càn", "quẻ Càn, tượng trời"], ["兌", "Đoài", "quẻ Đoài, tượng đầm"], ["離", "Ly", "quẻ Ly, tượng lửa; lìa"],
    ["震", "Chấn", "quẻ Chấn, tượng sấm"], ["巽", "Tốn", "quẻ Tốn, tượng gió"], ["坎", "Khảm", "quẻ Khảm, tượng nước; hố sâu"],
    ["艮", "Cấn", "quẻ Cấn, tượng núi"], ["坤", "Khôn", "quẻ Khôn, tượng đất"],
    ["天", "Thiên", "trời"], ["地", "Địa", "đất"], ["雷", "Lôi", "sấm"], ["風", "Phong", "gió"], ["山", "Sơn", "núi"],
    ["澤", "Trạch", "đầm, ao hồ"], ["爲", "Vi", "là, làm"], ["為", "Vi", "là, làm"],
    ["卦", "Quái", "quẻ"], ["爻", "Hào", "một vạch của quẻ"],
  ]],
  ["Số đếm", [
    ["一", "Nhất", "một"], ["二", "Nhị", "hai"], ["三", "Tam", "ba"], ["四", "Tứ", "bốn"], ["五", "Ngũ", "năm"],
    ["六", "Lục", "sáu"], ["七", "Thất", "bảy"], ["八", "Bát", "tám"], ["九", "Cửu", "chín"], ["十", "Thập", "mười"],
  ]],
  ["Tiết khí, lịch", [
    ["日", "Nhật", "ngày; Mặt Trời"], ["月", "Nguyệt", "tháng; Mặt Trăng"], ["時", "Thời", "giờ, lúc"], ["旬", "Tuần", "tuần mười ngày"],
    ["曆", "Lịch", "lịch, phép tính ngày tháng"], ["節", "Tiết", "đốt, mốc; tiết trong năm"], ["氣", "Khí", "khí, hơi"],
    ["春", "Xuân", "mùa xuân"], ["夏", "Hạ", "mùa hạ"], ["秋", "Thu", "mùa thu"], ["冬", "Đông", "mùa đông"],
    ["立", "Lập", "đứng, dựng; bắt đầu"], ["分", "Phân", "chia đôi"], ["至", "Chí", "đến, tột cùng"],
    ["雨", "Vũ", "mưa"], ["驚", "Kinh", "giật mình, làm kinh động"], ["蟄", "Trập", "sâu bọ ngủ đông"], ["清", "Thanh", "trong"],
    ["明", "Minh", "sáng"], ["穀", "Cốc", "thóc lúa"], ["滿", "Mãn", "đầy"], ["芒", "Mang", "râu hạt lúa"],
    ["種", "Chủng", "hạt giống; gieo trồng"], ["暑", "Thử", "nóng"], ["處", "Xử", "ở, dừng lại"], ["露", "Lộ", "sương móc"],
    ["寒", "Hàn", "lạnh"], ["霜", "Sương", "sương giá"], ["降", "Giáng", "rơi xuống"], ["雪", "Tuyết", "tuyết"],
    ["白", "Bạch", "trắng"], ["小", "Tiểu", "nhỏ"], ["大", "Đại", "lớn"],
    ["建", "Kiến", "dựng lên"], ["除", "Trừ", "bỏ đi"], ["平", "Bình", "bằng, yên"], ["定", "Định", "yên định"],
    ["執", "Chấp", "cầm, nắm giữ"], ["破", "Phá", "phá vỡ"], ["危", "Nguy", "nguy, cheo leo"], ["成", "Thành", "nên, xong"],
    ["收", "Thu", "thu về, gặt"], ["開", "Khai", "mở"], ["閉", "Bế", "đóng"],
  ]],
  ["Tên mục, tên việc", [
    ["考", "Khảo", "xét, tra cứu"], ["經", "Kinh", "sách kinh, sách xưa làm gốc"], ["朔", "Sóc", "ngày mồng một, đầu tháng âm"], ["望", "Vọng", "ngày rằm, trăng tròn"], ["命", "Mệnh", "mệnh, số mệnh"], ["擇", "Trạch", "chọn"], ["典", "Điển", "sách mẫu mực, điển tịch"], ["祝", "Chúc", "khấn, lời khấn với thần linh; chúc"], ["羅", "La", "lưới; la bàn (羅盤 La bàn) dùng xem hướng"],
    ["紫", "Tử", "màu tím"], ["微", "Vi", "nhỏ, tinh vi"], ["字", "Tự", "chữ"], ["梅", "Mai", "cây mai"], ["花", "Hoa", "hoa"],
    ["式", "Thức", "phép, khuôn mẫu"], ["書", "Thư", "sách"], ["易", "Dịch", "đổi, trao đổi; Kinh Dịch"],
    ["囍", "Song Hỷ", "hai chữ Hỷ ghép lại, dùng trong lễ cưới"], ["聘", "Sính", "lễ hỏi, sính lễ"], ["修", "Tu", "sửa"],
    ["宅", "Trạch", "nhà ở"], ["市", "Thị", "chợ"], ["行", "Hành", "đi"], ["葬", "Táng", "chôn cất"],
    ["嫁", "Giá", "gả chồng"], ["娶", "Thú", "cưới vợ"], ["納", "Nạp", "nhận vào, nộp"], ["采", "Thái", "hái; lễ vật dạm hỏi"],
    ["問", "Vấn", "hỏi"], ["名", "Danh", "tên"], ["興", "Hưng", "dấy lên, khởi"], ["造", "Tạo", "làm ra, xây dựng"],
    ["動", "Động", "động, chạm đến"], ["移", "Di", "dời"], ["徙", "Tỷ", "dời chỗ ở"], ["交", "Giao", "trao, qua lại"],
    ["出", "Xuất", "ra, đi ra"], ["安", "An", "yên, đặt yên"], ["牀", "Sàng", "giường"],
  ]],
  ["Thập thần, lục thân, lục thần", [
    ["比", "Tỷ", "sánh, ngang nhau"], ["肩", "Kiên", "vai"], ["劫", "Kiếp", "cướp"], ["財", "Tài", "của cải"], ["食", "Thực", "ăn"],
    ["神", "Thần", "thần"], ["傷", "Thương", "tổn thương"], ["官", "Quan", "quan, chức quan"], ["偏", "Thiên", "lệch"],
    ["正", "Chính", "ngay, chính"], ["殺", "Sát", "giết"], ["印", "Ấn", "con dấu"],
    ["父", "Phụ", "cha"], ["母", "Mẫu", "mẹ"], ["兄", "Huynh", "anh"], ["弟", "Đệ", "em trai"], ["孫", "Tôn", "cháu"],
    ["妻", "Thê", "vợ"], ["鬼", "Quỷ", "ma quỷ"], ["世", "Thế", "đời; hào Thế là phía mình"],
    ["青", "Thanh", "xanh"], ["龍", "Long", "rồng"], ["朱", "Chu", "đỏ son"], ["雀", "Tước", "chim sẻ"], ["勾", "Câu", "cái móc"], ["常", "Thường", "bình thường, luôn luôn"],
    ["陳", "Trần", "bày ra"], ["螣", "Đằng", "rắn bay"], ["蛇", "Xà", "rắn"], ["虎", "Hổ", "hổ"], ["玄", "Huyền", "đen, sâu kín"],
    ["武", "Vũ", "võ, mạnh"], ["純", "Thuần", "thuần một"], ["遊", "Du", "đi rong"], ["魂", "Hồn", "hồn"], ["歸", "Quy", "trở về"],
  ]],
  ["Tên quẻ", [
    ["姤", "Cấu", "gặp gỡ"], ["遁", "Độn", "lánh đi"], ["遯", "Độn", "lánh đi"], ["否", "Bĩ", "bế tắc"], ["觀", "Quan", "xem, ngắm"],
    ["剝", "Bác", "bóc, lột"], ["晉", "Tấn", "tiến lên"], ["有", "Hữu", "có"], ["困", "Khốn", "bị vây, khốn"], ["萃", "Tụy", "tụ họp"],
    ["咸", "Hàm", "đều, cùng; cảm ứng"], ["蹇", "Kiển", "khó đi, trắc trở"], ["謙", "Khiêm", "khiêm nhường"], ["過", "Quá", "vượt qua, quá"],
    ["妹", "Muội", "em gái"], ["旅", "Lữ", "đi xa, ở trọ"], ["鼎", "Đỉnh", "cái vạc"], ["濟", "Tế", "qua sông; xong việc"],
    ["蒙", "Mông", "non dại, mờ"], ["渙", "Hoán", "tan, lìa"], ["訟", "Tụng", "kiện tụng"], ["同", "Đồng", "cùng"], ["人", "Nhân", "người"],
    ["豫", "Dự", "vui, sẵn sàng"], ["解", "Giải", "cởi, gỡ"], ["恆", "Hằng", "lâu bền"], ["升", "Thăng", "lên"], ["井", "Tỉnh", "giếng"],
    ["隨", "Tùy", "theo"], ["畜", "Súc", "chứa, nuôi"], ["家", "Gia", "nhà"], ["益", "Ích", "thêm, lợi"], ["無", "Vô", "không"],
    ["妄", "Vọng", "càn, bậy"], ["噬", "Phệ", "cắn"], ["嗑", "Hạp", "ngậm, khép lại"], ["頤", "Di", "cái cằm; nuôi"],
    ["蠱", "Cổ", "sâu độc; việc đổ nát"], ["屯", "Truân", "gian nan lúc đầu"], ["旣", "Ký", "đã"], ["既", "Ký", "đã"],
    ["革", "Cách", "đổi, thay"], ["豐", "Phong", "thịnh, lớn"], ["夷", "Di", "bị thương"], ["師", "Sư", "quân đội; thầy"],
    ["賁", "Bí", "trang sức"], ["損", "Tổn", "bớt"], ["睽", "Khuê", "trái lìa"], ["履", "Lý", "giày; giẫm, bước"], ["中", "Trung", "giữa"],
    ["孚", "Phu", "tin thật"], ["漸", "Tiệm", "dần dần"], ["復", "Phục", "trở lại"], ["臨", "Lâm", "tới gần"], ["泰", "Thái", "hanh thông"],
    ["壯", "Tráng", "mạnh"], ["夬", "Quải", "quyết"], ["需", "Nhu", "chờ đợi"],
  ]],
  ["Thần sát, chữ thường gặp", [
    ["不", "Bất", "không, chẳng"], ["事", "Sự", "việc"], ["亡", "Vong", "mất"], ["伏", "Phục", "nép, ẩn"], ["伐", "Phạt", "đánh, chặt"],
    ["倉", "Thương", "kho lúa"], ["儀", "Nghi", "phép tắc, nghi lễ"], ["元", "Nguyên", "đầu, gốc"], ["光", "Quang", "ánh sáng"],
    ["兵", "Binh", "lính, binh khí"], ["刑", "Hình", "hình phạt"], ["剋", "Khắc", "chế ngự"], ["匱", "Quỹ", "cái hòm"],
    ["厭", "Yếm", "chán ghét; trấn áp"], ["司", "Tư", "coi giữ"], ["合", "Hợp", "hợp, hòa hợp"], ["吉", "Cát", "tốt lành"],
    ["后", "Hậu", "vua; hoàng hậu"], ["吏", "Lại", "quan lại"], ["吠", "Phệ", "chó sủa"], ["和", "Hòa", "hòa, êm"], ["喜", "Hỷ", "vui mừng"],
    ["囊", "Nang", "cái túi"], ["堂", "Đường", "nhà chính"], ["墓", "Mộ", "mồ; kho chứa"], ["守", "Thủ", "giữ"], ["害", "Hại", "hại"],
    ["富", "Phú", "giàu"], ["寶", "Bảo", "báu"], ["將", "Tướng", "tướng; đọc Tương là sắp"], ["專", "Chuyên", "chuyên một"],
    ["對", "Đối", "đối diện"], ["巫", "Vu", "thầy cúng"], ["府", "Phủ", "kho, phủ"], ["廢", "Phế", "bỏ, hỏng"], ["往", "Vãng", "đi, đã qua"],
    ["後", "Hậu", "sau"], ["徳", "Đức", "đức, ơn lành"], ["德", "Đức", "đức, ơn lành"], ["心", "Tâm", "tim, lòng"], ["忌", "Kỵ", "kiêng, ghét"],
    ["恩", "Ân", "ơn"], ["招", "Chiêu", "vẫy gọi"], ["搖", "Dao", "lay động"], ["擊", "Kích", "đánh"], ["支", "Chi", "nhánh; địa chi"],
    ["星", "Tinh", "sao"], ["普", "Phổ", "khắp"], ["期", "Kỳ", "kỳ hạn"], ["死", "Tử", "chết"], ["民", "Dân", "dân"], ["池", "Trì", "ao"],
    ["災", "Tai", "tai họa"], ["焦", "Tiêu", "cháy sém"], ["煞", "Sát", "hung thần, sát khí"], ["牢", "Lao", "nhà giam"], ["狗", "Cẩu", "chó"],
    ["玉", "Ngọc", "ngọc"], ["王", "Vương", "vua; đọc Vượng là thịnh"], ["生", "Sinh", "sinh ra, sống"], ["用", "Dụng", "dùng"],
    ["相", "Tướng", "giúp; tể tướng"], ["社", "Xã", "thần đất"], ["祿", "Lộc", "lộc, bổng lộc"], ["禁", "Cấm", "cấm"], ["禍", "Họa", "tai vạ"],
    ["福", "Phúc", "phúc, điều lành"], ["空", "Không", "trống rỗng"], ["窮", "Cùng", "hết, khốn cùng"], ["符", "Phù", "bùa; thẻ làm tin"],
    ["續", "Tục", "nối tiếp"], ["耗", "Hao", "hao tổn"], ["聖", "Thánh", "bậc thánh"], ["虛", "Hư", "trống, hư không"], ["血", "Huyết", "máu"],
    ["衝", "Xung", "xông vào, xung nhau"], ["沖", "Xung", "xung nhau (lối viết khác của 衝)"], ["觸", "Xúc", "chạm"], ["護", "Hộ", "che chở"],
    ["貴", "Quý", "sang, quý"], ["賊", "Tặc", "giặc, trộm"], ["赦", "Xá", "tha"], ["路", "Lộ", "đường"], ["遇", "Ngộ", "gặp"],
    ["重", "Trùng", "lặp lại; đọc Trọng là nặng"], ["願", "Nguyện", "mong, nguyện"], ["馬", "Mã", "ngựa"], ["驛", "Dịch", "trạm ngựa"],
    ["鳴", "Minh", "kêu, hót"], ["刃", "Nhận", "lưỡi dao"], ["醫", "Y", "chữa bệnh, thầy thuốc"],
    ["太", "Thái", "rất, lớn"], ["限", "Hạn", "hạn, mốc"], ["流", "Lưu", "trôi, lưu chuyển"], ["直", "Trực", "thẳng; đang phiên"],
    ["轉", "Chuyển", "xoay"], ["盤", "Bàn", "mâm, bàn"],
  ]],
  ["Tên sách", [
    ["斗", "Đẩu", "cái đấu; sao Đẩu"], ["數", "Số", "số, phép tính"], ["全", "Toàn", "trọn vẹn"], ["卷", "Quyển", "quyển sách"],
    ["淵", "Uyên", "vực sâu"], ["海", "Hải", "biển"], ["通", "Thông", "suốt, thông"], ["會", "Hội", "họp lại"], ["增", "Tăng", "thêm"],
    ["刪", "San", "bỏ bớt"], ["卜", "Bốc", "bói"], ["協", "Hiệp", "hòa hợp"], ["紀", "Kỷ", "ghi chép; kỷ cương"], ["辨", "Biện", "phân biệt"],
    ["方", "Phương", "phương hướng"], ["欽", "Khâm", "kính; do vua ban"],
  ]],
  // Tên sao còn thiếu ở các nhóm trên; Tâm, Đẩu, Hư, Nguy, Tỉnh, Quỷ, Tinh đã có.
  ["Nhị thập bát tú", [
    ["宿", "Tú", "chòm sao; đọc Túc là nghỉ lại"], ["政", "Chính", "việc cai quản; thất chính là bảy diệu"],
    ["角", "Giác", "cái sừng; sao Giác"], ["亢", "Cang", "cổ họng; sao Cang"], ["氐", "Đê", "gốc rễ; sao Đê"],
    ["房", "Phòng", "buồng; sao Phòng"], ["尾", "Vĩ", "đuôi; sao Vĩ"], ["箕", "Cơ", "cái nia; sao Cơ"],
    ["牛", "Ngưu", "trâu bò; sao Ngưu"], ["女", "Nữ", "con gái; sao Nữ"], ["室", "Thất", "nhà; sao Thất"],
    ["壁", "Bích", "vách tường; sao Bích"], ["奎", "Khuê", "sao Khuê, chủ văn chương"], ["婁", "Lâu", "sao Lâu"],
    ["胃", "Vị", "dạ dày; sao Vị"], ["昴", "Mão", "sao Mão (chòm Tua Rua)"], ["畢", "Tất", "xong hết; sao Tất"],
    ["觜", "Chủy", "mỏ chim; sao Chủy"], ["參", "Sâm", "sao Sâm; đọc Tham là dự vào"], ["柳", "Liễu", "cây liễu; sao Liễu"],
    ["張", "Trương", "giương ra; sao Trương"], ["翼", "Dực", "cánh; sao Dực"], ["軫", "Chẩn", "tấm ván sau xe; sao Chẩn"],
  ]],
];

// Cụm có âm đọc hoặc nghĩa riêng: cụm, âm Hán Việt, nghĩa ngắn.
const HAN_WORDS = [
  ["紫微", "Tử Vi", "sao Tử Vi; tên môn Tử Vi Đẩu Số"], ["八字", "Bát Tự", "tám chữ can chi của năm, tháng, ngày, giờ sinh"],
  ["節氣", "Tiết Khí", "24 mốc thời tiết trong năm theo vị trí Mặt Trời"], ["六爻", "Lục Hào", "sáu hào của một quẻ"],
  ["梅花", "Mai Hoa", "hoa mai; tên môn Mai Hoa Dịch Số"], ["擇日", "Trạch Nhật", "chọn ngày"],
  ["三式", "Tam Thức", "ba phép thức cổ: Thái Ất, Kỳ Môn, Lục Nhâm"], ["命書", "Mệnh Thư", "sách mệnh, sổ ghi vận mệnh"],
  ["立春", "Lập Xuân", "tiết bắt đầu mùa xuân"], ["雨水", "Vũ Thủy", "khí mưa ẩm"], ["驚蟄", "Kinh Trập", "tiết sâu bọ thức dậy"],
  ["春分", "Xuân Phân", "giữa xuân, ngày đêm bằng nhau"], ["清明", "Thanh Minh", "tiết trời trong sáng"], ["穀雨", "Cốc Vũ", "khí mưa cho lúa"],
  ["立夏", "Lập Hạ", "tiết bắt đầu mùa hạ"], ["小滿", "Tiểu Mãn", "hạt lúa bắt đầu mẩy"], ["芒種", "Mang Chủng", "tiết lúa trổ râu, gieo hạt"],
  ["夏至", "Hạ Chí", "giữa hạ, ngày dài nhất"], ["小暑", "Tiểu Thử", "tiết nóng nhẹ"], ["大暑", "Đại Thử", "khí nóng nhất"],
  ["立秋", "Lập Thu", "tiết bắt đầu mùa thu"], ["處暑", "Xử Thử", "khí hết nóng"], ["白露", "Bạch Lộ", "tiết sương trắng"],
  ["秋分", "Thu Phân", "giữa thu, ngày đêm bằng nhau"], ["寒露", "Hàn Lộ", "tiết sương lạnh"], ["霜降", "Sương Giáng", "khí sương giá rơi"],
  ["立冬", "Lập Đông", "tiết bắt đầu mùa đông"], ["小雪", "Tiểu Tuyết", "khí tuyết nhẹ"], ["大雪", "Đại Tuyết", "tiết tuyết dày"],
  ["冬至", "Đông Chí", "giữa đông, ngày ngắn nhất"], ["小寒", "Tiểu Hàn", "tiết rét nhẹ"], ["大寒", "Đại Hàn", "khí rét nhất"],
  ["比肩", "Tỷ Kiên", "thập thần: cùng hành, cùng âm dương với nhật chủ"], ["劫財", "Kiếp Tài", "thập thần: cùng hành, khác âm dương với nhật chủ"],
  ["食神", "Thực Thần", "thập thần: nhật chủ sinh ra, cùng âm dương"], ["傷官", "Thương Quan", "thập thần: nhật chủ sinh ra, khác âm dương"],
  ["偏財", "Thiên Tài", "thập thần: nhật chủ khắc, cùng âm dương"], ["正財", "Chính Tài", "thập thần: nhật chủ khắc, khác âm dương"],
  ["七殺", "Thất Sát", "thập thần: khắc nhật chủ, cùng âm dương"], ["正官", "Chính Quan", "thập thần: khắc nhật chủ, khác âm dương"],
  ["偏印", "Thiên Ấn", "thập thần: sinh nhật chủ, cùng âm dương"], ["正印", "Chính Ấn", "thập thần: sinh nhật chủ, khác âm dương"],
  ["父母", "Phụ Mẫu", "lục thân: hào sinh ra mình"], ["兄弟", "Huynh Đệ", "lục thân: hào cùng hành với mình"],
  ["官鬼", "Quan Quỷ", "lục thân: hào khắc mình"], ["妻財", "Thê Tài", "lục thân: hào mình khắc"], ["子孫", "Tử Tôn", "lục thân: hào mình sinh ra"],
  ["玄武", "Huyền Vũ", "rùa rắn đen, thần phương Bắc"], ["元武", "Huyền Vũ", "tức 玄武; chữ 元 thay 玄 do kiêng húy đời Thanh"],
  ["土王用事後", "Thổ vượng dụng sự hậu", "sau ngày Thổ vượng nắm việc (18 ngày cuối mỗi mùa)"],
  ["大有", "Đại Hữu", "quẻ: có lớn"], ["小過", "Tiểu Quá", "quẻ: quá chút ít"], ["歸妹", "Quy Muội", "quẻ: gả em gái"],
  ["未濟", "Vị Tế", "quẻ: việc chưa xong"], ["旣濟", "Ký Tế", "quẻ: việc đã xong"], ["既濟", "Ký Tế", "quẻ: việc đã xong"],
  ["同人", "Đồng Nhân", "quẻ: cùng người"], ["大過", "Đại Quá", "quẻ: quá nhiều"], ["小畜", "Tiểu Súc", "quẻ: chứa nhỏ"],
  ["大畜", "Đại Súc", "quẻ: chứa lớn"], ["家人", "Gia Nhân", "quẻ: người nhà"], ["無妄", "Vô Vọng", "quẻ: không càn bậy"],
  ["噬嗑", "Phệ Hạp", "quẻ: cắn cho hợp lại"], ["明夷", "Minh Di", "quẻ: ánh sáng bị che"], ["中孚", "Trung Phu", "quẻ: lòng tin bên trong"],
  ["大壯", "Đại Tráng", "quẻ: mạnh lớn"],
  ["紫微斗數全書", "Tử Vi Đẩu Số Toàn Thư", "sách gốc của môn Tử Vi mà KHK theo"], ["淵海子平", "Uyên Hải Tử Bình", "sách Bát Tự (Tử Bình)"],
  ["三命通會", "Tam Mệnh Thông Hội", "sách Bát Tự đời Minh"], ["增刪卜易", "Tăng San Bốc Dịch", "sách Lục Hào"],
  ["協紀辨方書", "Hiệp Kỷ Biện Phương Thư", "sách chọn ngày đời Thanh"], ["欽定協紀辨方書", "Khâm Định Hiệp Kỷ Biện Phương Thư", "sách chọn ngày đời Thanh"],
  ["梅花易數", "Mai Hoa Dịch Số", "sách Mai Hoa"],
  ["二十八宿", "Nhị Thập Bát Tú", "28 chòm sao trên đường đi của Mặt Trăng, mỗi ngày một sao trực"],
  ["七政", "Thất Chính", "bảy diệu: Nhật, Nguyệt, Hỏa, Thủy, Mộc, Kim, Thổ"],
];

const HAN = new Map();
for (const [, rows] of HAN_GROUPS) for (const [c, r, m] of rows) HAN.set(c, { r, m });
const HAN_WORD = new Map(HAN_WORDS.map(([w, r, m]) => [w, { r, m }]));
const HAN_MAXW = Math.max(...HAN_WORDS.map((w) => w[0].length));
const HAN_CAN_CHI = new Set("甲乙丙丁戊己庚辛壬癸子丑寅卯辰巳午未申酉戌亥");
const HAN_TRUC = new Set("建除滿平定執破危成收開閉");
const HAN_RE = /[㐀-鿿]+/g;
const HAN_ANY = /[㐀-鿿]/;
// Không gắn trong nút, liên kết, ô nhập (chạm vào là làm việc khác), trong nguyên văn trích và chỗ đã có chú giải riêng.
const HAN_SKIP = ".gloss-fab, a, button, label, select, option, textarea, input, summary, pre, blockquote, script, style, svg, .gl-t, .gl-pop, .hanzi, [aria-hidden='true']";

/* Tách một chuỗi chữ Hán liền nhau thành các đoạn: [{ text, tokens: [{ t, r, m }] }] là đoạn đọc được,
   { text, tokens: null } là phần để nguyên. Cả chuỗi có trong bảng thì thành một đoạn. Chuỗi lẫn chữ chưa có
   (thường là câu trích) thì chỉ giữ các cụm có nghĩa riêng như tên sách, không gắn lẻ tẻ từng chữ. */
function hanSplit(run) {
  const toks = [];
  let i = 0, all = true;
  while (i < run.length) {
    let tok = null;
    for (let n = Math.min(HAN_MAXW, run.length - i); n >= 2 && !tok; n--) {
      const w = run.slice(i, i + n);
      if (HAN_WORD.has(w)) tok = { t: w, ...HAN_WORD.get(w) };
    }
    if (!tok && HAN.has(run[i])) tok = { t: run[i], ...HAN.get(run[i]) };
    if (!tok) { tok = { t: run[i], r: null }; all = false; }
    toks.push(tok); i += tok.t.length;
  }
  if (all) return [{ text: run, tokens: toks }];
  const out = [];
  for (const k of toks) {
    if (k.r && k.t.length > 1) out.push({ text: k.t, tokens: [k] });
    else if (out.length && !out[out.length - 1].tokens) out[out.length - 1].text += k.t;
    else out.push({ text: k.t, tokens: null });
  }
  return out;
}

// Âm đọc cả đoạn. "建日" đọc "Trực Kiến", "甲日" đọc "Ngày Giáp" như web/han_viet.py.
function hanRead(tokens) {
  const text = tokens.map((k) => k.t).join("");
  if (text.length === 2 && text[1] === "日" && tokens.length === 2) {
    if (HAN_CAN_CHI.has(text[0])) return `Ngày ${tokens[0].r}`;
    if (HAN_TRUC.has(text[0])) return `Trực ${tokens[0].r}`;
  }
  return tokens.map((k) => k.r).join(" ");
}

function hanEl(tag, cls, text) { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }

function hanSpan(seg) {
  const s = hanEl("span", "hanzi", seg.text);
  s.lang = "zh"; s.tabIndex = 0; s.setAttribute("role", "button"); s.setAttribute("aria-expanded", "false");
  s.setAttribute("aria-label", `${seg.text}: ${hanRead(seg.tokens)}`);
  return s;
}

function hanWrap(root) {
  if (!root) return;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const nodes = [];
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    if (HAN_ANY.test(n.nodeValue) && n.parentElement && !n.parentElement.closest(HAN_SKIP)) nodes.push(n);
  }
  for (const n of nodes) {
    const text = n.nodeValue, frag = document.createDocumentFragment();
    let last = 0, hit = false;
    for (const m of text.matchAll(HAN_RE)) {
      let at = m.index;
      for (const seg of hanSplit(m[0])) {
        if (seg.tokens) {
          if (at > last) frag.append(text.slice(last, at));
          frag.append(hanSpan(seg)); last = at + seg.text.length; hit = true;
        }
        at += seg.text.length;
      }
    }
    if (!hit) continue;
    if (last < text.length) frag.append(text.slice(last));
    n.replaceWith(frag);
  }
}

// Một dòng gọn cho thẻ chú giải thuật ngữ (glossary.js gọi): "三合 Tam Hợp · 三 ba · 合 hợp".
function hanLine(text) {
  const run = ((text || "").match(HAN_RE) || [])[0];
  if (!run) return null;
  const segs = hanSplit(run);
  if (segs.length !== 1 || !segs[0].tokens) return null;
  const tokens = segs[0].tokens, p = hanEl("p", "hz-line");
  p.append(hanEl("b", "han", run), ` ${hanRead(tokens)}`);
  if (tokens.length > 1 || tokens[0].t.length === 1) for (const k of tokens) p.append(" · ", hanEl("span", "han", k.t), ` ${k.m.split(/[;,]/)[0]}`);
  else p.append(` · ${tokens[0].m}`);
  return p;
}

// Chữ nằm trong một thuật ngữ đã có chú giải (.gl-t) thì nhường cho thẻ chú giải; thẻ ấy tự thêm dòng chữ Hán.
function hanHit(target) { const b = target.closest && target.closest(".hanzi"); return b && !b.closest(".gl-t") ? b : null; }

// Chú thích khi rê chuột cho chữ nằm trong nút, liên kết (chạm vào đó là chuyển trang nên không mở thẻ).
function hanTip(text) {
  const segs = hanSplit((text || "").trim());
  if (segs.length !== 1 || !segs[0].tokens) return "";
  const k = segs[0].tokens;
  return `${segs[0].text} ${hanRead(k)}${k.length === 1 ? `: ${k[0].m}` : ""}`;
}

let hanPop = null, hanTimer = 0;
function hanClose() {
  clearTimeout(hanTimer);
  if (hanPop) { hanPop.btn.setAttribute("aria-expanded", "false"); hanPop.el.remove(); hanPop = null; }
}
function hanRow(k) {
  return [hanEl("dt", "han", k.t), (() => { const d = hanEl("dd"); d.append(hanEl("b", "", k.r), ` ${k.m}`); return d; })()];
}
function hanOpen(btn, sticky) {
  const segs = hanSplit(btn.textContent);
  if (segs.length !== 1 || !segs[0].tokens) return;
  if (hanPop && hanPop.btn === btn) { hanPop.sticky = hanPop.sticky || sticky; return; }
  hanClose();
  if (typeof glossClose === "function") glossClose();
  const tokens = segs[0].tokens;
  const el = hanEl("div", "gl-pop hz-pop");
  el.setAttribute("role", "dialog"); el.setAttribute("aria-label", `${btn.textContent}: ${hanRead(tokens)}`);
  const head = hanEl("div", "hz-head");
  head.append(hanEl("span", `hz-big han${btn.textContent.length > 3 ? " long" : ""}`, btn.textContent), hanEl("strong", "serif", hanRead(tokens)));
  el.append(head);
  const dl = hanEl("dl");
  if (tokens.length === 1 && tokens[0].t.length > 1) {
    // Một cụm có nghĩa riêng: nghĩa của cụm, rồi từng chữ.
    el.append(hanEl("p", "", tokens[0].m[0].toUpperCase() + tokens[0].m.slice(1) + "."));
    for (const c of tokens[0].t) if (HAN.has(c)) dl.append(...hanRow({ t: c, ...HAN.get(c) }));
  } else if (tokens.length === 1) {
    el.append(hanEl("p", "", tokens[0].m[0].toUpperCase() + tokens[0].m.slice(1) + "."));
  } else {
    for (const k of tokens.slice(0, 8)) dl.append(...hanRow(k));
  }
  if (dl.children.length) el.append(dl);
  document.body.append(el);
  const r = btn.getBoundingClientRect(), w = Math.min(280, window.innerWidth - 24);
  el.style.width = w + "px";
  el.style.left = Math.max(12, Math.min(window.innerWidth - w - 12, r.left + r.width / 2 - w / 2)) + window.scrollX + "px";
  const below = r.bottom + 8 + el.offsetHeight < window.innerHeight || r.top - el.offsetHeight - 8 < 0;
  el.style.top = (below ? r.bottom + 8 : r.top - el.offsetHeight - 8) + window.scrollY + "px";
  btn.setAttribute("aria-expanded", "true");
  hanPop = { el, btn, sticky };
}

// Chạm / bấm: mở và giữ. Rê chuột: mở tạm, rời ra thì đóng.
document.addEventListener("click", (ev) => {
  const b = hanHit(ev.target);
  if (b) {
    ev.preventDefault(); ev.stopPropagation();
    if (hanPop && hanPop.btn === b && hanPop.sticky) return hanClose();
    hanOpen(b, true); if (hanPop) hanPop.sticky = true;
    return;
  }
  if (hanPop && !(ev.target.closest && ev.target.closest(".hz-pop"))) hanClose();
}, true);
document.addEventListener("pointerover", (ev) => {
  if (ev.pointerType !== "mouse") return;
  const b = hanHit(ev.target);
  if (!b) return;
  clearTimeout(hanTimer);
  if (!(hanPop && hanPop.btn === b)) hanTimer = setTimeout(() => hanOpen(b, false), 140);
});
document.addEventListener("pointerout", (ev) => {
  if (ev.pointerType !== "mouse" || !(ev.target.closest && ev.target.closest(".hanzi, .hz-pop"))) return;
  const to = ev.relatedTarget;
  if (to && to.closest && to.closest(".hz-pop")) return;
  clearTimeout(hanTimer);
  if (hanPop && !hanPop.sticky && !(to && to.closest && to.closest(".hanzi") === hanPop.btn)) hanTimer = setTimeout(hanClose, 180);
});
document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && hanPop) { const b = hanPop.btn; hanClose(); b.focus({ preventScroll: true }); ev.preventDefault(); return; }
  if ((ev.key === "Enter" || ev.key === " ") && ev.target.classList && ev.target.classList.contains("hanzi")) {
    ev.preventDefault();
    if (hanPop && hanPop.btn === ev.target) hanClose(); else hanOpen(ev.target, true);
  }
});
window.addEventListener("resize", hanClose);

function hanScan() {
  hanWrap(document.body);
  for (const g of document.querySelectorAll(".glyph, .hn-cast-glyph")) {
    const host = g.closest("a, button, label");
    if (host && !host.title && !g.querySelector(".hanzi")) { const t = hanTip(g.textContent); if (t) host.title = t; }
  }
}
function hanStart() {
  hanScan();
  new MutationObserver(() => { clearTimeout(hanScan.t); hanScan.t = setTimeout(hanScan, 80); })
    .observe(document.body, { childList: true, subtree: true, characterData: true });
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", hanStart); else hanStart();
