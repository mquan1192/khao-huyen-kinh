/* Tra nghĩa: hàm gạch chấm thuật ngữ, tấm nghĩa, nút 典, trang Từ điển. Dữ liệu thuật ngữ ở glossary-data.js (nạp trước).
   Tách khỏi dữ liệu ở audit 15/12/2026; hai tệp là script thường, dùng chung biến toàn cục. */
"use strict";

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
