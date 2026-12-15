/* Hướng dẫn cho người mới: thẻ "Cách đọc" của từng trang, phần chỉ từng bước trên lá số Tử Vi,
   và phần giải nghĩa theo từng ô (chạm một ô, hoặc chế độ "Đọc từng ô").
   Chỉ giải nghĩa chữ trên trang bằng lời thường (GLOSS_PLAIN trong glossary.js), không đoán tốt xấu cho lá số,
   không ghép lời sách thành lời phán. Dùng các hàm chung của app.js (h, $, store), nạp trước app.js. */
"use strict";

// ---------- Thẻ "Cách đọc" của từng trang ----------
// [tiêu đề, các bước, câu hỏi hay gặp [hỏi, đáp]]. Câu ngắn, mỗi câu một ý, dùng đúng tên nút trên trang.
const HELP = {
  "la-so": ["Cách dùng", [
    "Chọn Dương lịch hoặc Âm lịch, theo ngày sinh mình biết.",
    "Gõ ngày, tháng, năm và giờ sinh. Chọn Nam hoặc Nữ.",
    "Bấm Xem lá số. Lá số hiện ngay bên dưới, kèm cách đọc.",
  ], [
    ["Chọn Dương lịch hay Âm lịch?", "Chọn đúng loại lịch của ngày sinh mình nhớ. Giấy khai sinh ghi ngày dương lịch."],
    ["Không nhớ giờ sinh thì sao?", "Lá số cần giờ sinh: mỗi giờ (2 tiếng) cho ra một lá số khác. Nên hỏi người nhà cho đúng giờ."],
    ["Sinh từ 23 giờ tới trước 0 giờ?", "Giờ Tý bắt đầu từ 23 giờ. Sách có hai cách tính ngày cho giờ này, nên trang sẽ hỏi chọn một cách."],
    ["Tuổi trên lá số là tuổi gì?", "Tuổi mụ: lấy năm đang xem trừ năm sinh âm lịch, rồi cộng thêm 1."],
    ["Ngày sinh đã nhập có được lưu không?", "Chỉ được nhớ trên máy này, để lần sau khỏi gõ lại."],
  ]],
  "chon-ngay": ["Cách dùng", [
    "Chọn việc cần làm, ví dụ Cưới gả.",
    "Gõ ngày sinh dương lịch của những người chính, như cô dâu, chú rể.",
    "Chọn năm, rồi bấm Tìm ngày hợp.",
  ]],
  "chon-ngay-kq": ["Cách đọc lịch chọn ngày", [
    "Màu của ngày cho biết mức hợp: nền vàng là Rất hợp, nền xanh là Hợp, số đỏ là Tránh.",
    "Ở lịch Từng tháng, số nhỏ bên trái là ngày âm lịch, số bên phải là điểm.",
    "Chấm đỏ dưới số là ngày kỵ theo dân gian.",
    "Chạm một ngày để xem lý do và giờ dùng được. Ở lịch Cả năm, chạm tên tháng để xem tháng đó to hơn.",
    "Trong phần giờ, giờ có viền vàng vừa là giờ hoàng đạo vừa hợp với ngày. Giờ bị gạch ngang thì sách loại ra.",
    "Điểm 0–10 chỉ để dễ so các ngày, không phải phần trăm may rủi.",
  ]],
  "lich-van-nien": ["Cách đọc", [
    "Mỗi ô là một ngày: số to là ngày dương lịch, số nhỏ là ngày âm lịch, dòng cuối là can chi của ngày.",
    "Dấu chấm là ngày hoàng đạo, hình thoi là ngày có tiết khí, vòng tròn đỏ là ngày kỵ theo dân gian.",
    "Chạm một ngày để xem chi tiết ở bên dưới: can chi, giờ hoàng đạo, tuổi xung.",
    "Lịch chỉ ghi ngày ấy có gì. Muốn chọn ngày cho một việc thì dùng mục Chọn ngày.",
  ]],
  "van-khan": ["Cách dùng", [
    "Chọn nhóm lễ, rồi chọn lễ cần cúng.",
    "Ngày âm lịch, năm can chi và tên các vị trong bài khấn đã điền sẵn. Gõ thêm tên người khấn, nơi ở.",
    "Bấm Đọc khi khấn để hiện bài chữ thật to, màn hình không tự tắt.",
    "Cuối trang có nút tải file .md và nút in; ở hộp thoại in chọn Lưu thành PDF nếu cần file.",
  ]],
  "phong-thuy": ["Cách dùng", [
    "Chọn lối vào: Đang chọn nhà để so 2 đến 3 căn, hoặc Nhà đang ở.",
    "Chạm tên một bước để mở, điền từ bước 1 xuống bước 5. Dòng chữ nhỏ dưới tên bước cho biết đã điền gì.",
    "Bước 2: đứng trong nhà, nhìn thẳng ra cửa chính, đo độ bằng la bàn rồi gõ vào ô. Độ sát ranh hai sơn thì đo lại vài chỗ.",
    "Thẻ Kết luận ở trên cùng tóm tắt căn nhà. Bước 5 kể đủ từng điều; chạm một dòng để xem lời sách và cách sửa. Trang không cộng điểm.",
    "Chạm chữ có gạch chấm để xem nghĩa. Lựa chọn chỉ lưu trên máy này.",
  ]],
  "luc-hao": ["Cách dùng", [
    "Lục Hào là cách xem một việc bằng quẻ gieo: gieo sáu lần, mỗi lần được một vạch (hào), xếp từ dưới lên.",
    "Gõ việc muốn xem. Ô Lúc gieo quẻ đã điền sẵn giờ hiện tại.",
    "Ghi sáu số 6, 7, 8 hoặc 9 theo quy ước của cách gieo mình dùng, từ hào dưới cùng lên. Chưa gieo thì bấm Điền ví dụ để xem thử.",
    "Dụng thần là hào đại diện cho việc hỏi. Theo sách: hỏi tiền là Thê Tài, hỏi công việc là Quan Quỷ, hỏi nhà cửa, giấy tờ là Phụ Mẫu. Chưa chắc thì để trống.",
    "Trang an quẻ theo sách Tăng San Bốc Dịch, không nói việc thành hay hỏng.",
  ]],
  "trach-nhat": ["Cách dùng", [
    "Trạch Nhật là bản chuyên sâu của mục Chọn ngày, theo sách Hiệp Kỷ Biện Phương Thư. Người mới nên dùng Chọn ngày.",
    "Chọn việc, rồi chọn khoảng ngày cần tìm.",
    "Có thể gõ can chi năm sinh của người làm việc (ví dụ 庚午) để trang ghi ngày nào xung với tuổi đó.",
    "Kết quả chia ba nhóm: ngày đủ điều kiện, ngày cần xem lại, ngày bị loại; mỗi ngày kèm lý do theo sách và giờ dùng được.",
  ]],
  "tam-thuc": ["Cách dùng", [
    "Tam Thức gồm ba phép cổ: Kỳ Môn Độn Giáp, Thái Ất, Thất Chính Tứ Dư. Đây là công cụ cho người đã quen.",
    "Chọn một phép ở ô Thức. Kỳ Môn và Thất Chính cần thời điểm; Thái Ất chỉ cần năm.",
    "Trang lập bàn theo sách và ghi nguồn, không đoán việc tốt xấu.",
  ]],
  "lich": ["Cách dùng", [
    "Trang này tra lịch theo tiết khí, phần nền của Bát Tự. Người mới nên dùng mục Lịch.",
    "Ô Tra có ba việc: bốn trụ của một thời điểm, 24 tiết khí của một năm, và số ngày tới tiết để tính tuổi khởi vận 10 năm.",
    "Gõ thời điểm hoặc năm tùy việc đã chọn, rồi bấm Tính.",
  ]],
  "tu-dien": ["Cách dùng", [
    "Gõ một chữ vào ô tìm, ví dụ Mệnh hoặc Tham Lang.",
    "Mỗi mục có lời giải thích ngắn ở trên. Dòng nhỏ bên dưới là phần chi tiết và tên sách.",
  ]],
  "mai-hoa": ["Cách dùng", [
    "Gõ việc muốn hỏi vào ô Việc muốn xem.",
    "Ô Lúc khởi quẻ đã điền sẵn giờ hiện tại. Bấm Tính.",
    "Trang lập quẻ và ghi Thể, Dụng theo sách. Trang không nói việc tốt hay xấu.",
  ]],
  "mai-hoa-kq": ["Cách đọc quẻ", [
    "Hình bên trái là quẻ chủ (lúc đầu). Hình bên phải là quẻ biến (về sau).",
    "Vạch màu đỏ là vạch động: vạch này đổi nên quẻ chủ thành quẻ biến.",
    "Thể là người hỏi, Dụng là việc hỏi. Sách xét Thể và Dụng sinh hay khắc nhau.",
    "Chạm chữ có gạch chấm để xem nghĩa.",
  ]],
  "ky-mon-kq": ["Cách đọc bàn Kỳ Môn", [
    "Chín ô là chín cung, xếp theo hướng: Nam ở trên, Bắc ở dưới. Số ở góc ô là số cung.",
    "Dòng Thiên là can của thiên bàn (bàn xoay theo giờ). Dòng Địa là can của địa bàn (bàn đứng yên).",
    "Dòng kế là sao, chữ vàng là cửa (môn), tên cạnh tên cung là thần.",
    "Nhãn Trực phù, Trực sử đánh dấu hai ô sách dặn xem trước.",
    "Dòng chữ nhỏ cuối ô là tên cách (can trên gặp can dưới). Trang chỉ gọi tên, không nói tốt xấu.",
  ]],
};
// Các môn còn lại là công cụ cho người đã quen.
const HELP_TOOL = ["Dành cho người đã quen", [
  "Trang này là công cụ chuyên sâu. Người mới nên dùng Xem lá số, Chọn ngày hoặc Lịch.",
  "Bấm Điền ví dụ để xem thử với số liệu mẫu.",
]];

// Thẻ gấp được; chỉ mở sẵn ở lần đầu vào trang, các lần sau gập lại cho gọn (chạm để mở).
function helpCard(id, [title, steps, faq], extra, shut) {
  const key = `khk.help.${id}`;
  const first = store.get(key) === null;
  if (first) store.set(key, "0");
  // U-10: điện thoại để gập cả lần đầu (5 bước chiếm trọn màn hình đầu); dấu ? sáng nhẹ để người mới thấy.
  const narrow = window.matchMedia && matchMedia("(max-width: 560px)").matches;
  const box = h("details", { class: `card help${first ? " help-new" : ""}`, open: first && !shut && !narrow },
    h("summary", {}, h("span", { class: "help-q", "aria-hidden": "true" }, "?"), title),
    h("ol", {}, steps.map((s) => h("li", {}, s))),
    extra || null,
    faq ? h("details", { class: "faq" }, h("summary", {}, `Câu hỏi hay gặp (${faq.length})`),
      faq.map(([q, a]) => h("details", {}, h("summary", {}, q), h("p", {}, a)))) : null);
  return box;
}

// Gọi từ route(): mỗi trang một thẻ; trang chủ và trang Công cụ khác không có.
function setHelp(key, monKey) {
  const slot = $("help");
  if (!slot) return;
  const def = HELP[key] || (monKey ? HELP[monKey] || HELP_TOOL : null);
  slot.replaceChildren(...(def ? [helpCard(key || monKey, def)] : []));
}
// Có kết quả rồi: đổi thẻ "Cách dùng" thành thẻ "Cách đọc" của kết quả (nếu trang có), không thì bỏ thẻ cho kết quả lên đầu.
function setHelpResult(key) {
  const slot = $("help");
  if (!slot) return;
  const def = HELP[`${key}-kq`];
  slot.replaceChildren(...(def ? [helpCard(`${key}-kq`, def)] : []), ...docCard(key));
}
// Thẻ "Đọc theo thứ tự nào" của trang kết quả: gập sẵn cho kết quả không bị đẩy xuống; có nút chỉ từng bước nếu trang có.
function docCard(key) {
  const def = HELP_DOC[`${key}-kq`];
  if (!def) return [];
  const run = DOC_TOUR[key];
  const btn = run ? h("button", { type: "button", class: "small", onclick: () => run($("result"), btn) }, DOC_BTN[key]) : null;
  const q = DOC_Q[key];
  return [helpCard(`${key}-doc`, def, h("div", {}, btn ? h("div", { class: "help-actions" }, btn) : null, q ? docQuotes(q) : null), true)];
}

// ---------- Thẻ "Cách đọc" trong các thẻ kết quả của Xem lá số ----------
const HELP_TAB = {
  tuvi: ["Cách đọc lá số Tử Vi", [
    "Lá số có 12 ô, mỗi ô nói về một mảng của đời người. Đọc ô Mệnh (viền đậm) trước.",
    "Chữ đậm là sao chính. Chữ nhỏ cạnh sao cho biết sao sáng hay tối ở ô đó: Miếu sáng nhất, Hãm tối nhất.",
    "Nhãn màu Lộc, Quyền, Khoa, Kỵ tính theo năm sinh. Nhãn viền đứt tính theo năm đang xem.",
    "Số cuối ô (như 5–14) là vận 10 năm theo tuổi. Nhãn ĐH là vận đang đi, TH là năm đang xem.",
    "Chạm một ô để đọc giải thích của ô đó. Chạm chữ có gạch chấm để xem nghĩa của chữ.",
  ]],
  battu: ["Cách đọc Bát Tự", [
    "Bốn cột là năm, tháng, ngày, giờ sinh. Mỗi cột có 2 chữ Hán: chữ trên là can, chữ dưới là chi.",
    "Chữ trên của cột Trụ ngày là Nhật chủ, đại diện cho người xem.",
    "Tên nhỏ trên mỗi cột (như Chính Tài) cho biết chữ đó liên quan thế nào với Nhật chủ.",
    "Dưới mỗi chữ Hán là hành của chữ: Mộc, Hỏa, Thổ, Kim hoặc Thủy.",
    "Các chữ Hán nhỏ ở cuối cột là những can ẩn trong chi (tàng can).",
    "Hàng Đại vận là các vận 10 năm, vuốt ngang để xem hết. Ô có viền vàng là vận đang đi.",
    "Thẻ cuối trang là năm đang xem.",
    "Chạm tên gọi bất kỳ (như Tỷ Kiên, Lục hợp) để xem nghĩa.",
  ]],
  nha: ["Cách đọc hướng nhà", [
    "Ô giữa là cung mệnh theo năm sinh.",
    "Tám ô xung quanh là tám hướng. Hướng Nam ở trên cùng.",
    "Mỗi hướng có một sao. Chữ xanh là sao tốt, chữ đỏ là sao xấu theo sách.",
    "Chữ vàng (Bản cung) là hướng trùng với cung mệnh.",
    "Dòng nhỏ dưới tên sao là tên gọi khác của sao đó.",
    "Muốn xét một căn nhà cụ thể (hướng cửa, bếp, phòng ngủ, cách sửa) thì mở trang Phong thủy.",
  ]],
  so: ["Cách đọc Sổ vận mệnh", [
    "Sổ viết lại lá số Tử Vi và Bát Tự thành chữ, theo từng mục. Chạm tên mục để mở.",
    "Mục Dòng thời gian xếp các vận 10 năm của hai môn theo tuổi.",
    "Mục Lời sách trích câu sách cổ kèm bản dịch. Đó là lời sách, không phải lời đoán cho lá số này.",
  ]],
};

// ---------- Tử Vi: phần giải nghĩa từng ô ----------
// Thứ tự đọc truyền thống, bắt đầu từ Mệnh (giống skills/khk-tu-vi).
const PC_ORDER = ["Mệnh", "Huynh Đệ", "Phu Thê", "Tử Tức", "Tài Bạch", "Tật Ách", "Thiên Di", "Nô Bộc", "Quan Lộc", "Điền Trạch", "Phúc Đức", "Phụ Mẫu"];
const HOA_GLOSS = { "Lộc": "Lộc", "Quyền": "Quyền", "Khoa": "Khoa", "Kỵ": "Hóa Kỵ" };

function plainOf(name, star) {
  const n = String(name || "").replace(/\s*\(.*\)$/, "").trim();
  const e = (star && glossFind(n + " (sao)")) || glossFind(n);
  return e ? e.plain : "";
}

// Dữ liệu chung cho các ô của một lá số (tính một lần trong renderTuVi).
function palaceCtx(r) {
  const c = r.chart, hz = r.horoscope || {};
  const hoaOf = (list) => Object.fromEntries((list || []).map((s) => [s.star_han, s.type.replace("Hóa ", "")]));
  return {
    c, hz, r,
    sihua: hoaOf(c.year_sihua),
    luu: hoaOf(hz.luu_nien_sihua && hz.luu_nien_sihua.items),
    byName: Object.fromEntries(c.palaces.map((p) => [p.name_vi, p])),
    ordered: PC_ORDER.map((n) => c.palaces.find((p) => p.name_vi === n)).filter(Boolean),
  };
}

// Một ô giải nghĩa: nghĩa của ô, các sao trong ô, vận, và các ô xem cùng. onJump(tên ô) để chuyển sang ô khác.
function palaceCard(p, ctx, onJump) {
  const { hz, sihua, luu } = ctx;
  const year = hz.query_lunar_year;
  const term = (name, gloss) => h("b", { "data-gloss": gloss || name }, name);
  const hoaLines = (han) => [
    sihua[han] ? h("p", { class: "pc-hoa" }, h("i", { class: `hoa hoa-${sihua[han]}` }, sihua[han]), ` theo năm sinh: ${plainOf(HOA_GLOSS[sihua[han]]).replace(/^Nhãn \S+: /, "")}`) : null,
    luu[han] ? h("p", { class: "pc-hoa" }, h("i", { class: `hoa luu hoa-${luu[han]}` }, luu[han]), ` theo năm ${year || "đang xem"}: ${plainOf(HOA_GLOSS[luu[han]]).replace(/^Nhãn \S+: /, "")}`) : null,
  ];
  const star = (s, main) => h("li", {},
    h("div", { class: "pc-star" }, term(s.vi.replace(/\s*\(.*\)$/, ""), glossFind(s.vi.replace(/\s*\(.*\)$/, "") + " (sao)") ? s.vi.replace(/\s*\(.*\)$/, "") + " (sao)" : null),
      s.profile ? h("sup", { "aria-label": "dị bản" }, "°") : null,
      s.brightness ? h("span", { class: "pc-bright" }, ` ${s.brightness.vi} · bậc ${s.brightness.rank}/7`) : null),
    h("p", {}, plainOf(s.vi, true) || (main ? "" : "Sao phụ.")),
    ...hoaLines(s.han));
  const marks = [];
  if (hz.dai_han && hz.dai_han.palace === p.branch) marks.push(["ĐH", `Đây là vận 10 năm đang đi${year ? ` (năm ${year})` : ""}.`]);
  if (hz.tieu_han && hz.tieu_han.branch === p.branch) marks.push(["TH", `Tiểu hạn năm ${year || "đang xem"} ở ô này.`]);
  if (hz.luu_nien && hz.luu_nien.thai_tue === p.branch) marks.push(["TT", `Thái Tuế năm ${year || "đang xem"} ở ô này.`]);
  const tp = p.tam_phuong_tu_chinh || {};
  const jump = (name) => h("button", { type: "button", class: "ghost small pc-jump", onclick: () => onJump(name) }, name);
  const minor = p.minor_stars || [];
  return h("article", { class: "pc", "data-name": p.name_vi, "aria-label": `Ô ${p.name_vi}` },
    h("header", {}, h("h3", { class: "serif" }, term(p.name_vi)), h("span", { class: "pc-cz" }, p.can_chi_vi),
      marks.length ? h("span", { class: "mk" }, marks.map((m) => m[0]).join(" ")) : null),
    h("p", { class: "pc-what" }, plainOf(p.name_vi)),
    p.is_than ? h("p", {}, term("Thân"), ` cũng ở ô này. ${plainOf("Thân")}`) : null,
    p.tuan ? h("p", { class: "pc-note" }, plainOf("Tuần")) : null,
    p.triet ? h("p", { class: "pc-note" }, plainOf("Triệt")) : null,
    h("h4", {}, "Sao chính"),
    p.main_stars.length
      ? [h("p", { class: "pc-hint" }, "Bậc sáng từ 1 (Miếu, sáng nhất) tới 7 (Hãm, tối nhất)."), h("ul", { class: "pc-stars" }, p.main_stars.map((s) => star(s, true)))]
      : h("p", { class: "pc-hint" }, "Ô này không có sao chính."),
    p.aux_stars.length ? [h("h4", {}, "Sao phụ"), h("ul", { class: "pc-stars aux" }, p.aux_stars.map((s) => star(s, false)))] : null,
    minor.length ? h("details", { class: "pc-minor" }, h("summary", {}, `Sao nhỏ khác (${minor.length})`),
      h("ul", { class: "pc-stars minor" }, minor.map((s) => h("li", {},
        h("div", { class: "pc-star" }, term(s.vi, glossFind(s.vi + " (sao)") ? s.vi + " (sao)" : null), s.tier === "SACH_VIET" ? h("sup", { "aria-label": "theo sách Việt" }, "v") : null),
        h("p", {}, plainOf(s.vi, true)))))) : null,
    h("h4", {}, "Vận"),
    p.dai_han ? h("p", {}, `Vận 10 năm của ô này: từ ${p.dai_han.age_start} tới ${p.dai_han.age_end} tuổi (tuổi mụ).`) : null,
    marks.map((m) => h("p", {}, h("b", { class: "mk" }, m[0]), " ", m[1])),
    p.trang_sinh ? h("p", {}, "Vòng Tràng Sinh ở ô này: ", term(p.trang_sinh, "Tràng Sinh"), ".") : null,
    tp.doi_cung ? [h("h4", {}, "Ô xem cùng"),
      h("p", {}, "Sách xét ô này cùng ô đối diện và hai ô tam hợp (", term("tam phương tứ chính", "Tam phương tứ chính"), "):"),
      h("div", { class: "chips pc-jumps" }, jump(tp.doi_cung), (tp.tam_hop || []).map(jump))] : null,
    h("p", { class: "pc-foot" }, "Đây là giải nghĩa từng chữ trên lá số, không phải lời đoán."));
}

// Chế độ "Đọc từng ô": 12 ô xếp dọc theo thứ tự đọc, bắt đầu từ Mệnh.
function palaceList(ctx) {
  const list = h("div", { class: "pc-list" });
  const go = (name) => { const el = list.querySelector(`.pc[data-name="${name}"]`); if (el) el.scrollIntoView({ behavior: motionOk() ? "smooth" : "auto", block: "start" }); };
  list.append(h("p", { class: "hint" }, "Đọc lần lượt từ ô Mệnh. Mỗi ô ghi nghĩa của ô, các sao trong ô và vận 10 năm."),
    ...ctx.ordered.map((p) => palaceCard(p, ctx, go)));
  return list;
}

function motionOk() { return !(window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches); }

// Chạm một ô trên lá số: mở bảng giải nghĩa. Có nút sang ô trước, ô sau và đóng.
// Màn rộng (từ 1180px): bảng đứng ở cạnh phải, trang dịch sang trái, lá số và đường nối tam phương không bị che.
// Màn hẹp: bảng ở đáy màn hình, có thanh "Thu gọn" để nhìn lá số; thu gọn rồi thì sang ô khác vẫn giữ thu gọn.
let pcSheet = null;
let pcMin = false;
function palaceClose() {
  if (!pcSheet) return;
  const back = pcSheet.back;
  pcSheet.el.remove(); pcSheet = null;
  pcMin = false; // lần mở sau lại mở đầy đủ
  document.body.classList.remove("pc-open");
  if (back && document.contains(back)) back.focus({ preventScroll: true });
}
function palaceOpen(ctx, name, grid, back) {
  const p = ctx.byName[name];
  if (!p) return;
  const i = ctx.ordered.indexOf(p);
  const cellOf = (n) => grid && grid.querySelector(`.cung[data-chi="${"子丑寅卯辰巳午未申酉戌亥".indexOf((ctx.byName[n] || {}).branch)}"]`);
  // Chuyển ô: bấm vào ô trên lá số để tam phương tứ chính sáng theo (fx.js) và bảng đổi theo.
  const jump = (n) => { const cell = cellOf(n); if (cell) cell.click(); else palaceOpen(ctx, n, grid); };
  const nav = (k) => ctx.ordered[(i + k + ctx.ordered.length) % ctx.ordered.length].name_vi;
  const fold = h("button", { type: "button", class: "pc-fold" });
  const paintFold = () => {
    el.classList.toggle("pc-min", pcMin);
    fold.textContent = pcMin ? `Mở giải thích ô ${p.name_vi}` : "Thu gọn để xem lá số";
    fold.setAttribute("aria-expanded", String(!pcMin));
  };
  fold.addEventListener("click", () => { pcMin = !pcMin; paintFold(); });
  const el = h("section", { class: "pc-sheet card", role: "dialog", "aria-label": `Giải thích ô ${p.name_vi}` },
    fold,
    h("div", { class: "pc-bar" },
      h("button", { type: "button", class: "ghost small", onclick: () => jump(nav(-1)) }, `‹ ${nav(-1)}`),
      h("button", { type: "button", class: "ghost small", onclick: () => jump(nav(1)) }, `${nav(1)} ›`),
      h("span", { class: "spacer" }),
      h("button", { type: "button", class: "ghost small pc-close", "aria-label": "Đóng bảng giải thích", onclick: () => { const c = cellOf(p.name_vi); if (c && c.classList.contains("fx-sel")) c.click(); else palaceClose(); } }, "Đóng ✕")),
    h("div", { class: "pc-body" }, palaceCard(p, ctx, jump)));
  paintFold();
  const prevBack = pcSheet && pcSheet.back;
  if (pcSheet) pcSheet.el.remove();
  // Bảng cạnh phải bắt đầu ngay dưới đầu trang (đầu trang dính ở mép trên, cao thấp tùy cỡ màn hình).
  const head = document.getElementById("top");
  if (head) document.documentElement.style.setProperty("--head-h", `${Math.max(0, Math.round(head.getBoundingClientRect().bottom))}px`);
  document.body.append(el);
  // Thẻ chú giải đứng theo trang, bảng đứng theo màn hình: cuộn trong bảng thì đóng thẻ chú giải cho khỏi lệch chỗ.
  el.querySelector(".pc-body").addEventListener("scroll", () => { if (typeof glossClose === "function") glossClose(); }, { passive: true });
  if (typeof glossAttach === "function") glossAttach(el); // bảng nằm ngoài <main>: tự gắn chú giải
  document.body.classList.add("pc-open"); // chừa chỗ cuối trang để cuộn được tới các ô bị bảng che
  pcSheet = { el, name, back: back || prevBack };
  el.querySelector(".pc-close").focus({ preventScroll: true });
}
// Chạm ra ngoài lá số và ngoài bảng thì đóng bảng (fx.js cũng tắt sáng tam phương lúc đó).
document.addEventListener("click", (e) => {
  const t = e.target instanceof Element ? e.target : null;
  if (pcSheet && t && document.contains(t) && !t.closest(".pc-sheet, .tuvi, .gl-pop, .tour, .tuvi-mode")) palaceClose();
});
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape" || e.defaultPrevented) return; // Escape vừa đóng thẻ chú giải thì bảng giữ nguyên
  if (tour) { tourEnd(); return; }
  if (pcSheet && !document.querySelector(".gl-pop")) palaceClose();
});

// Gắn vào lưới lá số: chạm ô (không phải chạm chữ có gạch chấm) thì mở hoặc đóng bảng của ô đó.
function palaceWire(grid, ctx) {
  grid.addEventListener("click", (e) => {
    const cell = e.target.closest(".cung[data-chi]");
    if (!cell || e.target.closest(".gl-t, button, a")) return;
    const p = ctx.c.palaces.find((x) => String("子丑寅卯辰巳午未申酉戌亥".indexOf(x.branch)) === cell.dataset.chi);
    if (!p) return;
    // fx.js chạy sau (bắt ở document): ô đang sáng mà chạm lại thì nó tắt sáng, bảng cũng đóng theo.
    if (cell.classList.contains("fx-sel") && pcSheet && pcSheet.name === p.name_vi) palaceClose();
    else palaceOpen(ctx, p.name_vi, grid, cell);
  });
  for (const p of ctx.c.palaces) {
    const c = grid.querySelector(`.cung[data-chi="${"子丑寅卯辰巳午未申酉戌亥".indexOf(p.branch)}"]`);
    if (c) { c.tabIndex = 0; c.setAttribute("aria-label", `Ô ${p.name_vi}, chạm để xem giải thích`); }
  }
  grid.addEventListener("keydown", (e) => {
    if ((e.key === "Enter" || e.key === " ") && e.target.matches(".cung[data-chi]")) { e.preventDefault(); e.target.click(); }
  });
}

// Thẻ "Đọc theo thứ tự": xem ô nào trước, ô nào sau cho đúng lời sách. Nút bấm và phần "Dễ hiểu lầm" gắn thêm ở app.js.
const HELP_DOC = {
  tuvi: ["Đọc theo thứ tự nào", [
    "Mệnh và Thân trước.",
    "Rồi tới các ô chiếu về Mệnh và ô Phúc Đức.",
    "Kế đó là vận 10 năm đang đi.",
    "Sau cùng mới tới năm đang xem.",
  ]],
  battu: ["Đọc theo thứ tự nào", [
    "Tìm Nhật chủ trước: chữ trên của cột Trụ ngày. Chữ ấy là mình.",
    "Rồi xem cột Trụ tháng. Sách gọi tháng là đề cương, cái khung của cả bảng.",
    "Đọc tên nhỏ trên từng cột (như Chính Tài) để biết chữ ấy là gì với mình.",
    "Sau cùng xem hàng Đại vận và năm đang xem. Đại vận xem chữ dưới, năm xem chữ trên.",
  ]],
  "chon-ngay-kq": ["Đọc theo thứ tự nào", [
    "Nhìn màu trước. Tìm ngày nền vàng (Rất hợp), rồi tới ngày nền xanh (Hợp).",
    "Bỏ các ngày số đỏ (Tránh).",
    "Chạm ngày định chọn và đọc lý do trang ghi.",
    "Sau cùng chọn giờ. Ưu tiên giờ có viền vàng, bỏ giờ bị gạch ngang.",
  ]],
  "mai-hoa-kq": ["Đọc theo thứ tự nào", [
    "Xem Thể và Dụng trước. Thể là mình, Dụng là việc.",
    "Rồi xem dòng Thể và Dụng: hai bên sinh nhau, khắc nhau hay hòa nhau.",
    "Kế đó xem Quẻ hỗ, phần giữa chừng của việc.",
    "Sau cùng xem Quẻ biến, phần kết của việc.",
  ]],
  "ky-mon-kq": ["Đọc theo thứ tự nào", [
    "Xem ô Trực phù và ô Trực sử trước. Ô Trực phù là mình, vì Trực phù luôn đi tới can giờ.",
    "Xem hai ô ấy có tên cách không (dòng chữ nhỏ cuối ô).",
    "Rồi tìm ô của việc đang hỏi: hỏi tiền bạc xem ô có Sinh môn, hỏi chức việc xem ô có Khai môn.",
    "Trong ô ấy xem cửa trước, rồi ba kỳ Ất, Bính, Đinh ở dòng Thiên, rồi tới sao.",
    "Sau cùng rà các ô còn lại.",
  ]],
  "luc-hao-kq": ["Đọc theo thứ tự nào", [
    "Đọc tên quẻ chủ và quẻ biến ở trên cùng.",
    "Tìm dòng có chữ Thế và dòng có chữ Ứng. Thế là mình, Ứng là người hoặc việc bên kia.",
    "Tìm Dụng thần, dòng ứng với điều mình hỏi. Ví dụ hỏi tiền thì tìm dòng 妻財 (Thê Tài).",
    "Đọc ghi chú trong ngoặc vuông cuối dòng ấy. Ghi chú cho biết tháng và ngày gieo giúp hay cản dòng đó.",
    "Dòng có dấu ○ hoặc ㄨ là vạch động. Phần sau mũi tên cho biết vạch ấy đổi thành gì.",
    "Tên sáu thần ở đầu dòng (như Thanh Long) chỉ thêm sắc thái. Sách không dùng để quyết.",
  ]],
};
// Câu sách đi kèm thẻ "Đọc theo thứ tự" (thẻ tri thức bt_nguyet_lenh, bt_dai_van trong knowledge/cards.yaml).
const DOC_Q = {
  // Kỳ Môn: skills/khk-tam-thuc/references/reading-order.md. 統宗, 寶鑑, 元靈經 là bản chép giản thể trên Wikisource.
  "ky-mon": [
    ["先观符使两宫是何格局，有无生克，是否刑墓，然后搜寻其吉凶而详断之", "Trước xem hai cung Trực phù, Trực sử có cách gì, sinh khắc ra sao, có hình, mộ không; sau đó mới tìm điều tốt xấu khác mà đoán kỹ", "Kỳ Môn Độn Giáp Thống Tông, lời chú bài phú cuối sách"],
    ["正时推占重时位，符为我兮使为配", "Xem theo giờ lập bàn thì trọng ô của giờ: Trực phù là mình, Trực sử là người đi cùng", "Kỳ Môn Độn Giáp Thống Tông"],
    ["凡占求财，其说不一。分体用以生门主之", "Xem việc cầu tài, các thuyết khác nhau; chia thể dụng thì lấy Sinh môn làm chủ", "Kỳ Môn Độn Giáp Nguyên Linh Kinh"],
    ["凡占升迁，以开门决之", "Xem việc thăng chức thì lấy Khai môn mà quyết", "Kỳ Môn Độn Giáp Nguyên Linh Kinh"],
    ["选择以奇门会合为上吉。若有门无奇犹为可用，有奇无门则当另择矣", "Chọn giờ thì kỳ và cửa gặp nhau là tốt nhất. Có cửa không có kỳ vẫn dùng được; có kỳ không có cửa thì nên chọn giờ khác", "Kỳ Môn Bảo Giám, phàm lệ"],
    ["假令凶宿得奇門，萬事皆凶不堪使", "Giả như sao dữ gặp kỳ và cửa, mọi việc vẫn xấu, không dùng được", "Yên Ba Điếu Tẩu Ca"],
    ["吉門偶合爾三奇，萬事開三萬事宜。更合從旁加檢點，餘宮不可有微疵", "Cửa tốt gặp ba kỳ thì mọi việc đều nên; lại phải soát các ô bên cạnh, các ô khác không được có vết xấu", "Yên Ba Điếu Tẩu Ca"],
  ],
  "mai-hoa": [
    ["體卦為主，用卦為事，互卦為事之中應，變卦為事之末應", "Quẻ Thể là chủ, quẻ Dụng là việc; quẻ hỗ ứng vào khoảng giữa của việc, quẻ biến ứng vào lúc cuối", "Mai Hoa Dịch Số"],
    ["用克體不宜，體克用則吉。用生體有進益之喜，體生用有耗失之患。體用比和，謀為吉利", "Dụng khắc Thể thì không nên, Thể khắc Dụng thì tốt. Dụng sinh Thể thì mừng vì được thêm, Thể sinh Dụng thì lo hao mất. Thể Dụng hòa nhau thì mưu việc tốt lành", "Mai Hoa Dịch Số, quyển 2"],
  ],
  battu: [
    ["月为提纲", "Tháng là đề cương", "Uyên Hải Tử Bình, bài 论月令"],
    ["大运看支，岁君看干", "Đại vận xem chi, năm xem can", "Uyên Hải Tử Bình, bài 论大运"],
  ],
  // Câu mở đầu bài Thiên can của Trích Thiên Tủy cho từng can ngày (thẻ bt_nhat_chu_* trong knowledge/cards.yaml).
  nhatChu: {
    甲: ["甲木參天，脱胎要火", "Giáp Mộc cao ngất trời, muốn thoát thai thì cần Hỏa"],
    乙: ["乙木雖柔，刲羊解牛", "Ất Mộc tuy mềm, vẫn xẻ được dê, mổ được trâu (chế được Mùi, Sửu)"],
    丙: ["丙火猛烈，欺霜侮雪", "Bính Hỏa mãnh liệt, lấn sương khinh tuyết"],
    丁: ["丁火柔中，內性昭融", "Đinh Hỏa mềm mà trung chính, tính bên trong sáng ấm"],
    戊: ["戊土固重，既中且正", "Mậu Thổ vững nặng, vừa trung vừa chính"],
    己: ["己土卑濕，中正蓄藏", "Kỷ Thổ thấp ẩm, trung chính mà chứa giữ"],
    庚: ["庚金帶煞，剛強為最", "Canh Kim mang sát khí, cứng mạnh bậc nhất"],
    辛: ["辛金軟弱，溫潤而清", "Tân Kim mềm yếu, ấm nhuận mà trong"],
    壬: ["壬水汪洋，能洩金氣", "Nhâm Thủy mênh mông, tiết được khí Kim"],
    癸: ["癸水至弱，達於天津", "Quý Thủy rất yếu mà thông tới bến trời"],
  },
};
function docQuotes(rows) {
  return h("details", { class: "faq doc-sai" }, h("summary", {}, `Lời sách (${rows.length})`),
    rows.map(([han, vi, src]) => h("blockquote", { class: "tour-quote" }, h("span", { lang: "zh-Hans" }, han), h("small", {}, `${vi} (${src})`))));
}

// ---------- Tử Vi: chỉ từng bước trên lá số ----------
let tour = null;
function tourEnd() {
  if (!tour) return;
  tour.root.classList.remove("touring");
  tour.root.querySelectorAll(".tour-on, .tour-cell, .tour-focus").forEach((x) => x.classList.remove("tour-on", "tour-cell", "tour-focus"));
  tour.bar.remove();
  document.body.classList.remove("pc-open");
  const back = tour.back; tour = null;
  if (back && document.contains(back)) back.focus({ preventScroll: true });
}
function tuviTour(root, back) {
  const grid = root.querySelector(".tuvi");
  if (!grid) return;
  const menh = grid.querySelector(".cung.menh");
  const hoa = grid.querySelector(".hoa:not(.luu)");
  runTour(root, back, "Cách đọc lá số, từng bước", [
    [grid, "Lá số có 12 ô. Mỗi ô nói về một mảng đời: bản thân, anh em, vợ chồng, con cái, tiền bạc…"],
    [menh, "Bắt đầu từ ô Mệnh, ô có viền đậm. Ô này nói về chính người xem."],
    [menh && menh.querySelector("ul.main"), "Chữ đậm là sao chính. Chữ nhỏ bên cạnh cho biết sao sáng hay tối ở ô này: Miếu sáng nhất, Hãm tối nhất."],
    [hoa && hoa.closest("li, span"), "Nhãn màu tính theo năm sinh: Lộc (tiền bạc, thuận lợi), Quyền (quyền hành), Khoa (danh tiếng, học hành), Kỵ (vướng mắc)."],
    [menh && menh.querySelector(".aux"), "Chữ thường bên dưới là sao phụ, đi kèm sao chính."],
    [menh && menh.querySelector(".cung-foot"), "Số như 5–14 là vận 10 năm theo tuổi. Ô có nhãn ĐH là vận đang đi, TH là năm đang xem."],
    [grid.querySelector(".center"), "Ô giữa ghi ngày sinh âm lịch và năm đang xem."],
    [menh, "Chạm một ô bất kỳ để đọc giải thích của ô đó. Chạm chữ có gạch chấm để xem nghĩa của chữ."],
  ]);
}

// Khung chung cho các phần chỉ từng bước. Mỗi bước: [phần tử hoặc mảng phần tử, lời chỉ, câu sách [chữ Hán, nghĩa, chỗ trích]].
function runTour(root, back, label, raw) {
  const grid = root.querySelector(".tuvi");
  palaceClose();
  if (tour) tourEnd();
  const steps = raw.map(([el, t, q]) => [[].concat(el || []).filter((x) => x && x.textContent.trim()), t, q]).filter(([els]) => els.length);
  if (!steps.length) return;
  const text = h("p", { class: "tour-text", "aria-live": "polite" });
  const count = h("small", { class: "tour-count" });
  const prev = h("button", { type: "button", class: "ghost small" }, "‹ Quay lại");
  const next = h("button", { type: "button" }, "Tiếp ›");
  const stop = h("button", { type: "button", class: "ghost small" }, "Thôi");
  const qbox = h("blockquote", { class: "tour-quote" });
  const quote = h("details", { class: "tour-src" }, h("summary", {}, "Lời sách"), qbox); // gập sẵn cho thanh chỉ dẫn gọn trên điện thoại
  const jump = h("div", { class: "tour-jump", role: "group", "aria-label": "Tới ô" }); // bước chỉ nhiều ô: mỗi ô một nút để cuộn tới
  // Cuộn cho phần đang chỉ nằm giữa thanh đầu trang và thanh chỉ dẫn (scrollIntoView không biết hai thanh này che mất bao nhiêu).
  const go = (x, block) => {
    const r = x.getBoundingClientRect();
    const head = document.getElementById("top");
    const t0 = (head ? head.getBoundingClientRect().bottom : 0) + 12, t1 = bar.getBoundingClientRect().top - 12;
    const want = block === "start" || r.height > t1 - t0 ? t0 : t0 + (t1 - t0 - r.height) / 2;
    window.scrollBy({ top: r.top - want, behavior: motionOk() ? "smooth" : "auto" });
  };
  const bar = h("section", { class: "tour card", role: "dialog", "aria-label": label },
    count, text, jump, quote, h("div", { class: "tour-actions" }, prev, stop, next));
  document.body.append(bar);
  document.body.classList.add("pc-open");
  root.classList.add("touring");
  tour = { root, bar, back, i: 0 };
  const show = (i) => {
    tour.i = i;
    root.querySelectorAll(".tour-on, .tour-cell").forEach((x) => x.classList.remove("tour-on", "tour-cell"));
    const [els, t, q] = steps[i];
    const el = els[0];
    let cell = null;
    for (const x of els) {
      x.classList.add("tour-on");
      const c = x.closest(".tuvi > *");
      if (c) { c.classList.add("tour-cell"); cell = cell || c; }
    }
    if (grid) grid.classList.toggle("tour-focus", !!cell); // chỉ làm mờ các ô khác khi bước đang chỉ vào một ô
    text.textContent = t;
    const cells = els.filter((x) => x.dataset && x.dataset.cung);
    jump.hidden = cells.length < 2;
    jump.replaceChildren(...(cells.length < 2 ? [] : cells.map((x) => h("button", { type: "button", class: "ghost small", onclick: () => go(x, "start") }, x.dataset.cung))));
    quote.hidden = !q;
    quote.open = false;
    if (q) qbox.replaceChildren(h("span", { lang: "zh" }, q[0]), h("small", {}, `${q[1]} (${q[2]})`));
    count.textContent = `Bước ${i + 1} / ${steps.length}`;
    prev.disabled = i === 0;
    next.textContent = i === steps.length - 1 ? "Xong" : "Tiếp ›";
    const tall = els.length > 1 || el.getBoundingClientRect().height > window.innerHeight * 0.55;
    const top = els.reduce((a, x) => (x.getBoundingClientRect().top < a.getBoundingClientRect().top ? x : a), el); // nhiều ô: cuộn tới ô nằm trên cùng
    go(top, tall ? "start" : "center");
  };
  prev.addEventListener("click", () => show(Math.max(0, tour.i - 1)));
  next.addEventListener("click", () => (tour.i >= steps.length - 1 ? tourEnd() : show(tour.i + 1)));
  stop.addEventListener("click", tourEnd);
  show(0);
  next.focus({ preventScroll: true });
}

// ---------- Tử Vi: đọc theo thứ tự sách dặn ----------
// Thứ tự lấy từ Tử Vi Đẩu Số Toàn Thư, quyển 3, bài 論男女命同異; hai câu về vận lấy từ quyển 1 và quyển 3.
// Mỗi bước chỉ vào đúng ô trên lá số đang xem và kể tên sao trong ô. Trang chỉ đường xem, không đoán tốt xấu thay người xem.
const Q3 = "Toàn Thư, quyển 3";
const DOC_SAI = ["Dễ hiểu lầm", [
  ["Thấy một sao xấu là lo", "Sách dặn không xét riêng một sao. Phải xem sao ấy sáng hay tối, đi cùng sao nào, ba ô chiếu về có gì.", "祸福不可一途而惟，吉凶不可一例而断", "Họa phúc không xét theo một đường, tốt xấu không đoán theo một lệ", "Toàn Thư, quyển 1"],
  ["Mệnh đẹp là cả đời đẹp", "Lá số gốc mới là một nửa. Nửa còn lại là vận 10 năm và từng năm.", "身命得星為要，限度遇吉為榮", "Mệnh, Thân được sao tốt là điều cốt yếu; vận gặp sao tốt thì vẻ vang", "Toàn Thư, quyển 1"],
  ["Chỉ đọc ô Mệnh", "Ô nào cũng xem cùng ô đối diện và hai ô tam hợp. Chạm một ô thì bốn ô ấy sáng lên.", "四正吉星定為貴，三方殺拱少為奇", "Bốn ô chính có sao tốt thì định là quý; ba phương ít sao dữ chầu về mới là đẹp", "Toàn Thư, quyển 1"],
  ["Đọc xong là kết luận ngay", "Sách dặn xét kỹ nhiều ô rồi mới nói. Lá số để tham khảo, hiểu mình và liệu việc.", "须要仔细参详，方可断人祸福荣辱", "Phải xét thật kỹ rồi mới luận được họa phúc, vinh nhục của người", Q3],
]];

function docSaiCard() {
  const [title, rows] = DOC_SAI;
  return h("details", { class: "faq doc-sai" }, h("summary", {}, `${title} (${rows.length})`),
    rows.map(([q, a, han, vi, src]) => h("details", {}, h("summary", {}, q), h("p", {}, a),
      h("blockquote", { class: "tour-quote" }, h("span", { lang: "zh" }, han), h("small", {}, `${vi} (${src})`)))));
}

function tuviDoc(root, back, ctx) {
  const grid = root.querySelector(".tuvi");
  if (!grid) return;
  const cell = (n) => grid.querySelector(`.cung[data-cung="${n}"]`);
  const stars = (n) => { const p = ctx.byName[n]; return p ? p.main_stars.map((s) => s.vi + (s.brightness ? ` (${s.brightness.vi})` : "")) : []; };
  const ke = (n) => { const l = stars(n); return l.length ? `${n} có ${l.join(", ")}` : `${n} không có sao chính`; };
  const than = ctx.c.palaces.find((p) => p.is_than);
  const nu = /^(f|female|女|nữ)$/i.test(String((ctx.r.normalized_input || {}).sex || ""));
  const mk = (t) => { const b = [...grid.querySelectorAll(".cung .mk")].find((x) => x.textContent.split(" ").includes(t)); return b ? b.closest(".cung") : null; };
  const dh = mk("ĐH"), th = mk("TH"), tt = mk("TT");
  const ten = (el) => (el ? el.dataset.cung : "");
  const B1 = [[cell("Mệnh"), than && cell(than.name_vi)],
    `Xem Mệnh và Thân trước. Ô ${ke("Mệnh")}.${than ? ` Thân nằm ở ô ${than.name_vi}.` : ""} Miếu, Vượng là sao sáng; Hãm là sao tối.`];
  const PHUC = `Xem ô Phúc Đức, nói về phúc phần và đời sống tinh thần. Ô ${ke("Phúc Đức")}.`;
  const order = nu ? [
    [...B1, ["女命先看身命吉凶", "Với nữ, trước hết xem Mệnh và Thân", Q3]],
    [cell("Phúc Đức"), `${PHUC}`, ["次看福德宫吉凶", "Kế đó xem ô Phúc Đức", Q3]],
    [cell("Phu Thê"), `Xem ô Phu Thê, chuyện vợ chồng. Ô ${ke("Phu Thê")}.`, ["三看夫君", "Thứ ba xem ô chồng", Q3]],
    [[cell("Tử Tức"), cell("Tài Bạch"), cell("Điền Trạch")], "Xem ba ô Tử Tức (con cái), Tài Bạch (tiền bạc), Điền Trạch (nhà đất).", ["四看子媳财帛田宅", "Thứ tư xem con cái, dâu rể, tiền bạc, nhà đất", Q3]],
  ] : [
    [...B1, ["男命先看身命", "Với nam, trước hết xem Mệnh và Thân", Q3]],
    [[cell("Tài Bạch"), cell("Quan Lộc"), cell("Thiên Di")], `Xem ba ô chiếu về Mệnh: Tài Bạch (tiền bạc), Quan Lộc (công việc), Thiên Di (ra ngoài). Sao sáng là tốt. Sao tối lại thêm sao dữ là xấu.`,
      ["次看财帛宫禄迁移，俱要庙旺为吉，落陷聚凶为凶", "Kế đó xem Tài Bạch, Quan Lộc, Thiên Di: đều cần sao sáng mới tốt; sao tối lại tụ sao dữ thì xấu", Q3]],
    [cell("Phúc Đức"), `${PHUC}`, ["三看福德", "Thứ ba xem ô Phúc Đức", Q3]],
    [[cell("Điền Trạch"), cell("Nô Bộc"), cell("Tật Ách")], "Xem tiếp Điền Trạch (nhà đất), Nô Bộc (bạn bè, người giúp việc), Tật Ách (sức khỏe).", ["又看田宅奴仆疾厄宫吉凶", "Lại xem Điền Trạch, Nô Bộc, Tật Ách", Q3]],
  ];
  runTour(root, back, "Đọc lá số theo thứ tự sách dặn", [
    ...order,
    [dh, `Xem vận 10 năm đang đi: ô ${ten(dh)}, có nhãn ĐH. Đọc ô này như đã đọc ô Mệnh.`,
      ["如宫分星缠全吉庙旺得地，无擎羊陀罗火铃空劫者，主十年安静", "Ô của vận toàn sao tốt, sáng, không có sáu sao dữ thì mười năm yên ổn", Q3]],
    [[th, tt], `Sau cùng xem năm đang xem: ô có nhãn TH (${ten(th)}) và ô có nhãn TT (${ten(tt)}). Nhãn viền đứt là tứ hóa của riêng năm ấy.`,
      ["加凑大小岁月日时五者参详吉凶推断", "Gộp vận 10 năm, vận năm, Thái Tuế, tháng, ngày, giờ mà xét rồi mới luận", Q3]],
    [grid, "Đọc đủ các bước rồi mới gộp lại. Chạm một ô bất kỳ để đọc nghĩa từng sao trong ô đó."],
  ]);
}

// ---------- Bát Tự: chỉ từng cột theo thứ tự ----------
function battuDoc(root, back) {
  const bt = root.querySelector(".bt");
  if (!bt) return;
  const cols = [...bt.querySelectorAll(".pillars .pillar")];
  const day = bt.querySelector(".pillar.day");
  const big = day ? day.querySelector(".big") : null, el = day ? day.querySelector(".el") : null;
  const now = bt.querySelector(".dayun .step.now") || bt.querySelector(".dayun");
  const hop = [...bt.querySelectorAll(".divider")].find((x) => x.textContent === "Hợp xung");
  runTour(root, back, "Đọc Bát Tự theo thứ tự", [
    [day, `Tìm Nhật chủ trước: chữ trên của cột Trụ ngày${big ? `, ở đây là ${big.textContent}${el ? ` (hành ${el.textContent})` : ""}` : ""}. Chữ ấy là mình.`,
      big && DOC_Q.nhatChu[big.textContent] ? [...DOC_Q.nhatChu[big.textContent], "Trích Thiên Tủy, bài Thiên can"] : undefined],
    [cols[1], "Rồi xem cột Trụ tháng. Sách gọi tháng là đề cương, cái khung của cả bảng.", DOC_Q.battu[0]],
    [cols.filter((c) => c !== day).map((c) => c.querySelector(".god")), "Đọc tên nhỏ trên ba cột còn lại. Tên ấy cho biết chữ đó là gì với mình. Chạm tên để xem nghĩa."],
    [hop && hop.nextElementSibling, "Xem mục Hợp xung: chữ nào hợp nhau, chữ nào xung nhau. Hợp chưa chắc đã hóa."],
    [now, "Xem hàng Đại vận. Ô viền vàng là vận 10 năm đang đi. Sách dặn đại vận xem chữ dưới.", DOC_Q.battu[1]],
    [bt.querySelector(".card.ln"), "Sau cùng xem thẻ năm đang xem. Với năm thì xem chữ trên."],
  ]);
}

// ---------- Mai Hoa: chỉ từng bước trên quẻ ----------
function maihoaDoc(root, back) {
  const mh = root.querySelector(".mh");
  if (!mh) return;
  const row = (t) => { const dt = [...mh.querySelectorAll("dt")].find((x) => x.textContent.startsWith(t)); return dt ? [dt.nextElementSibling] : []; };
  const val = (t) => { const r = row(t); return r[0] ? r[0].textContent : ""; };
  const Q = DOC_Q["mai-hoa"];
  runTour(root, back, "Đọc quẻ Mai Hoa theo thứ tự", [
    [[...row("Thể (" ), ...row("Dụng (")], `Xem Thể và Dụng trước. Thể là mình: ${val("Thể (")}. Dụng là việc: ${val("Dụng (")}.`, Q[0]],
    [row("Thể và Dụng"), `Rồi xem hai bên đối với nhau: ${val("Thể và Dụng")}. Mở Lời sách để xem sách xét từng trường hợp ra sao.`, Q[1]],
    [row("Quẻ hỗ"), "Kế đó xem Quẻ hỗ, phần giữa chừng của việc.", Q[0]],
    [row("Quẻ biến"), `Sau cùng xem Quẻ biến, phần kết của việc: ${val("Quẻ biến")}.`, Q[0]],
  ]);
}

// ---------- Kỳ Môn: chỉ từng ô theo thứ tự ----------
// Thứ tự theo 奇門遁甲統宗 (符使 trước, rồi mới tìm tốt xấu khác); nội dung từng bước theo 寶鑑, 元靈經, 煙波釣叟歌.
function kymonDoc(root, back) {
  const qm = root.querySelector(".qimen");
  if (!qm) return;
  const Q = DOC_Q["ky-mon"];
  const cells = [...qm.querySelectorAll(".cung[data-cung]")];
  const phu = qm.querySelector(".cung.zhifu"), su = qm.querySelector(".cung.zhishi");
  const byDoor = (d) => cells.find((c) => c.dataset.door === d);
  const sinh = byDoor("Sinh"), khai = byDoor("Khai");
  const ten = (el) => (el ? el.dataset.cung : "");
  const tags = [phu, su].filter(Boolean).map((c) => c.querySelector(".qm-cach")).filter(Boolean);
  runTour(root, back, "Đọc bàn Kỳ Môn theo thứ tự", [
    [[phu, su], `Xem ô Trực phù (${ten(phu)}) và ô Trực sử (${ten(su)}) trước. Trực phù luôn đi tới can giờ, nên ô Trực phù là mình.`, Q[1]],
    [tags.length ? tags : [phu, su], tags.length ? "Đọc tên cách trong hai ô ấy. Chạm tên cách để xem nghĩa." : "Hai ô ấy không có tên cách nào. Sách dặn xem cách, sinh khắc, hình, mộ ở hai ô này trước.", Q[0]],
    [[sinh, khai], `Rồi tìm ô của việc đang hỏi. Hỏi tiền bạc xem ô có Sinh môn (${ten(sinh)}), hỏi chức việc xem ô có Khai môn (${ten(khai)}).`, Q[2]],
    [sinh && sinh.querySelector(".door"), "Trong ô của việc, xem cửa trước. Lấy ô Sinh môn làm ví dụ.", Q[4]],
    [sinh && sinh.querySelector(".td"), "Rồi xem dòng Thiên có kỳ Ất, Bính hay Đinh không. Có cửa lại có kỳ là tốt nhất; có kỳ mà không có cửa thì sách dặn chọn giờ khác."],
    [sinh && sinh.querySelector(".qm-sao"), "Sau đó xem sao. Sao dữ như Thiên Bồng, Thiên Nhuế thì dù có kỳ có cửa sách vẫn dặn đừng dùng.", Q[5]],
    [qm, "Sau cùng rà các ô còn lại. Ô mình dùng đã tốt thì các ô khác cũng không được có vết xấu.", Q[6]],
  ]);
}
const DOC_TOUR = { "mai-hoa": maihoaDoc, "ky-mon": kymonDoc };
const DOC_BTN = { "mai-hoa": "Chỉ từng bước trên quẻ", "ky-mon": "Chỉ từng ô theo thứ tự" };
