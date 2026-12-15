/* Khai báo form từng môn, nút Sáng/Tối/Tự động và cỡ chữ.
   Tách từ app.js (audit 15/12/2026). Các tệp app-*.js là script thường (defer), chạy theo thứ tự trong index.html
   và dùng chung biến toàn cục; app.js nạp cuối cùng và gọi boot(). */
"use strict";

// ---------- khai báo form từng môn ----------
const TIME_HINT = "giờ địa phương";
// K-01: functions, so a page left open overnight still shows the current time and year.
const thisYear = () => new Date().getFullYear();
// K-06: Năm xem trong 1900–2100 (máy chủ cũng chặn, web/khk_api.py). Báo bằng câu tiếng Việt;
// ô nằm trong phần "⚙ Tùy chọn" đang gập thì mở ra để trình duyệt trỏ được tới ô.
const YEAR_MIN = 1900, YEAR_MAX = 2100;
function limitYear(input) {
  input.min = YEAR_MIN; input.max = YEAR_MAX; input.inputMode = "numeric";
  const check = () => { const v = input.validity; input.setCustomValidity(v.rangeOverflow || v.rangeUnderflow || v.stepMismatch || v.badInput ? `Năm xem phải từ ${YEAR_MIN} đến ${YEAR_MAX}.` : ""); };
  input.addEventListener("input", check);
  input.addEventListener("invalid", () => { const d = input.closest("details"); if (d) d.open = true; });
  check();
  return input;
}
// KA-01: múi giờ trong -12…+14, cùng khoảng máy chủ nhận (Tử Vi và Bát Tự trả 422 khi ngoài khoảng).
const UTC_MIN = -12, UTC_MAX = 14;
function limitUtc(input) {
  input.min = UTC_MIN; input.max = UTC_MAX; input.step = "0.5"; input.inputMode = "decimal";
  const check = () => { const v = input.validity; input.setCustomValidity(v.rangeOverflow || v.rangeUnderflow || v.stepMismatch || v.badInput ? `Múi giờ phải từ ${UTC_MIN} đến +${UTC_MAX} (Việt Nam là 7).` : ""); };
  input.addEventListener("input", check);
  input.addEventListener("invalid", () => { const d = input.closest("details"); if (d) d.open = true; });
  check();
  return input;
}
const LATE_ZI = { name: "late_zi_rule", label: "Sinh 23:00–23:59 thì", type: "select", late: true, options: [["", "(chọn)"], ["next_day", "tính sang ngày hôm sau"], ["same_day", "giữ ngày cũ"]] };
const UTC = { name: "utc_offset", label: "Múi giờ (UTC+)", type: "number", value: 7, step: "0.5", adv: true, utc: true };

const FORMS = {
  "tu-vi": [
    { name: "calendar_type", label: "Loại lịch", type: "select", options: [["solar", "Dương lịch"], ["lunar", "Âm lịch"]] },
    { name: "birth_time", label: "Ngày giờ sinh", type: "datetime", hint: TIME_HINT, required: true },
    { name: "is_leap_month", label: "Tháng nhuận (âm lịch)", type: "checkbox" },
    { name: "gender", label: "Giới tính", type: "select", options: [["nam", "Nam"], ["nữ", "Nữ"]] },
    { name: "query_year", label: "Năm xem", type: "number", value: thisYear, year: true },
    { name: "secondary_aux_profiles", label: "An Khôi, Việt, Hỏa, Linh (dị bản °)", type: "checkbox" },
    { name: "vn_stars", label: "Thêm sao theo sách Việt (ᵛ)", type: "checkbox" },
    LATE_ZI, UTC,
  ],
  "bat-tu": [
    { name: "birth_time", label: "Ngày giờ sinh (dương lịch)", type: "datetime", hint: TIME_HINT, required: true },
    { name: "sex", label: "Giới tính", type: "select", options: [["nam", "Nam"], ["nữ", "Nữ"]] },
    { name: "query_year", label: "Năm xem", type: "number", value: thisYear, year: true },
    LATE_ZI, UTC,
  ],
  "lich": [
    { name: "action", label: "Tra", type: "select", options: [["pillars", "Tứ trụ của một thời điểm"], ["terms", "24 tiết khí của một năm"], ["dayun_jie", "Số ngày tới tiết (khởi đại vận)"]] },
    { name: "birth_time", label: "Thời điểm", type: "datetime", hint: "cho tứ trụ, khởi đại vận" },
    { name: "sex", label: "Giới tính", type: "select", options: [["", "(cho khởi đại vận)"], ["male", "Nam"], ["female", "Nữ"]] },
    { name: "year", label: "Năm", type: "number", hint: "cho 24 tiết khí" },
    LATE_ZI, UTC,
  ],
  "luc-hao": [
    { name: "question", label: "Việc muốn xem", required: true },
    { name: "cast_time", label: "Lúc gieo quẻ", placeholder: "2026-11-22 09:30", hint: TIME_HINT, value: nowStr },
    { name: "lines", label: "Sáu hào, từ hào sơ (dưới) lên", placeholder: "7,8,9,7,6,8", hint: "6 lão âm động, 7 thiếu dương, 8 thiếu âm, 9 lão dương động", required: true },
    { name: "useful", label: "Dụng thần", type: "select", options: [["", "(chưa chọn)"], ["父母", "Phụ Mẫu 父母"], ["兄弟", "Huynh Đệ 兄弟"], ["官鬼", "Quan Quỷ 官鬼"], ["妻財", "Thê Tài 妻財"], ["子孫", "Tử Tôn 子孫"]] },
    UTC,
  ],
  "mai-hoa": [
    { name: "question", label: "Việc muốn xem", required: true },
    { name: "method", label: "Cách khởi quẻ", type: "select", options: [["time", "Theo năm tháng ngày giờ"], ["numbers", "Theo số đếm"]] },
    { name: "cast_time", label: "Lúc khởi quẻ", placeholder: "2026-11-22 09:30", hint: TIME_HINT, value: nowStr },
    { name: "numbers", label: "Số đếm (nếu khởi theo số)", placeholder: "5 hoặc 5,8", hint: "một số thì ghép với giờ" },
    UTC,
  ],
  "trach-nhat": [
    { name: "action", label: "Việc", type: "select", options: [["嫁娶", "Cưới gả 嫁娶"]], source: "actions" },
    { name: "start_date", label: "Từ ngày", type: "date", required: true },
    { name: "end_date", label: "Đến ngày", type: "date", required: true },
    { name: "people_year", label: "Can chi năm sinh người làm việc", placeholder: "庚午, 癸酉", hint: "tùy chọn, nhiều người thì cách nhau dấu phẩy" },
    { name: "top_n", label: "Số ngày tốt tối đa", type: "number", value: 5 },
  ],
  "tam-thuc": [
    { name: "system", label: "Thức", type: "select", options: [["qimen", "Kỳ Môn Độn Giáp"], ["taiyi", "Thái Ất (tuế kế)"], ["qizheng", "Thất Chính Tứ Dư"]] },
    { name: "time", label: "Thời điểm (Kỳ Môn, Thất Chính)", placeholder: "2026-11-22 09:30", value: nowStr },
    { name: "year", label: "Năm (Thái Ất)", type: "number", value: thisYear },
    UTC,
  ],
  "van-menh": [
    { name: "label", label: "Tên hồ sơ", placeholder: "ví dụ: Bố" },
    { name: "calendar_type", label: "Loại lịch", type: "select", options: [["solar", "Dương lịch"], ["lunar", "Âm lịch"]] },
    { name: "birth_time", label: "Ngày giờ sinh", type: "datetime", hint: TIME_HINT, required: true },
    { name: "is_leap_month", label: "Tháng nhuận (âm lịch)", type: "checkbox" },
    { name: "gender", label: "Giới tính", type: "select", options: [["nam", "Nam"], ["nữ", "Nữ"]] },
    { name: "query_year", label: "Năm xem", type: "number", value: thisYear, year: true },
    { name: "journal", label: "Nhật ký sự kiện", type: "textarea", placeholder: "2015-09-01 | Đổi việc\n2019-03-20 | Chuyển nhà", hint: "mỗi dòng: ngày | việc. Chỉ gửi kèm lần tính này, máy chủ không lưu." },
    LATE_ZI, UTC,
  ],
};
// Môn nào hiện bản văn bản do CLI dựng sẵn (dễ đọc hơn JSON)
const TEXT_FORMAT = { "van-menh": "md" };
// Lục Hào, Mai Hoa: vẽ quẻ từ JSON, kèm bản văn bản CLI dựng sẵn bên dưới
const WITH_TEXT = { "luc-hao": "text", "mai-hoa": "text" };
// K-10: trang mở từ trang chủ cho người mới (ô "Hỏi một việc"): không hiện ô "Thêm trường JSON" và phần "Dữ liệu JSON".
const BEGINNER = new Set(["mai-hoa"]);
const GLYPH = { "tu-vi": "紫微", "bat-tu": "八字", "lich": "節氣", "luc-hao": "六爻", "mai-hoa": "梅花", "trach-nhat": "擇日", "tam-thuc": "三式", "van-menh": "命書" };

// ---------- giao diện: ba nút riêng Sáng / Tối / Tự động, chạm nút nào là chọn nút đó ----------
// "Tự động" theo giờ mặt trời mọc, lặn ở TP.HCM (theme-boot.js), giống qhome.cloud.
function paintSeg(seg, value) {
  if (!seg) return;
  [...seg.querySelectorAll("button")].forEach((b, i) => {
    const on = b.dataset.set === value;
    b.setAttribute("aria-pressed", String(on));
    if (on) seg.dataset.i = String(i);
  });
}
function setupTheme() {
  const seg = $("theme-seg"), kt = window.khkTheme, root = document.documentElement;
  const paint = () => paintSeg(seg, root.dataset.themeMode || "auto");
  paint();
  if (!seg || !kt) return;
  seg.addEventListener("click", (e) => {
    const b = e.target.closest("button[data-set]");
    if (b) { themeSwap(() => kt.set(b.dataset.set)); paint(); }
  });
  kt.follow(() => { if (root.dataset.themeMode === "auto") themeSwap(() => kt.apply("auto")); });
}

// U-01: đổi Sáng/Tối bằng một lần hòa màu cả trang (View Transition, 0,32 giây), thay cho hàng trăm
// chuyển màu từng phần tử. Trình duyệt không hỗ trợ hoặc "giảm chuyển động" thì đổi ngay.
function themeSwap(change) {
  const root = document.documentElement;
  const before = root.dataset.theme;
  const reduced = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduced || document.hidden || typeof document.startViewTransition !== "function" || root.classList.contains("vt-trang")) { change(); return; }
  root.classList.add("vt-theme");
  let t;
  try {
    t = document.startViewTransition(() => { change(); if (root.dataset.theme === before) t?.skipTransition?.(); });
  } catch { root.classList.remove("vt-theme"); change(); return; }
  t.finished.finally(() => root.classList.remove("vt-theme"));
}

// ---------- cỡ chữ: ba nút riêng Vừa / To / Rất to (theme-boot.js đặt sẵn lúc nạp trang) ----------
const TEXT_KEY = "khk.text";
function setupText() {
  const seg = $("text-seg"), root = document.documentElement;
  if (!seg) return;
  const paint = () => paintSeg(seg, root.dataset.text || "");
  seg.addEventListener("click", (e) => {
    const b = e.target.closest("button[data-set]");
    if (!b) return;
    const next = b.dataset.set;
    if (next === (root.dataset.text || "")) return;
    if (next) root.dataset.text = next; else delete root.dataset.text;
    store.set(TEXT_KEY, next);
    if (typeof glossClose === "function") glossClose();
    paint();
  });
  paint();
}

// KA-02: đầu trang ghi tên năm âm lịch (đổi ở Tết), khớp dòng ngày âm của Lịch và lịch in. Can chi năm của
// tứ trụ đổi ở Lập Xuân nên có vài tuần quanh Tết hai tên khác nhau; khi đó title nói rõ cả hai.
function yearName(r) { return r.lunar ? r.lunar.year_vi : `${r.ganzhi.year.vi} (theo tiết khí)`; }
function yearTitle(r) {
  if (!r.lunar) return "";
  const gz = r.ganzhi.year.vi;
  return `Năm âm lịch ${r.lunar.year_vi}` + (gz !== r.lunar.year_vi ? `; can chi năm theo tiết khí (đổi ở Lập Xuân): ${gz}` : "");
}

async function todayLine() {
  try {
    const r = await api("api/hom-nay");
    if (!r.ok) return;
    const el = $("today-line");
    el.textContent = `${yearName(r)} · ${r.solar_term.current.vi}`;
    el.title = yearTitle(r);
  } catch { /* không có thì thôi */ }
}

function loading() {
  // Huy hiệu bát quái: vòng đứng yên, âm dương xoay nhanh trong lúc tính.
  const emblem = h("span", { class: "emblem sm", "aria-hidden": "true" },
    h("img", { class: "em-ring", src: "yinyang.svg", alt: "" }), h("img", { class: "em-core", src: "am-duong.svg", alt: "" }));
  return h("div", { class: "loading" }, emblem, h("span", {}, "Đang tính theo sách…"));
}

function nowStr() {
  const d = new Date(), p = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}
