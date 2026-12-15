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
