/* Phong thủy: tra tọa hướng theo 24 sơn, vận năm theo Tam nguyên cửu vận, hướng theo tuổi (Bát Trạch).
   Chỉ là khung tra cứu theo sách, không chấm nhà. Dữ liệu ở knowledge/phong_thuy/, API ở web/phong_thuy_api.py.
   Dùng các hàm chung của app.js (h, $, api, loading, showError, setNav, store, renderBatTrach); nạp trước app.js. */
"use strict";

const PT_KEY = "khk.pt.";               // + tab, huong, nam, sinh, gioi
const PT_TAB = [["toa", "Tọa hướng"], ["van", "Vận năm"], ["tuoi", "Theo tuổi"], ["dat", "Thế đất"]];
const PT_SVG = "http://www.w3.org/2000/svg";
const PT_VAN_YEARS = 20;
const PT_SAO = ["Nhất Bạch", "Nhị Hắc", "Tam Bích", "Tứ Lục", "Ngũ Hoàng", "Lục Bạch", "Thất Xích", "Bát Bạch", "Cửu Tử"];
let ptSon = null, ptTimer = 0, ptDat = null;

const ptGet = (k, d) => store.get(PT_KEY + k) || d;
const ptSet = (k, v) => store.set(PT_KEY + k, String(v));

function showPhongThuy() {
  current = null;
  setNav("phong-thuy");
  $("mon-title").textContent = "Phong thủy";
  $("mon-desc").textContent = "";
  $("mon-glyph").textContent = "羅";
  const form = $("form");
  form.classList.remove("done");
  form.replaceChildren(); form.hidden = true;
  form.onsubmit = (e) => e.preventDefault(); form.oninput = null; form.onchange = null;
  ptHome();
}

async function ptHome() {
  const box = $("result");
  box.replaceChildren(loading());
  if (!ptSon) {
    const r = await api("api/phong-thuy", { action: "son" });
    if (!r.ok) return showError(box, r);
    ptSon = r.son;
  }
  const tabs = h("div", { class: "pt-tabs", role: "tablist", "aria-label": "Phần tra cứu" });
  const pane = h("div", { class: "pt-pane" });
  const show = (k) => {
    ptSet("tab", k);
    for (const b of tabs.children) b.setAttribute("aria-selected", String(b.dataset.k === k));
    pane.replaceChildren(k === "van" ? ptVan() : k === "tuoi" ? ptTuoi() : k === "dat" ? ptDatView() : ptToa());
    postHeight();
  };
  for (const [k, t] of PT_TAB) tabs.append(h("button", { type: "button", role: "tab", "data-k": k, onclick: () => show(k) }, t));
  box.replaceChildren(h("section", { class: "pt" }, tabs, pane,
    h("p", { class: "hint pt-foot" }, "Khung tra cứu theo sách, không chấm nhà tốt xấu. Chỗ KHK còn suy luận thì ghi rõ ở dưới kết quả.")));
  show(PT_TAB.some(([k]) => k === ptGet("tab")) ? ptGet("tab") : "toa");
}

// Sơn chứa độ d, tính như knowledge/tools/phong_thuy.py: sơn thứ k (từ Nhâm) phủ [337.5 + 15k, 352.5 + 15k).
function ptSonAt(d) {
  return ptSon[Math.floor((((d - 337.5) % 360) + 360) % 360 / 15)];
}

function ptSvg(tag, attrs, ...kids) {
  const el = document.createElementNS(PT_SVG, tag);
  for (const [k, v] of Object.entries(attrs || {})) el.setAttribute(k, v);
  el.append(...kids);
  return el;
}

// Vòng la bàn 24 sơn, Bắc ở trên. Kim vàng chỉ hướng, đầu kim mờ chỉ tọa.
function ptRing() {
  const R = 150, r1 = 104, r2 = 146, pt = (a, rr) => {
    const t = (a - 90) * Math.PI / 180;
    return [(R + rr * Math.cos(t)).toFixed(2), (R + rr * Math.sin(t)).toFixed(2)];
  };
  const svg = ptSvg("svg", { class: "pt-ring", viewBox: "0 0 300 300", role: "img", "aria-label": "Vòng 24 sơn" });
  for (const s of ptSon) {
    const a0 = s.tam - 7.5, a1 = s.tam + 7.5;
    const [x0, y0] = pt(a0, r2), [x1, y1] = pt(a1, r2), [x2, y2] = pt(a1, r1), [x3, y3] = pt(a0, r1);
    const [lx, ly] = pt(s.tam, (r1 + r2) / 2);
    svg.append(ptSvg("g", { class: "pt-son", "data-han": s.han },
      ptSvg("path", { d: `M${x0} ${y0} A${r2} ${r2} 0 0 1 ${x1} ${y1} L${x2} ${y2} A${r1} ${r1} 0 0 0 ${x3} ${y3} Z` }),
      ptSvg("text", { x: lx, y: ly, "text-anchor": "middle", "dominant-baseline": "central" }, s.han)));
  }
  // Tám quái ở vòng trong, mỗi quái ở tâm sơn giữa nhóm ba sơn.
  for (let i = 1; i < 24; i += 3) {
    const [qx, qy] = pt(ptSon[i].tam, 84);
    svg.append(ptSvg("text", { class: "pt-que", x: qx, y: qy, "text-anchor": "middle", "dominant-baseline": "central" }, ptSon[i].que));
  }
  svg.append(ptSvg("circle", { class: "pt-hub", cx: R, cy: R, r: 66 }));
  const needle = ptSvg("g", { class: "pt-needle" },
    ptSvg("line", { class: "toa", x1: R, y1: R, x2: R, y2: R + 98 }),
    ptSvg("line", { class: "huong", x1: R, y1: R, x2: R, y2: R - 98 }),
    ptSvg("circle", { class: "tip", cx: R, cy: R - 98, r: 5 }),
    ptSvg("circle", { class: "pin", cx: R, cy: R, r: 6 }));
  svg.append(needle, ptSvg("text", { class: "pt-n", x: R, y: 12, "text-anchor": "middle" }, "B"));
  return { svg, set(d, huong, toa) {
    needle.style.setProperty("--rot", `${d}deg`);
    for (const g of svg.querySelectorAll(".pt-son")) {
      g.classList.toggle("on-h", g.dataset.han === huong);
      g.classList.toggle("on-t", g.dataset.han === toa);
    }
  } };
}

function ptToa() {
  let d = Number(ptGet("huong", "180"));
  if (!Number.isFinite(d)) d = 180;
  const ring = ptRing();
  const num = h("input", { type: "number", inputmode: "decimal", min: "0", max: "359.9", step: "0.5", value: String(d), "aria-label": "Độ la bàn của hướng" });
  const slide = h("input", { type: "range", class: "pt-range", min: "0", max: "359.5", step: "0.5", value: String(d), "aria-label": "Xoay hướng" });
  const out = h("div", { class: "pt-out", "aria-live": "polite" });
  const draw = (v, from) => {
    d = ((v % 360) + 360) % 360;
    if (from !== num) num.value = String(d);
    if (from !== slide) slide.value = String(d);
    const hs = ptSonAt(d), ts = ptSonAt((d + 180) % 360);
    ring.set(d, hs.han, ts.han);
    ptSet("huong", d);
    clearTimeout(ptTimer);
    ptTimer = setTimeout(() => ptToaResult(d, out), 220);
  };
  num.addEventListener("input", () => { if (num.value !== "" && Number.isFinite(Number(num.value))) draw(Number(num.value), num); });
  slide.addEventListener("input", () => draw(Number(slide.value), slide));
  const wrap = h("div", { class: "pt-toa" },
    h("div", { class: "pt-ring-box" }, ring.svg),
    h("div", { class: "pt-side" },
      h("label", { class: "row" }, h("span", {}, "Độ la bàn khi đứng trong nhà nhìn ra cửa chính"), num),
      slide, out));
  draw(d, null);
  return wrap;
}

async function ptToaResult(d, out) {
  const r = await api("api/phong-thuy", { action: "toa_huong", huong: d });
  if (!r.ok) return showError(out, r);
  const lech = (x) => {
    const v = Math.abs(x.lech);
    if (v < 0.25) return "đúng tâm sơn";
    return `lệch ${String(v).replace(".", ",")}° về phía ${x.ke.vi}` + (v >= 6 ? " (sát ranh, nên đo lại)" : "");
  };
  const side = (lbl, x, cls) => h("div", { class: `pt-dir ${cls}` },
    h("span", { class: "lbl" }, lbl),
    h("b", { class: "serif" }, h("span", { class: "hanzi-big" }, x.han), ` ${x.vi}`),
    h("small", {}, `Quái ${x.que_vi} · ${x.phuong} · tâm ${x.tam}°`),
    h("small", {}, lech(x)));
  out.replaceChildren(
    h("h3", { class: "serif pt-goi" }, r.goi),
    h("div", { class: "pt-dirs" }, side("Hướng (mặt nhà)", r.huong, "h"), side("Tọa (lưng nhà)", r.toa, "t")),
    ptNotes(r.ghi_chu));
  postHeight();
}

function ptVan() {
  const now = new Date().getFullYear();
  const num = h("input", { type: "number", inputmode: "numeric", min: "1504", max: "2400", step: "1", value: ptGet("nam", String(now)), "aria-label": "Năm" });
  const out = h("div", { class: "pt-out", "aria-live": "polite" });
  const go = async () => {
    const y = Number(num.value);
    if (!Number.isInteger(y)) return;
    ptSet("nam", y);
    const r = await api("api/phong-thuy", { action: "van", nam: y });
    if (!r.ok) return showError(out, r);
    // Chín vận của vòng 180 năm chứa năm này, vận đang xem sáng lên.
    const start = r.van.tu - (r.van.so - 1) * PT_VAN_YEARS;
    const strip = h("ol", { class: "pt-strip", "aria-label": "Chín vận" }, PT_SAO.map((s, i) => {
      const a = start + i * PT_VAN_YEARS;
      return h("li", { class: i + 1 === r.van.so ? "on" : null, "data-n": String(Math.floor(i / 3)) },
        h("b", {}, String(i + 1)), h("span", {}, s), h("small", {}, `${a}–${a + PT_VAN_YEARS - 1}`));
    }));
    out.replaceChildren(
      h("h3", { class: "serif pt-goi" }, `Vận ${r.van.so}, sao ${r.van.sao}`),
      h("p", { class: "pt-sub" }, `${r.nguyen.vi} ${r.nguyen.tu}–${r.nguyen.den} · vận ${r.van.so} từ ${r.van.tu} đến ${r.van.den}`),
      strip, h("p", { class: "legend pt-yuan" }, h("span", {}, "Vận 1–3 Thượng nguyên"), h("span", {}, "4–6 Trung nguyên"), h("span", {}, "7–9 Hạ nguyên")),
      h("h3", { class: "serif pt-goi pt-nien-t" }, `Sao năm ${y}: ${r.nien.sao} vào giữa`),
      ptNien(r.nien),
      h("p", { class: "hint" }, "Sao năm đổi ở Lập Xuân (khoảng 4/2 dương lịch), không đổi ở Tết."),
      ptNotes(r.ghi_chu));
    postHeight();
  };
  num.addEventListener("input", () => { clearTimeout(ptTimer); ptTimer = setTimeout(go, 300); });
  const step = (k) => h("button", { type: "button", class: "pt-step", "aria-label": k < 0 ? "Năm trước" : "Năm sau",
    onclick: () => { num.value = String(Number(num.value || now) + k); go(); } }, k < 0 ? "‹" : "›");
  go();
  return h("div", { class: "pt-van" }, h("label", { class: "row" }, h("span", {}, "Năm cần xem"),
    h("span", { class: "pt-year" }, step(-1), num, step(1))), out);
}

function ptTuoi() {
  const num = h("input", { type: "number", inputmode: "numeric", min: "1900", max: "2100", step: "1", value: ptGet("sinh", ""), placeholder: "1990", "aria-label": "Năm sinh âm lịch" });
  const out = h("div", { class: "pt-out", "aria-live": "polite" });
  let gioi = ptGet("gioi", "nam");
  const seg = h("div", { class: "pt-seg", role: "group", "aria-label": "Giới tính" });
  const go = async () => {
    const y = Number(num.value);
    for (const b of seg.children) b.setAttribute("aria-pressed", String(b.dataset.g === gioi));
    if (!Number.isInteger(y) || num.value.length !== 4) return out.replaceChildren(h("p", { class: "hint" }, "Gõ năm sinh âm lịch, đủ 4 số."));
    ptSet("sinh", y); ptSet("gioi", gioi);
    out.replaceChildren(loading());
    const r = await api("api/bat-trach", { year: y, gender: gioi });
    if (!r.ok) return showError(out, r);
    out.replaceChildren(renderBatTrach(r));
    postHeight();
  };
  for (const [g, t] of [["nam", "Nam"], ["nu", "Nữ"]]) seg.append(h("button", { type: "button", "data-g": g, onclick: () => { gioi = g; go(); } }, t));
  num.addEventListener("input", () => { clearTimeout(ptTimer); ptTimer = setTimeout(go, 300); });
  go();
  return h("div", { class: "pt-tuoi" },
    h("div", { class: "pt-fields" }, h("label", { class: "row" }, h("span", {}, "Năm sinh âm lịch"), num), seg), out);
}

// Cửu cung của sao năm, Nam ở trên như lưới Bát Trạch (戴九履一). Số trong ô là số sao.
const PT_NIEN_LAYOUT = ["巽", "離", "坤", "震", "中", "兌", "艮", "坎", "乾"];
function ptNien(n) {
  const by = Object.fromEntries(n.cung.map((c) => [c.cung, c]));
  return h("div", { class: "pt-nien", role: "list", "aria-label": "Chín cung của sao năm" }, PT_NIEN_LAYOUT.map((g) => {
    const c = by[g];
    return h("div", { class: `pt-cung s${c.so}` + (g === "中" ? " mid" : ""), role: "listitem" },
      h("span", { class: "pt-cung-p" }, g === "中" ? "Giữa" : `${c.phuong} · ${c.vi}`),
      h("b", { class: "serif" }, String(c.so)), h("small", {}, c.sao));
  }));
}

// Thế đất: bảng kiểm theo Dương Trạch Thập Thư. Người dùng bấm những điều đúng với nhà mình; trang chỉ đếm câu sách khớp.
// Lựa chọn chỉ lưu trên máy này (khk.pt.dat).
function ptDatView() {
  const box = h("div", { class: "pt-dat" }, loading());
  const draw = (d) => {
    let chon = new Set((ptGet("dat", "") || "").split(",").filter((x) => d.muc.some((m) => m.id === x)));
    const sum = h("div", { class: "pt-dat-sum", "aria-live": "polite" });
    const paint = () => {
      ptSet("dat", [...chon].join(","));
      const hit = d.muc.filter((m) => chon.has(m.id));
      const n = (k) => hit.filter((m) => m.loai === k).length;
      const tl = d.muc.filter((m) => m.nhom === "tu_linh");
      sum.replaceChildren(...[
        h("span", { class: "pt-dat-n cat" }, h("b", {}, String(n("cat"))), "câu sách nói tốt"),
        h("span", { class: "pt-dat-n hung" }, h("b", {}, String(n("hung"))), "câu sách nói kỵ"),
        n("ghi") ? h("span", { class: "pt-dat-n ghi" }, h("b", {}, String(n("ghi"))), "câu tùy lúc") : null,
        tl.every((m) => chon.has(m.id)) ? h("span", { class: "pt-dat-tl" }, "Đủ bốn phía: sách gọi là đất quý nhất") : null].filter(Boolean));
      for (const b of box.querySelectorAll(".pt-dat-item")) b.setAttribute("aria-pressed", String(chon.has(b.dataset.id)));
    };
    const item = (m) => h("button", { type: "button", class: `pt-dat-item ${m.loai}`, "data-id": m.id, "aria-pressed": "false",
      onclick: () => { if (chon.has(m.id)) chon.delete(m.id); else chon.add(m.id); paint(); } },
      h("span", { class: "pt-dat-viec" }, m.viec),
      h("span", { class: "pt-dat-sach" }, h("small", { class: "pt-dat-tag" }, d.loai[m.loai]), h("span", { lang: "zh-Hant", class: "pt-dat-han" }, m.han)),
      h("small", { class: "pt-dat-dich" }, m.dich));
    const groups = d.nhom.map((g) => h("section", { class: "pt-dat-g" }, h("h3", { class: "serif" }, g.ten), g.ghi ? h("p", { class: "hint" }, g.ghi) : null,
      h("div", { class: "pt-dat-list" }, d.muc.filter((m) => m.nhom === g.key).map(item))));
    box.replaceChildren(
      h("p", { class: "hint" }, "Bấm những điều đúng với nhà mình. Trước, sau, trái, phải tính khi đứng trong nhà nhìn ra cửa chính."),
      ...groups, sum,
      h("div", { class: "pt-dat-foot" }, h("button", { type: "button", class: "pt-dat-clear", onclick: () => { chon = new Set(); paint(); } }, "Bỏ chọn hết")),
      ptNotes(d.ghi_chu) || "");
    paint();
    postHeight();
  };
  if (ptDat) draw(ptDat);
  else api("api/phong-thuy", { action: "the_dat" }).then((r) => { if (!r.ok) return showError(box, r); ptDat = r; draw(r); });
  return box;
}

// Ghi chú của công cụ: tách phần đánh dấu (Suy luận…) / (Giả định…) cho dễ thấy.
function ptNotes(list) {
  if (!list || !list.length) return null;
  return h("details", { class: "pt-notes" }, h("summary", {}, "Ghi chú và chỗ còn suy luận"),
    h("ul", {}, list.map((x) => {
      const m = /\((Suy luận[^)]*|Giả định[^)]*)\)\s*$/.exec(x);
      return h("li", {}, m ? x.slice(0, m.index) : x, m ? h("em", {}, m[1]) : null);
    })));
}
