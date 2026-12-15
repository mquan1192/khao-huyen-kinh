/* KHK web: một trang, không thư viện ngoài. Chỉ gọi API cùng máy chủ; không lưu dữ liệu người dùng. */
"use strict";

const qs = new URLSearchParams(location.search);
const EMBED = qs.get("embed") === "1";
const TOKEN_KEY = "khk.token";
const CHI = ["子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥"];
const CHI_VI = { 子: "Tý", 丑: "Sửu", 寅: "Dần", 卯: "Mão", 辰: "Thìn", 巳: "Tỵ", 午: "Ngọ", 未: "Mùi", 申: "Thân", 酉: "Dậu", 戌: "Tuất", 亥: "Hợi" };

// ---------- tiện ích DOM (không dùng innerHTML với dữ liệu) ----------
// Viết hoa chữ đầu câu: thông báo của máy chủ viết thường.
const cap = (t) => String(t).charAt(0).toUpperCase() + String(t).slice(1);
function h(tag, attrs, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v === null || v === undefined || v === false) continue;
    if (k === "class") el.className = v;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const k of kids.flat()) if (k !== null && k !== undefined && k !== false) el.append(k instanceof Node ? k : String(k));
  return el;
}
const $ = (id) => document.getElementById(id);
// K-11: thanh thẻ: mũi tên trái/phải, Home/End chuyển thẻ; chỉ thẻ đang chọn nhận Tab.
function tabKeys(bar) {
  bar.addEventListener("keydown", (e) => {
    const tabs = [...bar.querySelectorAll('[role="tab"]')];
    const i = tabs.indexOf(document.activeElement);
    const j = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1 }[e.key];
    if (i < 0 || j === undefined) return;
    e.preventDefault();
    const t = tabs[(j + tabs.length) % tabs.length];
    t.focus(); t.click();
  });
}
// K-13: trang đổi màn bằng hash, nên link bỏ qua chỉ chuyển tiêu điểm, không đổi hash.
document.querySelector(".skip-link")?.addEventListener("click", (e) => { e.preventDefault(); $("main").focus(); });
function tabSync(bar) {
  for (const b of bar.querySelectorAll('[role="tab"]')) b.tabIndex = b.getAttribute("aria-selected") === "true" ? 0 : -1;
}
const store = {
  get(k) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch { /* chế độ riêng tư */ } },
};
function token() { return qs.get("token") || store.get(TOKEN_KEY) || ""; }


// ---------- Ô ngày dùng chung ----------
// Mọi chỗ nhập ngày trên web dùng một kiểu: ba ô Ngày / Tháng / Năm theo thứ tự người Việt quen, gõ số là tự nhảy ô,
// dán "15/5/1990" hay "1990-05-15" cũng nhận, kèm nút lịch mở bảng chọn ngày của máy. Giá trị (YYYY-MM-DD, hoặc
// "YYYY-MM-DD HH:MM" khi có giờ) nằm ở ô ẩn mang tên trường; ô ẩn phát sự kiện input mỗi lần đổi.
// o: { name, value, required, time, parts: [tên ô ngày, tháng, năm], minYear, maxYear, label, onchange, lazy }
// lazy: chỉ gọi onchange khi gõ xong (rời khỏi cụm ô, bấm Enter) hoặc chọn trên lịch. Dùng ở chỗ đổi ngày là vẽ lại
// cả trang (Văn khấn): gõ "1" vào ô ngày đã là một ngày hợp lệ, vẽ lại ngay thì mất chỗ đang gõ.
function dateBox(o) {
  o = o || {};
  const minY = o.minYear || 1900, maxY = o.maxYear || 2100, parts = o.parts || [];
  const p2 = (x) => String(x).padStart(2, "0");
  const hid = h("input", { type: "hidden", name: o.name });
  const mk = (i, lbl, ph, len) => h("input", { type: "text", inputmode: "numeric", autocomplete: "off", maxlength: len, placeholder: ph, name: parts[i],
    "aria-label": lbl, required: !!o.required, class: i === 2 ? "db-y" : "db-n" });
  const d = mk(0, "Ngày", "Ngày", 2), m = mk(1, "Tháng", "Tháng", 2), y = mk(2, "Năm", "Năm", 4);
  const t = o.time ? h("input", { type: "time", "aria-label": "Giờ", required: !!o.required, class: "db-t" }) : null;
  const native = h("input", { type: "date", class: "db-native", tabindex: "-1", "aria-hidden": "true", min: `${minY}-01-01`, max: `${maxY}-12-31` });
  let loose = false; // âm lịch: chỉ kiểm khoảng 1–30, 1–12, không kiểm ngày có thật
  const read = () => {
    const D = Number(d.value), M = Number(m.value), Y = Number(y.value);
    const full = /^\d{1,2}$/.test(d.value) && /^\d{1,2}$/.test(m.value) && /^\d{4}$/.test(y.value);
    const any = d.value || m.value || y.value;
    let ok = full && M >= 1 && M <= 12 && Y >= minY && Y <= maxY && D >= 1;
    if (ok) ok = loose ? D <= 30 : D <= new Date(Y, M, 0).getDate();
    y.setCustomValidity(!any || ok ? "" : !full ? "Gõ đủ ngày, tháng và năm (năm 4 số)" : Y < minY || Y > maxY ? `Năm từ ${minY} đến ${maxY}` : "Ngày này không có trong lịch");
    const iso = ok ? `${Y}-${p2(M)}-${p2(D)}` : "";
    const v = !iso ? "" : t ? (t.value ? `${iso} ${t.value}` : "") : iso;
    if (iso && !loose) native.value = iso;
    if (v !== hid.value) {
      hid.value = v;
      hid.dispatchEvent(new Event("input", { bubbles: true }));
      if (o.onchange && !o.lazy) o.onchange(v);
    }
  };
  let told = o.value || "";
  const tell = () => { if (o.lazy && o.onchange && hid.value && hid.value !== told) { told = hid.value; o.onchange(hid.value); } };
  const set = (v) => {
    const k = /^\s*(\d{4})-(\d{1,2})-(\d{1,2})(?:[ T](\d{1,2}:\d{2}))?/.exec(v || "") ;
    const g = k ? null : /^\s*(\d{1,2})[\/.\- ](\d{1,2})[\/.\- ](\d{4})/.exec(v || "");
    if (k) { y.value = k[1]; m.value = String(Number(k[2])); d.value = String(Number(k[3])); if (t && k[4]) t.value = k[4].padStart(5, "0"); }
    else if (g) { d.value = String(Number(g[1])); m.value = String(Number(g[2])); y.value = g[3]; }
    else if (!v) { d.value = m.value = y.value = ""; if (t) t.value = ""; }
    else return false;
    read();
    return true;
  };
  const order = [d, m, y, ...(t ? [t] : [])];
  order.slice(0, 3).forEach((el, i) => {
    el.addEventListener("input", (e) => {
      e.stopPropagation(); // chỉ ô ẩn báo ra ngoài, và chỉ khi giá trị thật sự đổi
      const raw = el.value;
      if (/\d\D+\d/.test(raw) && set(raw)) return; // gõ hoặc dán cả ngày vào một ô
      el.value = raw.replace(/\D/g, "").slice(0, i === 2 ? 4 : 2);
      // Gõ dấu ngăn ("/", "-", ".", dấu cách) sau số thì sang ô kế.
      if (/\d\D$/.test(raw) && order[i + 1]) { order[i + 1].focus(); read(); return; }
      // Đủ số thì nhảy sang ô kế: ngày 4–9 hoặc hai chữ số, tháng 2–9 hoặc hai chữ số.
      const done = i === 2 ? el.value.length === 4 : el.value.length === 2 || Number(el.value) > (i === 0 ? 3 : 1);
      if (done && order[i + 1] && document.activeElement === el) order[i + 1].focus();
      read();
    });
    el.addEventListener("keydown", (e) => { if (e.key === "Backspace" && !el.value && i > 0) { order[i - 1].focus(); e.preventDefault(); } });
    el.addEventListener("focus", () => el.select());
  });
  if (t) t.addEventListener("input", (e) => { e.stopPropagation(); read(); });
  native.addEventListener("input", (e) => e.stopPropagation());
  native.addEventListener("change", (e) => { e.stopPropagation(); if (native.value) { set(native.value); tell(); } });
  const pick = h("button", { type: "button", class: "db-pick", "aria-label": "Mở lịch để chọn ngày", title: "Chọn trên lịch", onclick: () => {
    try { native.showPicker(); } catch { native.focus(); }
  } }, h("span", { "aria-hidden": "true" }, "▦"));
  const date = h("div", { class: "db-date" },
    d, h("i", { "aria-hidden": "true" }, "/"), m, h("i", { "aria-hidden": "true" }, "/"), y);
  const el = h("div", { class: "datebox", role: "group", "aria-label": o.label || "Ngày, tháng, năm" },
    date, pick, native, t, hid);
  el.addEventListener("focusout", (e) => { if (!el.contains(e.relatedTarget)) tell(); });
  el.addEventListener("keydown", (e) => { if (e.key === "Enter" && o.lazy) { e.preventDefault(); tell(); } });
  hid.khkSet = set;
  hid.khkInvalid = (msg) => { y.setCustomValidity(msg); y.reportValidity(); const off = () => { y.setCustomValidity(""); read(); el.removeEventListener("input", off, true); }; el.addEventListener("input", off, true); };
  el.setLoose = (b) => { loose = !!b; pick.hidden = loose; read(); };
  el.input = hid;
  if (o.value) set(o.value);
  return el;
}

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

// ---------- API ----------
async function api(path, body, format) {
  const url = path + (format && format !== "json" ? `?format=${format}` : "");
  const headers = { "Accept": "application/json" };
  const t = token();
  if (t) headers["Authorization"] = `Bearer ${t}`;
  const opt = { headers, method: body === undefined ? "GET" : "POST" };
  if (body !== undefined) { headers["Content-Type"] = "application/json"; opt.body = JSON.stringify(body); }
  let res;
  try { res = await fetch(url, opt); } catch {
    return { ok: false, error: { code: "NETWORK", message: "không kết nối được máy chủ. Kiểm tra mạng rồi thử lại" } };
  }
  let data;
  try { data = await res.json(); } catch { data = { ok: false, error: { code: `HTTP_${res.status}`, message: res.statusText } }; }
  if (res.status === 401) showAuth();
  return data;
}

// ---------- trạng thái ----------
let MON = [];
let current = null;

async function boot() {
  if (EMBED) document.body.classList.add("embed");
  setupTheme();
  setupText();
  todayLine();
  if (qs.get("token")) {
    store.set(TOKEN_KEY, qs.get("token"));
    // Không để mã nằm lại trên thanh địa chỉ, lịch sử trình duyệt hay ảnh chụp màn hình.
    const u = new URL(location.href); u.searchParams.delete("token"); history.replaceState(null, "", u);
  }
  setupPin();
  const health = await api("api/health");
  if (health.auth_required && !token()) return showAuth();
  const list = await api("api/mon");
  if (!list.ok) { if (list.error && list.error.code === "UNAUTHORIZED") return showAuth(); return showError($("result"), list); }
  startApp(list.mon);
}

// Dựng menu và trang đầu. Gọi từ boot, hoặc ngay sau khi nhập đúng mật mã (màn mở kho, không tải lại trang).
function startApp(mon) {
  MON = mon;
  $("foot").hidden = false;
  const nav = $("nav");
  // Menu chỉ giữ các mục dùng hằng ngày; các môn chuyên sâu nằm trong trang "Công cụ khác".
  nav.append(h("a", { href: "#", "data-key": "" }, "Trang chủ"), h("a", { href: "#la-so", "data-key": "la-so" }, "Xem lá số"), h("a", { href: "#chon-ngay", "data-key": "chon-ngay" }, "Chọn ngày"), h("a", { href: "#lich-van-nien", "data-key": "lich-van-nien" }, "Lịch"), h("a", { href: "#van-khan", "data-key": "van-khan" }, "Văn khấn"), h("a", { href: "#phong-thuy", "data-key": "phong-thuy" }, "Phong thủy"), h("a", { href: "#tu-dien", "data-key": "tu-dien" }, "Từ điển"),
    h("a", { href: "#cong-cu", "data-key": "cong-cu" }, "Công cụ khác"), h("a", { href: "#ve-khk", "data-key": "ve-khk" }, "Về KHK"));
  // Đổi trang êm (chuyen-canh.js): trang cũ mờ đi, trang mới hiện dần và trượt nhẹ vào; "giảm chuyển động" thì đổi ngay.
  window.addEventListener("hashchange", () => {
    const from = $("home").hidden ? $("panel").dataset.view : "";
    const to = location.hash.slice(1);
    if (window.khkChuyen) window.khkChuyen.trang(route, from, to); else route();
  });
  // Bấm lại mục đang mở (hash không đổi nên không có hashchange): về lại màn nhập của trang đó.
  nav.addEventListener("click", (e) => { const a = e.target.closest("a"); if (a && a.getAttribute("href") === (location.hash || "#")) { e.preventDefault(); route(); window.scrollTo(0, 0); } });
  route();
  new ResizeObserver(postHeight).observe(document.body);
}

function showAuth(msg) {
  $("auth").hidden = false; $("panel").hidden = true; $("home").hidden = true; $("nav").hidden = true;
  $("foot").hidden = true; // K-07: chân trang có link "Về KHK", chưa mở khóa thì bấm không đi đâu
  if (msg) $("auth-msg").textContent = msg;
  setTimeout(() => $("auth-token").focus(), 50);
}

// Mật mã: thử ngay với máy chủ, đúng mới lưu. Gõ đủ 6 chữ số thì tự mở.
function setupPin() {
  const form = $("auth-form"), input = $("auth-token"), msg = $("auth-msg");
  let busy = false;
  // Sáu viên ngọc sáng dần theo số chữ đã gõ (ô nhập nằm trong suốt phía trên).
  const orbs = [...form.querySelectorAll(".pin-orbs i")];
  const paint = () => orbs.forEach((o, i) => o.classList.toggle("on", i < input.value.length));
  const tryPin = async () => {
    const pin = input.value.trim();
    if (!pin || busy) return;
    busy = true; msg.textContent = "Đang mở…";
    let res;
    try { res = await fetch("api/mon", { headers: { Accept: "application/json", Authorization: `Bearer ${pin}` } }); } catch { res = null; }
    busy = false;
    if (res && res.ok) {
      store.set(TOKEN_KEY, pin);
      busy = true; // đã mở: không thử lại trong lúc chạy màn mở kho
      let list = null;
      try { list = await res.json(); } catch { /* không đọc được thì tải lại trang như cũ */ }
      // Lần mở đầu: mở kho rồi dựng trang chủ ngay tại chỗ. Trang đã chạy rồi mới hỏi lại mật mã (mã đổi giữa chừng),
      // hoặc thiếu chuyen-canh.js: giữ cách cũ, vòng sáng mở khóa rồi tải lại trang.
      if (!MON.length && list && list.ok && window.khkChuyen) {
        input.blur();
        window.khkChuyen.moKho(form.querySelector(".emblem"), () => {
          $("auth").hidden = true; $("nav").hidden = false; msg.textContent = "";
          todayLine();
          startApp(list.mon);
        });
        return;
      }
      form.classList.add("opened");
      if (window.khkFx) window.khkFx.burst(form.querySelector(".emblem"), 70);
      setTimeout(() => location.reload(), 650); // đủ lâu để thấy vòng sáng mở khóa
      return;
    }
    if (!res || res.status >= 500) {
      // Mật mã chưa được kiểm tra: giữ nguyên các số đã gõ để thử lại.
      msg.textContent = res ? "Máy chủ đang lỗi. Thử lại sau ít phút." : "Không kết nối được máy chủ. Kiểm tra mạng rồi thử lại.";
      input.focus();
      return;
    }
    let code = "";
    try { code = ((await res.json()).error || {}).message || ""; } catch { /* bỏ qua */ }
    msg.textContent = res.status === 429 && code ? `${cap(code)}.` : "Sai mật mã.";
    input.value = ""; paint();
    form.classList.remove("shake"); void form.offsetWidth; form.classList.add("shake");
    input.focus();
  };
  form.addEventListener("submit", (e) => { e.preventDefault(); tryPin(); });
  input.addEventListener("input", () => { paint(); if (/^\d{6}$/.test(input.value)) tryPin(); });
}

function setNav(key) {
  for (const a of $("nav").children) a.classList.toggle("on", a.dataset.key === key);
  // Màn hẹp (menu vuốt ngang): kéo mục đang mở vào giữa. Màn rộng menu xuống hàng, không cuộn nên không động tới.
  // Đo theo khung menu chứ không theo offsetLeft (offsetLeft tính từ đầu trang, lệch bằng lề hai bên của menu).
  const nav = $("nav"), on = nav.querySelector(".on");
  if (on && nav.scrollWidth > nav.clientWidth) {
    const nr = nav.getBoundingClientRect(), or = on.getBoundingClientRect();
    nav.scrollLeft = Math.max(0, nav.scrollLeft + (or.left - nr.left) - (nav.clientWidth - or.width) / 2);
  }
}

function showHome() {
  current = null;
  $("home").hidden = false; $("panel").hidden = true;
  setNav("");
  showGuide(!store.get(GUIDE_KEY));
  api("api/hom-nay").then((r) => {
    if (!r.ok) return;
    const el = $("home-today");
    el.textContent = `${r.slot.date.split("-").reverse().slice(0, 2).join("/")} · ${yearName(r)} · ${r.solar_term.current.vi} · giờ ${r.slot.branch_vi}`;
    el.title = yearTitle(r);
  }).catch(() => {});
}

// Hướng dẫn: lần đầu mở sẵn; bấm "Đã hiểu" thì lần sau ẩn, nút "Cách dùng" mở lại.
const GUIDE_KEY = "khk.guide.seen";
function showGuide(on) {
  $("guide").hidden = !on;
  $("guide-show").parentElement.hidden = on;
}
$("guide-ok").addEventListener("click", () => { store.set(GUIDE_KEY, "1"); showGuide(false); $("guide-show").focus(); });
$("guide-show").addEventListener("click", () => { showGuide(true); $("guide").scrollIntoView({ behavior: "smooth", block: "nearest" }); $("guide-ok").focus({ preventScroll: true }); });

function route() {
  const key = location.hash.slice(1) || qs.get("mon") || (EMBED ? MON[0].key : "");
  $("panel").dataset.view = key;
  // U-08: tiêu đề tab theo trang đang mở (lịch sử, dấu trang, trình đọc màn hình phân biệt được các trang).
  queueMicrotask(() => {
    const t = key ? ($("mon-title").textContent || "").trim() : "";
    document.title = t ? `${t} · Khảo Huyền Kinh` : "Khảo Huyền Kinh";
  });
  $("form").hidden = false;
  $("home").hidden = true; $("panel").hidden = false;
  palaceClose(); tourEnd();
  // Bỏ kết quả và trạng thái chờ của trang cũ, kể cả khi về trang chủ.
  $("result").replaceChildren();
  const known = ["", "la-so", "chon-ngay", "lich-van-nien", "van-khan", "phong-thuy", "tu-dien", "cong-cu", "ve-khk"].includes(key);
  setHelp(known ? key : null, known ? null : (MON.find((m) => m.key === key) || MON[0] || {}).key);
  if (key === "") return showHome();
  if (key === "la-so") return showLaSo();
  if (key === "cong-cu") return showCongCu();
  if (key === "chon-ngay") return showChonNgay();
  if (key === "lich-van-nien") return showLich();
  if (key === "van-khan") return showVanKhan();
  if (key === "phong-thuy") return showPhongThuy();
  if (key === "tu-dien") return showTuDien();
  if (key === "ve-khk") return showVeKhk();
  const mon = MON.find((m) => m.key === key) || MON[0];
  current = mon;
  setNav("cong-cu");
  // C-02: ô trang chủ gọi trang này là "Hỏi một việc"; tiêu đề giữ tên đó để người mới nhận ra.
  $("mon-title").textContent = mon.key === "mai-hoa" ? "Hỏi một việc (Mai Hoa)" : mon.ten;
  // Trang có thẻ hướng dẫn riêng (Mai Hoa, mở từ ô "Hỏi một việc" ở trang chủ) thì mô tả bằng lời thường.
  const plain = HELP[mon.key] && glossFind(mon.ten);
  $("mon-desc").textContent = plain ? plain.plain : mon.mo_ta;
  $("mon-glyph").textContent = GLYPH[mon.key] || "";
  buildForm(mon);
}

// Công cụ khác: các môn chuyên sâu, mỗi môn một dòng giải thích bằng lời thường.
function showCongCu() {
  current = null;
  setNav("cong-cu");
  $("mon-title").textContent = "Công cụ khác";
  $("mon-desc").textContent = "Các công cụ chuyên sâu cho người đã quen. Người mới nên dùng Xem lá số, Chọn ngày hoặc Lịch.";
  $("mon-glyph").textContent = "術";
  const form = $("form");
  form.classList.remove("done");
  form.replaceChildren(); form.hidden = true;
  form.onsubmit = (e) => e.preventDefault(); form.oninput = null; form.onchange = null;
  const plain = (m) => { const e = glossFind(m.ten); return e ? e.plain : m.mo_ta; };
  $("result").replaceChildren(h("nav", { class: "tiles tools", "aria-label": "Công cụ khác" }, MON.map((m) =>
    h("a", { class: "tile", href: `#${m.key}` }, h("span", { class: "glyph", "aria-hidden": "true" }, (GLYPH[m.key] || "術").slice(0, 1)),
      h("span", { class: "tile-txt" }, h("strong", { class: "serif" }, m.ten), h("small", { class: "tile-sub" }, plain(m)))))));
}

function buildForm(mon) {
  const form = $("form");
  form.replaceChildren();
  const fields = FORMS[mon.key] || [];
  for (const f of fields.filter((x) => !x.adv)) form.append(field(f));
  form.append(
    h("details", { class: "adv" }, h("summary", {}, "⚙ Tùy chọn"),
      h("div", { class: "adv-grid" }, fields.filter((x) => x.adv).map(field)),
      BEGINNER.has(mon.key) ? null : h("label", { class: "row" }, h("span", {}, "Thêm trường JSON"),
        h("textarea", { name: "__extra", rows: 3, placeholder: '{"birth_time_uncertainty_minutes": 30}' }),
        h("small", { class: "hint" }, "Ghi đè lên form. Tên trường xem trong SKILL.md của từng môn."))),
    h("div", { class: "actions" },
      h("button", { type: "submit" }, "Tính"),
      h("button", { type: "button", class: "ghost", onclick: () => fillExample(mon) }, "Điền ví dụ")),
  );
  form.classList.remove("done");
  form.oninput = null; form.onchange = null; // bỏ phần theo dõi của trang Xem lá số, nếu vừa từ đó sang
  form.onsubmit = (e) => { e.preventDefault(); submit(mon); };
  watchLateZi(form);
  if (mon.key === "trach-nhat") loadActions(form);
}

// Câu "sinh 23 giờ" chỉ hiện khi giờ sinh rơi vào 23:00–23:59 (lúc đó engine bắt buộc phải chọn).
function isLateZi(v) { return /(^|\s|T)23:\d\d/.test(v || ""); }
function watchLateZi(form) {
  const late = form.querySelector('[name="late_zi_rule"]');
  if (!late) return;
  const row = late.closest("label");
  const src = form.querySelector('[name="birth_time"]');
  const sync = () => { const on = isLateZi(src && src.value); row.hidden = !on; late.required = on; if (!on) late.value = ""; };
  if (src) src.addEventListener("input", sync);
  sync();
}

function field(f) {
  const id = `f-${f.name}`;
  const value = typeof f.value === "function" ? f.value() : f.value;
  let input;
  if (f.type === "date" || f.type === "datetime") {
    // Ô ngày dùng chung; nhãn không bọc ô (một nhãn chỉ gắn được một ô nhập).
    return h("div", { class: "row" }, h("span", { class: "lbl" }, f.label),
      dateBox({ name: f.name, time: f.type === "datetime", required: f.required, label: f.label, value }),
      f.hint ? h("small", { class: "hint" }, f.hint) : null);
  }
  if (f.type === "select") input = h("select", { id, name: f.name }, f.options.map(([v, t]) => h("option", { value: v }, t)));
  else if (f.type === "textarea") input = h("textarea", { id, name: f.name, rows: 4, placeholder: f.placeholder });
  else if (f.type === "checkbox") input = h("input", { id, name: f.name, type: "checkbox" });
  else input = h("input", { id, name: f.name, type: f.type || "text", placeholder: f.placeholder, step: f.step, required: f.required });
  if (value !== undefined && f.type !== "checkbox") input.value = value;
  if (f.year) limitYear(input);
  if (f.utc) limitUtc(input);
  return h("label", { class: f.type === "checkbox" ? "row check" : "row", for: id },
    h("span", {}, f.label), input, f.hint ? h("small", { class: "hint" }, f.hint) : null);
}

async function loadActions(form) {
  const sel = form.querySelector('[name="action"]');
  const r = await api("api/trach-nhat/actions");
  if (!r.ok || !sel?.isConnected || $("panel").dataset.view !== "trach-nhat") return;
  sel.replaceChildren(...Object.entries(r.actions).map(([han, vi]) => h("option", { value: han }, `${vi} ${han}`)));
  sel.value = "嫁娶";
}

function fillExample(mon) {
  const form = $("form");
  for (const [k, v] of Object.entries(mon.vi_du)) {
    const el = form.querySelector(`[name="${k}"]`);
    if (!el) continue;
    if (el.type === "checkbox") el.checked = !!v;
    else if (el.khkSet) el.khkSet(v);
    else { el.value = Array.isArray(v) ? v.join(",") : v; el.dispatchEvent(new Event("input")); } // ô Năm xem kiểm lại giới hạn
  }
}

function collect(mon) {
  const form = $("form");
  const out = {};
  for (const f of FORMS[mon.key] || []) {
    const el = form.querySelector(`[name="${f.name}"]`);
    if (f.type === "checkbox") { if (el.checked) out[f.name] = true; continue; }
    const v = el.value.trim();
    if (v === "") continue;
    out[f.name] = f.type === "number" ? Number(v) : v;
  }
  // chuyển đổi riêng từng môn
  if (out.lines) out.lines = out.lines.split(/[\s,]+/).filter(Boolean).map((x) => (/^\d$/.test(x) ? Number(x) : x));
  if (out.numbers) out.numbers = out.numbers.split(/[\s,]+/).filter(Boolean).map(Number);
  if (out.people_year) { out.people = out.people_year.split(/[\s,]+/).filter(Boolean).map((gz, i) => ({ name: `Người ${i + 1}`, year_ganzhi: gz })); delete out.people_year; }
  if (out.journal) {
    out.journal = out.journal.split("\n").map((l) => l.trim()).filter(Boolean).map((l) => {
      const [d, ...rest] = l.split("|");
      return { date: d.trim(), text: rest.join("|").trim() };
    });
  }
  if (mon.key === "tam-thuc") { if (out.system === "taiyi") delete out.time; else delete out.year; }
  const extra = (form.querySelector('[name="__extra"]')?.value || "").trim();
  if (extra) Object.assign(out, JSON.parse(extra));
  return out;
}

async function submit(mon) {
  const box = $("result");
  let body;
  try { body = collect(mon); } catch (e) { return showError(box, { error: { code: "JSON_INVALID", message: "Ô nâng cao không phải JSON hợp lệ" } }); }
  const pending = loading();
  box.replaceChildren(pending);
  const fmt = TEXT_FORMAT[mon.key];
  const r = await api(`api/${mon.key}`, body, fmt);
  if (!pending.isConnected) return;
  box.replaceChildren();
  if (!r.ok) return showError(box, r);
  collapseForm();
  setHelpResult(mon.key === "tam-thuc" && body.system === "qimen" ? "ky-mon" : mon.key); // Thái Ất, Thất Chính chưa có hướng dẫn đọc
  if (WITH_TEXT[mon.key]) {
    const hexes = renderHexes(mon.key, r);
    box.append(hexes);
    const t = await api(`api/${mon.key}`, body, WITH_TEXT[mon.key]);
    if (!hexes.isConnected) return;
    // Mai Hoa: phần tóm tắt ở trên đã đủ cho người mới, bản chữ đầy đủ gấp lại. Lục Hào: bảng 6 hào là kết quả chính.
    if (t.ok) box.append(mon.key === "mai-hoa" ? h("details", { class: "raw" }, h("summary", {}, "Bản chữ đầy đủ"), h("pre", { class: "text" }, t.text)) : h("pre", { class: "text" }, t.text));
    box.append(warnings(r), BEGINNER.has(mon.key) ? "" : rawJson(r, false));
    if (mon.key === "mai-hoa") box.append(xuatMdBar("mai-hoa", body));
  } else if (fmt) {
    box.append(fmt === "md" ? renderMd(r.text) : h("pre", { class: "text" }, r.text));
    const rawButton = h("button", { class: "ghost", onclick: async () => {
      rawButton.disabled = true;
      const raw = await api(`api/${mon.key}`, body);
      if (rawButton.isConnected) rawButton.replaceWith(rawJson(raw, true));
    } }, "Xem JSON đầy đủ");
    box.append(rawButton);
  } else {
    const view = (RENDER[mon.key] || (() => null))(r, body);
    if (view) box.append(view);
    box.append(warnings(r), rawJson(r, !view));
  }
  postHeight();
}

// Tính xong thì thu form lại thành một dòng tóm tắt, bấm "Sửa" để mở lại: đỡ chữ, kết quả lên ngay đầu.
function collapseForm(custom) {
  const form = $("form");
  const chips = (custom || []).map((t) => h("span", { class: "chip" }, t));
  if (!custom) for (const el of form.querySelectorAll("label.row input, label.row select, label.row textarea")) {
    if (el.closest("details") || el.closest("[hidden]")) continue;
    const label = el.closest("label").querySelector("span").textContent;
    let v = "";
    if (el.type === "checkbox") v = el.checked ? "có" : "";
    else if (el.tagName === "SELECT") v = el.value ? el.selectedOptions[0].textContent : "";
    else v = el.value.trim().split("\n")[0];
    if (v) chips.push(h("span", { class: "chip", title: label }, v));
  }
  const old = form.querySelector(".recap");
  if (old) old.remove();
  const edit = h("button", { type: "button", class: "ghost small" }, "Sửa");
  edit.addEventListener("click", () => { form.classList.remove("done"); const first = form.querySelector("input, select, textarea"); if (first) first.focus(); });
  form.prepend(h("div", { class: "recap" }, h("div", { class: "chips" }, chips), edit));
  form.classList.add("done");
}

// C-03: lỗi do máy chủ trả có thể kèm tên trường máy (start_date, YYYY-MM-DD, action…). Giao diện đổi sang lời thường;
// câu gốc vẫn ở title của thẻ để tra.
const FRIENDLY = {
  DATE_RANGE_REQUIRED: "chọn ngày bắt đầu và ngày kết thúc",
  DATE_RANGE_INVALID: "khoảng ngày chưa đúng: ngày kết thúc phải sau ngày bắt đầu và không quá 400 ngày",
  DATE_INVALID: "ngày chưa đúng, chọn lại ngày, tháng, năm",
  BIRTH_DATE_REQUIRED: "thiếu ngày sinh dương lịch của một người",
  PERSON_INVALID: "thông tin một người chưa đủ, kiểm lại tên, ngày sinh, vai",
  YEAR_INVALID: "năm sinh âm lịch chưa đúng, gõ đủ 4 số",
  ACTION_UNKNOWN: "chưa chọn việc cần xem",
  INPUT_NOT_OBJECT: "dữ liệu nhập chưa đúng, kiểm lại các ô rồi thử lại",
  JSON_INVALID: "dữ liệu nhập chưa đúng, kiểm lại các ô rồi thử lại",
};
const TECH = /[a-z]+_[a-z_]+|YYYY|JSON|--[a-z]|\baction\b|\byear\b/;
function friendly(e) {
  const m = e.message || "";
  if (!TECH.test(m)) return m;
  return FRIENDLY[e.code] || "dữ liệu nhập chưa đúng, kiểm lại các ô rồi thử lại";
}

function showError(box, r) {
  const e = r.error || {};
  // K-10: mã lỗi máy (INVALID_INPUT…) không in ra cho người đọc; vẫn để ở title của thẻ và trong JSON.
  const msg = friendly(e);
  box.replaceChildren(h("div", { class: "card err", title: [e.code, msg !== e.message ? e.message : ""].filter(Boolean).join(": ") || null },
    h("strong", {}, "Chưa tính được"), h("p", {}, cap(msg || "Lỗi không rõ")),
    (r.ask_user || []).length ? h("ul", {}, r.ask_user.map((q) => h("li", {}, q))) : null));
}

function warnings(r) {
  const w = r.warnings || [];
  if (!w.length) return ""; // chuỗi rỗng: append()/replaceChildren() in null thành chữ "null"
  return h("details", { class: "warn" }, h("summary", {}, `Ghi chú nguồn (${w.length})`),
    h("ul", {}, w.map((x) => { const [text, code] = warnText(x); return h("li", code ? { title: code } : {}, text); })));
}

// Ghi chú của engine có dạng "[Môn] MA_MAY: câu giải thích". Trên web chỉ in câu giải thích (viết hoa chữ đầu,
// giữ tên môn nếu có); mã máy để ở title và vẫn còn nguyên trong JSON.
function warnText(x) {
  if (typeof x !== "string") return [JSON.stringify(x), ""];
  const m = /^(\[[^\]]+\] )?([A-Z][A-Z0-9_]+): (.+)$/s.exec(x);
  if (!m) return [x, ""];
  const body = m[3].charAt(0).toUpperCase() + m[3].slice(1);
  return [m[1] ? `${m[1].slice(1, -2)}: ${body}` : body, m[2]];
}

function rawJson(r, open) {
  return h("details", { class: "raw", open }, h("summary", {}, "Dữ liệu JSON"), h("pre", {}, JSON.stringify(r, null, 2)));
}

// ---------- hiển thị riêng từng môn ----------
const RENDER = {
  "tu-vi": renderTuVi,
  "bat-tu": renderBatTu,
  "lich": renderLich,
  "tam-thuc": (r) => (r.system === "qimen" ? renderQimen(r) : summary(r.summary_vi)),
  "trach-nhat": renderTrachNhat,
};

function summary(text) { return text ? h("p", { class: "card summary" }, text) : null; }

function hexView(name, sub, bits, moving) {
  return h("div", { class: "hex" },
    h("div", { class: "lines", "aria-hidden": "true" }, bits.map((b, i) =>
      h("div", { class: "line" + (b ? "" : " yin") + ((moving || []).includes(i + 1) ? " moving" : "") }))),
    h("div", { class: "name" }, name), h("small", {}, sub));
}

function renderHexes(key, r) {
  const wrap = h("div", { class: "hexes card" });
  if (key === "mai-hoa") {
    wrap.append(hexView(r.main.name, r.main.name_vi, r.main.bits, [r.moving_line]),
      h("span", { class: "hex-arrow", "aria-hidden": "true" }, "→"),
      hexView(r.changed.name, r.changed.name_vi, r.changed.bits));
    const rel = r.relations || {};
    const row = (label, gloss, ...body) => [h("dt", gloss ? { "data-gloss": gloss } : {}, label), h("dd", {}, body)];
    return h("div", { class: "mh" }, wrap, h("dl", { class: "card mh-sum" },
      row("Quẻ chủ", "Quẻ chủ", r.main.name_vi),
      row("Quẻ biến", "Quẻ biến", r.changed.name_vi),
      row("Thể (người hỏi)", "Thể", `${r.body.vi}, hành ${r.body.element_vi}`),
      row("Dụng (việc hỏi)", "Dụng", `${r.use.vi}, hành ${r.use.element_vi}`),
      rel.use ? row("Thể và Dụng", null, `Dụng ${rel.use.relation_vi}`) : [],
      row("Vạch động", "Hào động", `vạch thứ ${r.moving_line}, đếm từ dưới lên`),
      row("Quẻ hỗ", "Quẻ hỗ", h("span", { class: "han" }, r.mutual.name))));
  }
  wrap.append(hexView(r.main.name, r.main.name_vi, r.main.bits, r.moving_lines));
  if (r.changed) wrap.append(h("span", { class: "hex-arrow", "aria-hidden": "true" }, "→"), hexView(r.changed.name, r.changed.name_vi, r.changed.bits));
  const t = r.time || {};
  return h("div", {}, wrap, summary(`Cung ${r.main.palace_vi}, ${r.main.stage_vi}. Nguyệt kiến ${t.month_ganzhi || ""}, nhật thần ${t.day_ganzhi || ""}, tuần không ${(t.xunkong_vi || []).join(" ")}.`));
}

function renderTuVi(r) {
  const c = r.chart, hz = r.horoscope || {};
  const byBranch = Object.fromEntries(c.palaces.map((p) => [p.branch, p]));
  const sihua = Object.fromEntries((c.year_sihua || []).map((s) => [s.star_han, s.type.replace("Hóa ", "")]));
  const luuItems = (hz.luu_nien_sihua && hz.luu_nien_sihua.items) || [];
  const luuBy = Object.fromEntries(luuItems.map((s) => [s.star_han, s.type.replace("Hóa ", "")]));
  // Tứ hóa sinh niên tô nền; tứ hóa lưu niên (theo can năm xem) viền đứt.
  const hoa = (han) => [sihua[han] ? h("i", { class: `hoa hoa-${sihua[han]}` }, sihua[han]) : null,
    luuBy[han] ? h("i", { class: `hoa luu hoa-${luuBy[han]}`, title: `Lưu niên Hóa ${luuBy[han]}` }, luuBy[han]) : null];
  // Sao theo sách Việt mang dấu ᵛ; tên sao là chữ đầu tiên của ô để chú giải tra được.
  const minorRow = (cls, list) => (list.length ? h("div", { class: cls }, list.map((s) =>
    h("span", { class: s.tier === "SACH_VIET" ? "vn" : null, title: s.note || null }, s.vi, s.tier === "SACH_VIET" ? h("sup", { "aria-label": "theo sách Việt" }, "v") : null))) : null);
  const layout = [["巳", "午", "未", "申"], ["辰", null, null, "酉"], ["卯", null, null, "戌"], ["寅", "丑", "子", "亥"]];
  const grid = h("div", { class: "tuvi" });
  layout.forEach((row, ri) => row.forEach((b, ci) => {
    if (b === null) {
      if (ri === 1 && ci === 1) {
        grid.append(h("div", { class: "center" },
          h("strong", {}, `${r.calendar.lunar.day}/${r.calendar.lunar.month}${r.calendar.lunar.is_leap_month ? " nhuận" : ""} ${r.calendar.lunar.year_can_chi_vi}, giờ ${r.calendar.hour_branch_vi}`),
          h("div", {}, `Mệnh ${c.menh.branch_vi} · Thân cư ${c.than.palace_vi} · ${c.cuc.name_vi}`),
          h("div", { class: "sihua" }, (c.year_sihua || []).map((s) => h("span", {}, s.star_vi, h("i", { class: `hoa hoa-${s.type.replace("Hóa ", "")}` }, s.type.replace("Hóa ", ""))))),
          c.menh_chu ? h("div", { class: "chu" }, `Mệnh chủ ${c.menh_chu.vi} · Thân chủ ${c.than_chu.vi}`) : null,
          hz.query_lunar_year ? h("div", { class: "hz" }, `Năm ${hz.query_lunar_year} · ${hz.nominal_age_tuoi_mu} tuổi${hz.dai_han && hz.dai_han.palace_vi ? ` · đại hạn ${hz.dai_han.palace_vi}` : ""}${hz.tieu_han ? ` · tiểu hạn ${hz.tieu_han.palace_vi}` : ""}`) : null,
          luuItems.length ? h("div", { class: "sihua luu-line", "aria-label": "Tứ hóa lưu niên" }, luuItems.map((s) =>
            h("span", {}, s.star_vi, h("i", { class: `hoa luu hoa-${s.type.replace("Hóa ", "")}` }, s.type.replace("Hóa ", ""))))) : null));
      }
      return;
    }
    const p = byBranch[b];
    if (!p) { grid.append(h("div", { class: "cung" })); return; }
    const marks = [];
    if (hz.dai_han && hz.dai_han.palace === b) marks.push("ĐH");
    if (hz.tieu_han && hz.tieu_han.branch === b) marks.push("TH");
    if (hz.luu_nien && hz.luu_nien.thai_tue === b) marks.push("TT");
    grid.append(h("div", { class: "cung" + (p.name_vi === "Mệnh" ? " menh" : ""), "data-cung": p.name_vi, "data-chi": String("子丑寅卯辰巳午未申酉戌亥".indexOf(b)) },
      h("div", { class: "cung-head" }, h("b", {}, p.name_vi, p.is_than ? " · Thân" : ""),
        h("span", {}, p.can_chi_vi, p.tuan ? h("em", { class: "tk" }, "Tuần") : null, p.triet ? h("em", { class: "tk" }, "Triệt") : null)),
      h("ul", { class: "main" }, p.main_stars.map((s) => h("li", {}, s.vi, s.brightness ? h("small", {}, ` ${s.brightness.vi}`) : null, hoa(s.han)))),
      h("div", { class: "aux" }, p.aux_stars.map((s) => h("span", { class: s.profile ? "var" : null, title: s.vi }, s.vi.replace(/\s*\(.*\)$/, ""), s.profile ? h("sup", { "aria-label": "dị bản" }, "°") : null, hoa(s.han)))),
      minorRow("minor", (p.minor_stars || []).filter((s) => s.group === "tap_dieu")),
      minorRow("rings", (p.minor_stars || []).filter((s) => s.group !== "tap_dieu")),
      h("div", { class: "cung-foot" }, h("span", {}, p.trang_sinh || ""), h("span", {}, p.dai_han ? `${p.dai_han.age_start}–${p.dai_han.age_end}` : ""), marks.length ? h("b", { class: "mk" }, marks.join(" ")) : null)));
  }));
  // Gọn: chính tinh và phụ tinh chính. Đủ sao: thêm tạp diệu, vòng Bác Sĩ, Mệnh chủ, Thân chủ.
  // Đọc từng ô: thay lưới bằng 12 ô xếp dọc, mỗi ô có lời giải nghĩa (huong-dan.js).
  const ctx = palaceCtx(r);
  const list = palaceList(ctx);
  const hasMinor = c.palaces.some((p) => (p.minor_stars || []).length);
  const setMode = (v) => {
    grid.classList.toggle("full", v === "1");
    grid.hidden = v === "2"; legend.hidden = v === "2"; list.hidden = v !== "2";
    if (v === "2") palaceClose();
    store.set(LASO_FULL_KEY, v);
  };
  let start = store.get(LASO_FULL_KEY) || "0";
  if (start === "1" && !hasMinor) start = "0";
  const opts = [["0", "Gọn"], ...(hasMinor ? [["1", "Đủ sao"]] : []), ["2", "Đọc từng ô"]];
  const mode = h("div", { class: "seg tuvi-mode", role: "radiogroup", "aria-label": "Cách xem lá số" }, opts.map(([v, t]) =>
    h("label", {}, h("input", { type: "radio", name: "tuvi-mode", value: v, checked: v === start }), h("span", {}, t))));
  mode.addEventListener("change", (e) => setMode(e.target.value));
  palaceWire(grid, ctx);
  const wrap = h("div", { class: "tuvi-wrap" });
  const tourBtn = h("button", { type: "button", class: "small", onclick: () => {
    if (!grid.hidden) return tuviTour(wrap, tourBtn);
    mode.querySelector('input[value="0"]').click(); // phần chỉ từng bước cần lưới lá số
    requestAnimationFrame(() => tuviTour(wrap, tourBtn));
  } }, "Chỉ từng bước trên lá số");
  // Đọc theo thứ tự sách dặn: Mệnh Thân, các ô chiếu, Phúc Đức, vận 10 năm, năm đang xem (huong-dan.js).
  const docBtn = h("button", { type: "button", class: "small", onclick: () => {
    if (!grid.hidden) return tuviDoc(wrap, docBtn, ctx);
    mode.querySelector('input[value="0"]').click();
    requestAnimationFrame(() => tuviDoc(wrap, docBtn, ctx));
  } }, "Đọc theo thứ tự sách dặn");
  const help = h("div", { class: "help-pair" },
    helpCard("tuvi", HELP_TAB.tuvi, h("div", { class: "help-actions" }, tourBtn,
      h("small", { class: "hint" }, "Muốn đọc lần lượt từng ô bằng chữ, chọn Đọc từng ô ở dưới."))),
    helpCard("tuvi-doc", HELP_DOC.tuvi, h("div", {}, h("div", { class: "help-actions" }, docBtn), docSaiCard())));
  const legend = h("p", { class: "legend" },
    h("span", {}, "ĐH đại hạn · TH tiểu hạn · TT Thái Tuế"),
    luuItems.length ? h("span", { "data-gloss": "Tứ hóa lưu niên" }, "Viền đứt: tứ hóa lưu niên") : null,
    h("span", { class: "pick-note" }, "Chạm một ô để đọc giải thích và xem tam phương tứ chính"),
    c.palaces.some((p) => p.aux_stars.some((s) => s.profile)) ? h("span", { class: "var-note" }, "° dị bản") : null,
    c.palaces.some((p) => (p.minor_stars || []).some((s) => s.tier === "SACH_VIET")) ? h("span", { class: "vn-note" }, "ᵛ sách Việt") : null);
  wrap.append(help, mode, grid, legend, list);
  setMode(start);
  return wrap;
}

// Bát Trạch: lưới 3×3 theo Lạc thư, Nam ở trên (戴九履一), giữa là cung mệnh.
const BT_LAYOUT = ["巽", "離", "坤", "震", null, "兌", "艮", "坎", "乾"];
function renderBatTrach(r) {
  const grid = (m, dirs) => {
    const by = Object.fromEntries(dirs.map((d) => [d.gua, d]));
    return h("div", { class: "qimen bt-grid", role: "list", "aria-label": "Tám hướng" }, BT_LAYOUT.map((g) => {
      if (!g) return h("div", { class: "cung bt-center", role: "listitem" }, h("strong", { class: "serif" }, `Cung ${m.vi}`),
        h("span", { "data-gloss": "Đông tứ mệnh" }, m.group_vi), h("small", {}, `${m.ganzhi_vi} · ${m.yuan.vi}`));
      const d = by[g], st = d.star;
      return h("div", { class: `cung bt-${st.group}`, role: "listitem" },
        h("span", { class: "bt-dir" }, d.direction_vi), h("span", { class: "bt-gua" }, d.gua_vi),
        h("b", { class: "bt-star", title: `${st.han} · ${st.nine_vi}`, "data-gloss": st.han === "天乙" ? "Thiên Ất (Bát Trạch)" : st.vi }, st.vi), h("small", {}, st.nine_vi));
    }));
  };
  const alt = r.alt ? h("div", {}, h("h3", { class: "sub" }, `Nếu tính năm theo Lập Xuân (${r.alt.menh.ganzhi_vi})`), grid(r.alt.menh, r.alt.directions)) : null;
  return h("div", { class: "bt" }, grid(r.menh, r.directions),
    h("p", { class: "legend" }, h("span", { class: "bt-key cat" }, "Sao tốt"), h("span", { class: "bt-key hung" }, "Sao xấu"), h("span", { class: "bt-key ban_cung" }, "Bản cung")),
    h("p", { class: "hint", "data-gloss-scan": "" }, "Theo sách Dương Trạch Thập Thư: hướng có sao tốt thì đặt cửa, chỗ ở; hướng có sao xấu thì đặt chỗ phụ. Vợ chồng khác cung thì sách lấy cung người chồng."),
    alt, warnings(r));
}

const CAN_VI = { 甲: "Giáp", 乙: "Ất", 丙: "Bính", 丁: "Đinh", 戊: "Mậu", 己: "Kỷ", 庚: "Canh", 辛: "Tân", 壬: "Nhâm", 癸: "Quý" };
// "丙午" thành "Bính Ngọ": người mới đọc được, chữ Hán vẫn giữ bên cạnh.
function ganzhiVi(gz) { return [...String(gz || "")].map((c) => CAN_VI[c] || CHI_VI[c] || c).join(" "); }

// Thẻ Bát Tự của Xem lá số lúc đầu còn ẩn (chưa đo được bề rộng) nên gọi lại khi mở thẻ.
function dayunCenter(row) {
  const now = row && row.querySelector(".now");
  if (now && row.clientWidth) row.scrollLeft = Math.max(0, now.offsetLeft - row.offsetLeft - (row.clientWidth - now.offsetWidth) / 2);
}

// Hai thẻ hướng dẫn của Bát Tự: Cách đọc (trên bảng có gì) và Đọc theo thứ tự (chỉ từng cột, huong-dan.js).
function batTuHelp() {
  const btn = h("button", { type: "button", class: "small", onclick: () => battuDoc(btn.closest(".help-pair").parentElement, btn) }, "Chỉ từng cột theo thứ tự");
  return h("div", { class: "help-pair" }, helpCard("battu", HELP_TAB.battu),
    helpCard("battu-doc", HELP_DOC.battu, h("div", {}, h("div", { class: "help-actions" }, btn), docQuotes(DOC_Q.battu))));
}

function renderBatTu(r) {
  const cols = [["year", "Trụ năm"], ["month", "Trụ tháng"], ["day", "Trụ ngày"], ["hour", "Trụ giờ"]];
  const P = r.pillars;
  const dy = r.dayun || {};
  const ln = r.liunian || {};
  const pillars = h("div", { class: "pillars" }, cols.map(([k, label]) => {
    const p = P[k];
    return h("div", { class: "pillar" + (k === "day" ? " day" : "") },
      h("span", { class: "lbl" }, label),
      h("span", { class: "god" }, k === "day" ? "Nhật chủ" : p.stem_ten_god ? p.stem_ten_god.vi : ""),
      h("span", { class: `big el-${p.stem_element}` }, p.stem), h("span", { class: "el" }, p.stem_element),
      h("span", { class: `big el-${p.branch_element}` }, p.branch), h("span", { class: "el" }, p.branch_element),
      h("span", { class: "vi" }, p.vi),
      p.nap_am ? h("span", { class: "na", title: p.nap_am.note || null }, p.nap_am.vi) : null,
      p.truong_sinh ? h("span", { class: "ts" }, h("span", { "data-gloss": "Trường Sinh (Bát Tự)" }, p.truong_sinh.vi),
        p.void_by_day ? h("em", { class: "tk", "data-gloss": "Tuần không (Bát Tự)" }, "Không") : null) : null,
      h("div", { class: "hidden" }, p.hidden_stems.map((s) => h("span", { class: s.main_qi ? "main-qi" : null, title: s.main_qi ? "bản khí" : null },
        h("b", { class: `glyph el-${s.element}` }, s.stem), h("small", {}, s.ten_god ? s.ten_god.vi : "")))));
  }));
  const dayun = h("div", { class: "dayun" }, (dy.pillars || []).map((p) =>
    h("div", { class: "step" + (p.ganzhi === ln.dayun_in_effect_mid_year ? " now" : "") },
      h("b", {}, p.ganzhi), h("div", {}, p.vi), h("small", {}, `${Math.floor(p.start_age_years)} tuổi · ${p.stem_ten_god ? p.stem_ten_god.vi : ""}`),
      p.truong_sinh ? h("small", { class: "ts", "data-gloss": "Trường Sinh (Bát Tự)" }, p.truong_sinh.vi) : null)));
  // Hàng đại vận cuộn ngang: đưa sẵn vận đang đi vào giữa (chỉ cuộn trong hàng, không cuộn trang).
  requestAnimationFrame(() => dayunCenter(dayun));
  // Hợp xung hình hại và thần sát: mỗi mục một nhãn, chạm tên để xem nghĩa.
  const PV = { year: "năm", month: "tháng", day: "ngày", hour: "giờ", liunian: "năm xem", dayun: "đại vận" };
  const REL = { can_hop: ["hop", "Can hợp"], luc_hop: ["hop", "Lục hợp"], tam_hop: ["hop", "Tam hợp"], luc_xung: ["xung", "Lục xung"],
    tam_hinh: ["hinh", "Tam hình"], tam_hinh_du: ["hinh", "Tam hình"], tu_hinh: ["hinh", "Tam hình"], luc_hai: ["hai", "Lục hại"] };
  const SAT_GLOSS = { loc: "Lộc (Bát Tự)", hoa_cai: "Hoa Cái (Bát Tự)", kiep_sat: "Kiếp Sát (Bát Tự)", co_than: "Cô Thần (Bát Tự)", qua_tu: "Quả Tú (Bát Tự)",
    nguyet_duc: "Nguyệt Đức (Bát Tự)", thien_duc: "Thiên Đức (Bát Tự)", khong_vong: "Tuần không (Bát Tự)", ham_tri: "Hàm Trì" };
  const relChip = (x) => h("span", { class: `chip rel rel-${REL[x.type][0]}` }, h("b", { "data-gloss": REL[x.type][1] }, x.vi), ` ${x.text_vi}`,
    x.transforms_to ? ` (hóa ${x.transforms_to})` : "", " ", h("i", {}, x.between.map((k) => PV[k]).join(" · ")));
  const satChip = (id, vi, where, title) => h("span", { class: "chip sat", title: title || null }, h("b", { "data-gloss": SAT_GLOSS[id] || vi }, vi), where ? h("i", {}, where) : null);
  const sats = new Map(); // gộp các căn cứ (theo ngày, theo năm) của cùng một sao
  for (const t of r.than_sat || []) {
    if (!t.at.length) continue;
    const e = sats.get(t.id) || { vi: t.vi, at: new Set(), why: [] };
    t.at.forEach((k) => e.at.add(k)); e.why.push(`${t.basis_vi}: ${t.targets_vi.join(", ")}`);
    sats.set(t.id, e);
  }
  const order = ["year", "month", "day", "hour"];
  // Nhận can âm: dị bản, chỉ tham khảo, không tính điểm. Hiện riêng, chỉ khi chi ấy có trong bốn trụ.
  const refs = new Map();
  for (const t of r.than_sat_tham_khao || []) {
    const at = order.filter((k) => t.targets.includes(P[k].branch));
    if (!at.length) continue;
    const e = refs.get(t.id) || { vi: "Nhận can âm", at: new Set(), why: [] };
    at.forEach((k) => e.at.add(k)); e.why.push(`${t.basis_vi}, ${t.position_vi}: ${t.targets_vi.join(", ")}`);
    refs.set(t.id, e);
  }
  const rels = r.relations || [];
  const tk = r.tuan_khong ? r.tuan_khong.day : null;
  const extra = r.relations ? [
    h("div", { class: "divider" }, "Hợp xung"),
    rels.length ? h("div", { class: "chips" }, rels.map(relChip)) : h("p", { class: "hint none" }, "Bốn trụ không có hợp, xung, hình, hại."),
    h("div", { class: "divider" }, "Thần sát"),
    sats.size ? h("div", { class: "chips" }, [...sats].map(([id, e]) => satChip(id, e.vi, order.filter((k) => e.at.has(k)).map((k) => PV[k]).join(" · "), e.why.join("; "))))
      : h("p", { class: "hint none" }, "Không có thần sát nào rơi vào bốn trụ."),
    refs.size ? h("div", { class: "chips ref" }, h("span", { class: "ref-tag" }, "Tham khảo"),
      [...refs].map(([id, e]) => satChip(id, e.vi, order.filter((k) => e.at.has(k)).map((k) => PV[k]).join(" · "), `${e.why.join("; ")}. Dị bản, không tính điểm.`))) : null,
    tk ? h("p", { class: "hint tuan" }, `Trụ ngày thuộc tuần ${tk.tuan_vi}, không vong ở ${tk.void_vi.join(", ")}.`) : null,
  ] : [];
  const lnSat = new Map(); // một sao có thể trúng theo cả can chi năm lẫn ngày: chỉ hiện một lần
  for (const x of ln.than_sat_hits || []) lnSat.set(x.id, { vi: x.vi, why: [...((lnSat.get(x.id) || {}).why || []), x.basis_vi] });
  const lnMeet = [...(ln.relations || []).map(relChip), ...[...lnSat].map(([id, e]) => satChip(id, e.vi, "", e.why.join("; ")))];
  const mq = (P.month.hidden_stems || []).find((x) => x.main_qi);
  const monthGod = mq && mq.ten_god ? mq.ten_god.vi : r.month_command.month_ten_god;
  return h("div", { class: "bt" },
    summary(`Nhật chủ ${ganzhiVi(r.day_master.stem)} ${r.day_master.stem} (${r.day_master.polarity} ${r.day_master.element}) · nguyệt lệnh ${monthGod} · khởi vận ${(dy.start_age_vi || "").replace(/\s*\(.*\)$/, "").replace(/(\d)\.(\d)/, "$1,$2")}, ${dy.direction === "FORWARD" ? "thuận" : "nghịch"}`),
    pillars, extra, h("div", { class: "divider" }, "Đại vận"), dayun,
    ln.year ? h("div", { class: "card ln" },
      h("p", { class: "summary" }, `Năm ${ln.year} ${ganzhiVi(ln.ganzhi)} ${ln.ganzhi}${ln.nap_am ? ", nạp âm " + ln.nap_am.vi : ""}: ${ln.stem_ten_god ? ln.stem_ten_god.vi : ""} · đại vận đang đi ${ganzhiVi(ln.dayun_in_effect_mid_year)} ${ln.dayun_in_effect_mid_year}`),
      lnMeet.length ? h("div", { class: "chips" }, lnMeet) : null) : null);
}

function renderLich(r) {
  if (r.pillars) return summary(["year", "month", "day", "hour"].map((k) => `${r.pillars[k].han} ${r.pillars[k].vi}`).join(" · "));
  if (r.terms) return h("table", { class: "terms" }, r.terms.map((t) => h("tr", {}, h("td", {}, t.han), h("td", {}, t.vi), h("td", {}, t.local))));
  return null;
}

function renderQimen(r) {
  const order = [4, 9, 2, 3, 5, 7, 8, 1, 6];
  const by = Object.fromEntries(r.palaces.map((p) => [p.palace, p]));
  const earth = Object.fromEntries(r.earth_plate.map((p) => [p.palace, p]));
  const grid = h("div", { class: "qimen" }, order.map((n) => {
    const p = by[n];
    if (!p || !(p.heaven_stems || []).length) return h("div", { class: "cung" }, h("span", { class: "num", "aria-hidden": "true" }, n),
      h("div", { class: "cung-head" }, h("b", {}, earth[n] ? earth[n].palace_vi : n)),
      h("div", {}, earth[n] ? `Địa: ${earth[n].stem}` : ""),
      n === 5 ? h("small", { class: "hint" }, "Trung cung ký Khôn 2 (theo quy ước KHK)") : null);
    // data-cung, data-door, nhãn Trực phù / Trực sử: cho thẻ "Đọc theo thứ tự" chỉ đúng ô (huong-dan.js, kymonDoc).
    const phu = r.zhifu && r.zhifu.to_palace === n, su = r.zhishi && r.zhishi.to_palace === n;
    return h("div", { class: "cung" + (phu ? " zhifu" : "") + (su ? " zhishi" : ""), "data-cung": p.palace_vi, "data-door": p.door_vi || "" },
      h("span", { class: "num", "aria-hidden": "true" }, n),
      h("div", { class: "cung-head" }, h("b", {}, p.palace_vi), h("span", {}, p.spirit_vi || "")),
      phu || su ? h("div", { class: "qm-mk" }, phu ? h("span", {}, "Trực phù") : null, su ? h("span", {}, "Trực sử") : null) : null,
      h("div", { class: "td" }, h("span", {}, `Thiên: ${(p.heaven_stems || []).join(" ")}`), h("span", { class: "sep", "aria-hidden": "true" }, " · "),
        h("span", {}, `Địa: ${(p.earth_stems || []).join(" ")}`)),
      h("div", { class: "qm-sao" }, (p.stars_vi || []).join(", ")),
      h("div", { class: "door" }, p.door_vi ? `${p.door_vi} môn` : ""),
      (p.patterns || []).length ? h("small", { class: "qm-cach" }, p.patterns.map((x) => (typeof x === "string" ? x : x.vi || x.name || x.key || "")).filter(Boolean).join(", ")) : null);
  }));
  // Câu tóm tắt tự gạch chấm thuật ngữ (siêu thần, tiếp khí, đặt nhuận, trực phù…) để chạm xem nghĩa.
  const sum = summary(`${r.summary_vi}. Trực phù ${r.zhifu.vi}, trực sử ${r.zhishi.vi} môn. Giờ ${r.time.hour_ganzhi}, ngày ${r.time.day_ganzhi}.`);
  if (sum) sum.setAttribute("data-gloss-scan", "");
  return h("div", {}, sum, grid);
}

function renderTrachNhat(r) {
  const wd = ["", "T2", "T3", "T4", "T5", "T6", "T7", "CN"];
  const rows = (list) => list.map((x) => h("tr", {},
    h("td", {}, h("b", {}, x.date), h("div", {}, `${wd[x.weekday]} · ${x.day_ganzhi}`), x.lunar ? h("small", {}, `${x.lunar.day}/${x.lunar.month}${x.lunar.is_leap ? " nhuận" : ""} âm`) : null),
    h("td", {}, (x.yi_matched || []).join(", ") || "–"),
    h("td", {}, (x.ji_matched || []).join(", ") || "–"),
    h("td", {}, (x.hours || []).map((g) => `${g.branch}${g.window ? " " + g.window : ""}`).join(", ")),
    h("td", {}, (x.review_reasons_vi || []).join("; "))));
  const head = h("tr", {}, ["Ngày", "Hợp việc này vì có", "Kỵ việc này vì có", "Giờ", "Cần xem lại vì"].map((t) => h("th", {}, t)));
  return h("div", {},
    summary(`${r.action_vi} (${r.action}), ${r.range[0]} đến ${r.range[1]}: xét ${r.evaluated} ngày, ${r.strict_candidates.length} ngày đủ điều kiện, ${r.review_required.length} ngày cần xem lại, ${r.rejected_dates.length} ngày kỵ.`),
    r.strict_candidates.length ? h("h3", {}, "Đủ điều kiện") : null,
    r.strict_candidates.length ? h("div", { class: "scroll" }, h("table", { class: "days" }, head.cloneNode(true), rows(r.strict_candidates))) : null,
    r.review_required.length ? h("h3", {}, "Cần xem lại") : null,
    r.review_required.length ? h("div", { class: "scroll" }, h("table", { class: "days" }, head.cloneNode(true), rows(r.review_required.slice(0, 15)))) : null);
}

// Markdown tối giản cho Sổ vận mệnh: tiêu đề, danh sách, bảng, chữ đậm, trích dẫn. Không chèn HTML thô.
// fold: mỗi mục lớn (tiêu đề cấp 2) thành một khối gấp được, đóng sẵn, cho trang đỡ dài trên điện thoại.
function renderMd(md, fold) {
  const top = h("div", { class: "md card" + (fold ? " md-fold" : "") });
  let root = top;
  const inline = (s) => {
    const parts = s.split(/(\*\*[^*]+\*\*|`[^`]+`)/g);
    return parts.map((p) => (p.startsWith("**") && p.endsWith("**") ? h("strong", {}, p.slice(2, -2)) : p.startsWith("`") && p.endsWith("`") ? h("code", {}, p.slice(1, -1)) : p));
  };
  const lines = md.split("\n");
  let list = null, table = null;
  const flush = () => { list = null; table = null; };
  for (const line of lines) {
    let m;
    if (fold && (m = line.match(/^##\s+(.*)/))) { flush(); root = h("div", { class: "md-sec" }); top.append(h("details", {}, h("summary", { class: "serif" }, inline(m[1])), root)); }
    else if ((m = line.match(/^(#{1,4})\s+(.*)/))) { flush(); root.append(h(`h${Math.min(m[1].length + 1, 5)}`, {}, inline(m[2]))); }
    else if ((m = line.match(/^\s*[-*]\s+(.*)/))) { table = null; if (!list) { list = h("ul"); root.append(list); } list.append(h("li", {}, inline(m[1]))); }
    else if (/^\s*\|/.test(line)) {
      list = null;
      if (/^\s*\|[\s:|-]+\|\s*$/.test(line)) continue;
      const cells = line.trim().replace(/^\||\|$/g, "").split("|").map((c) => c.trim());
      if (!table) { table = h("table"); root.append(h("div", { class: "scroll" }, table)); table.append(h("tr", {}, cells.map((c) => h("th", {}, inline(c))))); }
      else table.append(h("tr", {}, cells.map((c) => h("td", {}, inline(c)))));
    }
    else if ((m = line.match(/^>\s?(.*)/))) { flush(); root.append(h("blockquote", {}, inline(m[1]))); }
    else if (line.trim() === "") flush();
    else { flush(); root.append(h("p", {}, inline(line))); }
  }
  return top;
}

// ---------- Xem lá số: nhập ngày giờ sinh một lần, xem cả Tử Vi, Bát Tự, Sổ vận mệnh ----------
const LASO_FULL_KEY = "khk-laso-full";
const LASO_KEY = "khk.laso";  // chỉ nhớ lần nhập gần nhất trên máy này (tùy người dùng xóa)

function showLaSo() {
  current = null;
  setNav("la-so");
  $("mon-title").textContent = "Xem lá số";
  $("mon-desc").textContent = "";
  $("mon-glyph").textContent = "命";
  const form = $("form");
  form.classList.remove("done");
  let last = {};
  try { last = JSON.parse(store.get(LASO_KEY) || "{}"); } catch { last = {}; }
  const seg = (name, opts, val) => h("div", { class: "seg", role: "radiogroup" }, opts.map(([v, t]) =>
    h("label", {}, h("input", { type: "radio", name, value: v, checked: v === val }), h("span", {}, t))));
  const num = (name, label, min, max, val, w) => h("label", { class: "row num " + (w || "") }, h("span", {}, label),
    h("input", { name, type: "number", inputmode: "numeric", min, max, required: true, value: val ?? "" }));
  form.replaceChildren(
    h("div", { class: "row wide" }, h("span", { class: "lbl" }, "Lịch"), seg("cal", [["solar", "Dương lịch"], ["lunar", "Âm lịch"]], last.cal || "solar")),
    h("div", { class: "row" }, h("span", { class: "lbl" }, "Ngày sinh"),
      dateBox({ parts: ["d", "m", "y"], required: true, label: "Ngày sinh", value: last.y ? `${last.y}-${last.m}-${last.d}` : "" })),
    h("label", { class: "row check leap", hidden: (last.cal || "solar") !== "lunar" }, h("input", { name: "leap", type: "checkbox", checked: !!last.leap }), h("span", {}, "Tháng nhuận")),
    h("label", { class: "row" }, h("span", {}, "Giờ sinh"), h("input", { name: "t", type: "time", required: true, value: last.t || "" })),
    h("div", { class: "row" }, h("span", { class: "lbl" }, "Giới tính"), seg("g", [["nam", "Nam"], ["nữ", "Nữ"]], last.g || "nam")),
    h("label", { class: "row late", hidden: true }, h("span", {}, "Sinh 23:00–23:59 thì"),
      h("select", { name: "late" }, [["", "(chọn)"], ["next_day", "tính sang ngày hôm sau"], ["same_day", "giữ ngày cũ"]].map(([v, t]) => h("option", { value: v }, t)))),
    h("details", { class: "adv" }, h("summary", {}, "⚙ Tùy chọn"),
      h("div", { class: "adv-grid" },
        h("label", { class: "row" }, h("span", {}, "Năm xem"), limitYear(h("input", { name: "qy", type: "number", value: thisYear() }))),
        h("label", { class: "row" }, h("span", {}, "Múi giờ (UTC+)"), limitUtc(h("input", { name: "utc", type: "number", value: 7 }))))),
    h("div", { class: "actions" }, h("button", { type: "submit" }, "Xem lá số")));
  const late = form.querySelector('[name="late"]');
  const sync = () => {
    if (!form.querySelector('[name="cal"]')) return; // form đã đổi sang môn khác
    const lunar = form.querySelector('[name="cal"]:checked').value === "lunar";
    form.querySelector(".leap").hidden = !lunar;
    const db = form.querySelector(".datebox");
    if (db.dataset.loose !== String(lunar)) { db.dataset.loose = String(lunar); db.setLoose(lunar); }
    const on = /^23:/.test(form.querySelector('[name="t"]').value);
    late.closest("label").hidden = !on; late.required = on;
  };
  form.oninput = sync; form.onchange = sync; sync();
  form.onsubmit = (e) => { e.preventDefault(); submitLaSo(); };
  $("result").replaceChildren();
}

async function submitLaSo() {
  const f = $("form"), v = (n) => f.querySelector(`[name="${n}"]`);
  const p2 = (x) => String(x).padStart(2, "0");
  const inp = { cal: f.querySelector('[name="cal"]:checked').value, d: Number(v("d").value), m: Number(v("m").value), y: Number(v("y").value),
    leap: v("leap").checked, t: v("t").value, g: f.querySelector('[name="g"]:checked').value };
  store.set(LASO_KEY, JSON.stringify(inp));
  const base = { gender: inp.g, query_year: Number(v("qy").value) || thisYear(), utc_offset: v("utc").value.trim() === "" ? 7 : Number(v("utc").value) }; // KA-03: múi giờ 0 giữ là 0
  if (v("late").value) base.late_zi_rule = v("late").value;
  const tuviIn = { ...base, calendar_type: inp.cal, birth_time: `${inp.y}-${p2(inp.m)}-${p2(inp.d)} ${inp.t}`, is_leap_month: inp.cal === "lunar" && inp.leap, secondary_aux_profiles: true, vn_stars: true };
  const box = $("result");
  const pending = loading();
  box.replaceChildren(pending);
  const tv = await api("api/tu-vi", tuviIn);
  if (!pending.isConnected) return;
  if (!tv.ok) return showError(box, tv);
  // Bát Tự cần dương lịch: lấy ngày dương mà Tử Vi đã đổi (lịch Việt, UTC+7).
  const batIn = { sex: base.gender, query_year: base.query_year, utc_offset: base.utc_offset, birth_time: `${tv.calendar.solar_date_used} ${inp.t}` };
  if (base.late_zi_rule) batIn.late_zi_rule = base.late_zi_rule;
  const bt = await api("api/bat-tu", batIn);
  if (!pending.isConnected) return;
  $("help").replaceChildren();
  collapseForm([`${p2(inp.d)}/${p2(inp.m)}/${inp.y}${inp.cal === "lunar" ? (inp.leap ? " âm, nhuận" : " âm") : ""}`, inp.t, inp.g === "nam" ? "Nam" : "Nữ"]);
  const tabs = [["tuvi", "Tử Vi"], ["battu", "Bát Tự"], ["nha", "Hướng nhà"], ["so", "Sổ vận mệnh"]];
  const panes = {
    tuvi: h("div", {}, renderTuVi(tv), warnings(tv)),
    battu: h("div", {}, bt.ok ? batTuHelp() : null, bt.ok ? renderBatTu(bt) : null, bt.ok ? warnings(bt) : null),
    nha: h("div", {}),
    so: h("div", {}),
  };
  if (!bt.ok) showError(panes.battu, bt);
  const bar = h("div", { class: "tabs", role: "tablist" });
  let shown = null;
  const show = async (k) => {
    palaceClose(); tourEnd();
    for (const b of bar.children) b.setAttribute("aria-selected", String(b.dataset.k === k));
    tabSync(bar);
    for (const [pk, el] of Object.entries(panes)) el.hidden = pk !== k;
    // Tấm mới hiện dần, trượt theo hướng thẻ (lần đầu thì để hiệu ứng hiện kết quả sẵn có lo).
    const order = tabs.map(([tk]) => tk);
    if (shown && shown !== k && window.khkChuyen) window.khkChuyen.the(panes[k], order.indexOf(k) - order.indexOf(shown));
    shown = k;
    if (k === "battu") dayunCenter(panes.battu.querySelector(".dayun"));
    if (k === "nha" && !panes.nha.dataset.loaded) {
      panes.nha.dataset.loaded = "1";
      panes.nha.replaceChildren(loading());
      const yp = bt.ok && bt.pillars && bt.pillars.year;
      const r = await api("api/bat-trach", { year: tv.calendar.lunar.year, gender: base.gender, ...(yp ? { year_ganzhi_lichun: yp.stem + yp.branch } : {}) });
      panes.nha.replaceChildren(...(r.ok ? [helpCard("nha", HELP_TAB.nha), renderBatTrach(r)] : [h("div")]));
      if (!r.ok) showError(panes.nha, r);
    }
    if (k === "so" && !panes.so.dataset.loaded) {
      panes.so.dataset.loaded = "1";
      panes.so.replaceChildren(loading());
      const md = await api("api/van-menh", { ...tuviIn, label: "Lá số" }, "md");
      panes.so.replaceChildren(...(md.ok ? [helpCard("so", HELP_TAB.so), renderMd(md.text, true)] : [h("div")]));
      if (!md.ok) showError(panes.so, md);
    }
    postHeight();
  };
  for (const [k, t] of tabs) {
    bar.append(h("button", { type: "button", role: "tab", class: "tab", "data-k": k, id: `tab-${k}`, "aria-controls": `pane-${k}`, onclick: () => show(k) }, t));
    Object.assign(panes[k], { id: `pane-${k}` });
    panes[k].setAttribute("role", "tabpanel"); panes[k].setAttribute("aria-labelledby", `tab-${k}`);
  }
  tabKeys(bar);
  box.replaceChildren(bar, panes.tuvi, panes.battu, panes.nha, panes.so, xuatMdBar("la-so", tuviIn));
  show("tuvi");
}

// ---------- nhúng: báo chiều cao cho trang mẹ (embed.js) ----------
function postHeight() {
  if (window.parent === window) return;
  window.parent.postMessage({ type: "khk:height", height: document.documentElement.scrollHeight }, "*");
}

boot().catch((e) => showError($("result"), { error: { code: "BOOT", message: String(e) } }));
