/* Gọi API, khởi động, định tuyến trang, mật mã, dựng form, báo lỗi.
   Tách từ app.js (audit 15/12/2026). Các tệp app-*.js là script thường (defer), chạy theo thứ tự trong index.html
   và dùng chung biến toàn cục; app.js nạp cuối cùng và gọi boot(). */
"use strict";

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
    h("a", { href: "#cong-cu", "data-key": "cong-cu" }, "Công cụ khác"), h("a", { href: "#ve-khk", "data-key": "ve-khk" }, "Về QMystic"));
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
    document.title = t ? (t.includes("QMystic") ? t : `${t} · QMystic`) : "QMystic · Khảo Huyền Kinh";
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
