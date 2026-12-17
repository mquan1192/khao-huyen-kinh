/* Phong thủy: một luồng năm bước từ trên xuống cho việc chọn nhà hoặc xem nhà đang ở.
   1 Người ở (cung mệnh, Bát Trạch) → 2 Hướng nhà (la bàn 24 sơn) → 3 Trong và ngoài nhà (cửa, bếp, phòng, thế đất,
   trong nhà) → 4 Thời vận (vận, phi tinh Huyền Không của căn nhà theo Thẩm Thị Huyền Không Học, sao năm) → 5 Tổng hợp (điều sách nói hợp, kỵ và cách sửa có sách; tục lệ dân gian
   để riêng, nhãn "chưa có sách"). Chung cư: tính theo cửa căn hộ hoặc theo ban công (nút riêng), hướng kia ghi để đối chiếu.
   Trang gọn: thẻ kết luận ở trên cùng, năm bước gập thành dòng tóm tắt, phần đọc thêm chia theo cụm nút (mỗi lựa chọn một nút).
   Chỉ là khung tra cứu theo Dương Trạch Thập Thư, không chấm nhà, không cộng điểm. Dữ liệu ở knowledge/phong_thuy/,
   API ở web/phong_thuy_api.py. Dùng các hàm chung của app.js (h, $, api, loading, showError, setNav, store,
   renderBatTrach, postHeight); nạp trước app.js. Mọi lựa chọn chỉ lưu trên máy này (khk.pt.flow). */
"use strict";

const PT_KEY = "khk.pt.";
const PT_SVG = "http://www.w3.org/2000/svg";
const PT_VAN_YEARS = 20;
const PT_MAX_CAN = 3;
const PT_SAO = ["Nhất Bạch", "Nhị Hắc", "Tam Bích", "Tứ Lục", "Ngũ Hoàng", "Lục Bạch", "Thất Xích", "Bát Bạch", "Cửu Tử"];
// Tám cung theo thứ tự Bắc, Đông Bắc, Đông… (đi thuận chiều kim đồng hồ khi Bắc ở trên).
const PT_CUNG = ["坎", "艮", "震", "巽", "離", "坤", "兌", "乾"];
const PT_CUNG_VI = { 坎: "Khảm", 艮: "Cấn", 震: "Chấn", 巽: "Tốn", 離: "Ly", 坤: "Khôn", 兌: "Đoài", 乾: "Càn" };
const PT_PHUONG = { 坎: "Bắc", 艮: "Đông Bắc", 震: "Đông", 巽: "Đông Nam", 離: "Nam", 坤: "Tây Nam", 兌: "Tây", 乾: "Tây Bắc" };
const PT_HANH = { 木: "Mộc", 火: "Hỏa", 土: "Thổ", 金: "Kim", 水: "Thủy" };
const PT_CHO = { cua: "Cửa chính", toa: "Lưng nhà", bep: "Bếp", phong: "Phòng ngủ" };
const PT_KET = { tot: "sách nói tốt", xau: "sách nói xấu", tron_khong: "sách nói tốt trước, xấu sau" };
const PT_WHY = { sao_xau: "cửa hoặc chỗ ở rơi vào sao xấu", bep_tot: "bếp ở phương sao tốt", khac_nhom: "hai người khác nhóm",
  the_dat: "thế đất quanh nhà", noi_hinh: "hình thế trong nhà", the_nuoc: "thế nước quanh nhà" };
let ptSon = null, ptTimer = 0, ptDat = null, ptNoi = null, ptBoi = null, ptNuoc = null, ptTlb = null;
let PT = null;        // trạng thái luồng, xem ptLoad()
const ptMenh = [];    // kết quả Bát Trạch của từng người (theo thứ tự trong PT.nguoi)
let ptNH = null;      // ngũ hành tám phương của chủ nhà

// Máy chủ giới hạn 30 phép tính mỗi phút cho mỗi máy: cùng một câu hỏi thì dùng lại kết quả cũ, không hỏi lại.
const PT_CACHE = new Map();
async function ptApi(path, body) {
  const k = path + JSON.stringify(body);
  if (PT_CACHE.has(k)) return PT_CACHE.get(k);
  const r = await api(path, body);
  if (r.ok) { if (PT_CACHE.size > 200) PT_CACHE.clear(); PT_CACHE.set(k, r); }
  return r;
}
// replaceChildren in chữ "null" nếu gặp null: bỏ các phần trống trước khi gắn.
const ptPut = (el, ...kids) => el.replaceChildren(...kids.filter((x) => x !== null && x !== undefined && x !== false));
const ptGet = (k, d) => store.get(PT_KEY + k) || d;
const ptSet = (k, v) => store.set(PT_KEY + k, String(v));

// Trạng thái: lối vào, người ở, các căn (tối đa 3), căn đang điền. Đọc lại cả lựa chọn cũ của trang bốn thẻ.
function ptLoad() {
  let s = null;
  try { s = JSON.parse(ptGet("flow", "null")); } catch { s = null; }
  const can = () => ({ kieu: "nha", lay: "cua", ban_cong: "", huong: Number(ptGet("huong", "180")) || 0, cua: "", bep: "", phong: "",
    the_dat: (ptGet("dat", "") || "").split(",").filter(Boolean), noi_hinh: [] });
  if (!s || !Array.isArray(s.can) || !s.can.length || !Array.isArray(s.nguoi) || !s.nguoi.length) {
    s = { mode: "o", nguoi: [{ nam: ptGet("sinh", ""), gioi: ptGet("gioi", "nam") }], can: [can()], i: 0 };
  }
  s.mode = s.mode === "chon" ? "chon" : "o";
  s.i = Math.min(Math.max(0, s.i | 0), s.can.length - 1);
  if (s.mode === "o") s.i = 0;
  for (const c of s.can) {
    if (c.kieu !== "cc") c.kieu = "nha";
    if (c.lay !== "ban_cong") c.lay = "cua";
    if (c.ban_cong === undefined || (c.ban_cong !== "" && !Number.isFinite(Number(c.ban_cong)))) c.ban_cong = "";
    if (c.lay === "ban_cong" && c.ban_cong === "") c.lay = "cua";
    if (!(Number.isInteger(c.xay) && c.xay >= 1504 && c.xay <= 2400)) c.xay = "";
    if (!Array.isArray(c.the_nuoc)) c.the_nuoc = [];
  }
  PT = s;
}
const ptSave = () => ptSet("flow", JSON.stringify(PT));
const ptCan = () => PT.can[PT.i];
const ptCans = () => (PT.mode === "chon" ? PT.can : PT.can.slice(0, 1));
// Hướng dùng để tính: chung cư chọn "Theo ban công" thì lấy độ ban công, còn lại lấy độ cửa.
const ptMainKey = (c) => (c.kieu === "cc" && c.lay === "ban_cong" ? "ban_cong" : "huong");
const ptSaoGloss = (vi) => (vi === "Thiên Ất" ? "Thiên Ất (Bát Trạch)" : vi);
const ptDeg = (d) => String(d).replace(".", ",") + "°";
const ptNum = (x) => String(Math.round(x * 10) / 10).replace(".", ",");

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
  const pending = loading();
  ptPut(box, pending);
  ptLoad();
  const need = [];
  if (!ptSon) need.push(api("api/phong-thuy", { action: "son" }).then((r) => { if (r.ok) ptSon = r.son; return r; }));
  if (!ptDat) need.push(api("api/phong-thuy", { action: "the_dat" }).then((r) => { if (r.ok) ptDat = r; return r; }));
  if (!ptNoi) need.push(api("api/phong-thuy", { action: "noi_hinh" }).then((r) => { if (r.ok) ptNoi = r; return r; }));
  if (!ptNuoc) need.push(api("api/phong-thuy", { action: "the_nuoc" }).then((r) => { if (r.ok) ptNuoc = r; return r; }));
  if (!ptBoi) need.push(api("api/phong-thuy", { action: "boi_mach" }).then((r) => { if (r.ok) ptBoi = r; return r; }));
  if (!ptTlb) need.push(api("api/phong-thuy", { action: "thuoc_lo_ban" }).then((r) => { if (r.ok) ptTlb = r; return r; }));
  const bad = (await Promise.all(need)).find((r) => !r.ok);
  if (!pending.isConnected) return;
  if (bad) return showError(box, bad);
  const steps = {
    s1: ptStep(1, "Người ở", "Năm sinh âm lịch của người sẽ ở. Người thứ nhất là chủ nhà."),
    s2: ptStep(2, "Hướng nhà", "Đứng trong nhà, nhìn thẳng ra cửa chính, đo độ bằng la bàn."),
    s3: ptStep(3, "Trong và ngoài nhà", "Chọn chỗ đặt cửa, bếp, phòng ngủ, rồi bấm những điều đúng với căn nhà."),
    s4: ptStep(4, "Thời vận", "Năm nay thuộc vận nào, căn nhà xây vận nào, sao bay tới đâu."),
    s5: ptStep(5, "Tổng hợp và cách sửa", "Điều sách nói hợp, điều sách nói kỵ, và cách sửa có trong sách."),
  };
  PT_UI.steps = steps;
  const mode = h("div", { class: "pt-mode", role: "group", "aria-label": "Lối vào" },
    ...[["chon", "Đang chọn nhà", "so được 2 đến 3 căn"], ["o", "Nhà đang ở", "một căn"]].map(([k, t, sub]) =>
      h("button", { type: "button", "data-m": k, "aria-pressed": String(PT.mode === k), onclick: () => ptMode(k) },
        h("b", {}, t), h("small", {}, sub))));
  PT_UI.mode = mode;
  PT_UI.kl = h("aside", { class: "pt-kl card", "aria-live": "polite", "aria-label": "Kết luận" });
  PT_UI.xem = null; PT_UI.th = null; PT_UI.phi = null;
  // Lần đầu (chưa có năm sinh) mở bước 1; đã điền rồi thì mở thẳng kết quả.
  PT_UI.open = new Set([PT.nguoi[0].nam ? 5 : 1]);
  ptHeadWatch();
  ptPut(box, h("section", { class: "pt pt-flow", "data-gloss-group": "Phong thủy" }, mode,
    h("div", { class: "pt-cols" }, PT_UI.kl, h("ol", { class: "pt-steps" }, ...Object.values(steps).map((x) => x.el))),
    h("p", { class: "hint pt-foot", "data-gloss-scan": "" },
      "Xét theo Bát Trạch của Dương Trạch Thập Thư. Trang chỉ kể điều sách nói, không cộng điểm, không thay cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu.")));
  ptStep1();
  ptHouse();
  ptStep4();
  ptOpenPaint();
  ptKetLuan();
}

const PT_UI = { steps: null, mode: null, ring: null, open: new Set(), pick: {} };
const PT_STEP_NAME = ["", "Người ở", "Hướng nhà", "Trong và ngoài nhà", "Thời vận", "Tổng hợp và cách sửa"];

// Một bước: đầu bước là nút bấm (số, tên, dòng tóm tắt); thân bước gập lại khi không dùng.
function ptStep(n, title, lead) {
  const body = h("div", { class: "pt-step-body" });
  const sum = h("span", { class: "pt-stage-sum" });
  const head = h("button", { type: "button", class: "pt-stage-h", "aria-expanded": "false", onclick: () => ptToggle(n) },
    h("span", { class: "pt-num serif", "aria-hidden": "true" }, String(n)),
    h("span", { class: "pt-stage-t" }, h("span", { class: "serif pt-stage-name" }, title), sum),
    h("span", { class: "pt-chev", "aria-hidden": "true" }));
  const wrap = h("div", { class: "pt-stage-in" }, h("p", { class: "hint pt-lead", "data-gloss-scan": "" }, lead), body,
    n < 5 ? h("button", { type: "button", class: "ghost small pt-next", onclick: () => ptToggle(n + 1, true) }, `Tiếp: ${PT_STEP_NAME[n + 1]}`) : null);
  const el = h("li", { class: "pt-stage card", "data-step": String(n) }, h("h2", { class: "pt-stage-hh" }, head), wrap);
  return { el, body, sum, head, wrap };
}

// Mở hoặc gập một bước. only = true: gập các bước khác rồi cuộn tới bước này.
function ptToggle(n, only) {
  if (only) { PT_UI.open.clear(); PT_UI.open.add(n); }
  else if (PT_UI.open.has(n)) PT_UI.open.delete(n); else PT_UI.open.add(n);
  ptOpenPaint();
  if (only) PT_UI.steps[`s${n}`].el.scrollIntoView({ block: "start", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
}
// Đầu trang dính ở mép trên, cao thấp tùy cỡ chữ và bề ngang. Ghi chiều cao vào --head-h (bảng giải thích lá số cũng dùng)
// để chỗ cuộn tới và thẻ Kết luận không nằm dưới đầu trang.
let ptHeadObs = null;
function ptHeadWatch() {
  const head = $("top");
  if (!head) return;
  const set = () => document.documentElement.style.setProperty("--head-h", `${head.offsetHeight}px`);
  set();
  if (!ptHeadObs && window.ResizeObserver) { ptHeadObs = new ResizeObserver(set); ptHeadObs.observe(head); }
}
function ptOpenPaint() {
  if (!PT_UI.steps) return;
  Object.values(PT_UI.steps).forEach((x, i) => {
    const on = PT_UI.open.has(i + 1);
    x.wrap.hidden = !on;
    x.head.setAttribute("aria-expanded", String(on));
    x.el.classList.toggle("open", on);
  });
  postHeight();
}

// Cụm nút chọn một tấm: mỗi lựa chọn một nút riêng, chỉ tấm đang chọn hiện ra. defs: [{k, t, n, el}], n là số hoặc phần tử đếm.
function ptPanels(name, label, defs, first) {
  defs = defs.filter(Boolean);
  const has = (k) => defs.some((d) => d.k === k);
  let cur = has(PT_UI.pick[name]) ? PT_UI.pick[name] : has(first) ? first : defs[0].k;
  const bar = h("div", { class: "pt-pick", role: "group", "aria-label": label });
  const paint = () => {
    for (const b of bar.children) b.setAttribute("aria-pressed", String(b.dataset.k === cur));
    for (const d of defs) d.el.hidden = d.k !== cur;
  };
  const set = (k) => {
    if (!has(k)) return;
    const dir = defs.findIndex((d) => d.k === k) - defs.findIndex((d) => d.k === cur);
    cur = k; PT_UI.pick[name] = k; paint(); postHeight();
    // Tấm mới hiện dần, trượt theo hướng nút (chuyen-canh.js).
    if (dir && window.khkChuyen) window.khkChuyen.the(defs.find((d) => d.k === k).el, dir);
  };
  for (const d of defs) {
    const n = d.n instanceof Node ? d.n : d.n ? h("span", { class: "pt-count" }, String(d.n)) : null;
    bar.append(h("button", { type: "button", "data-k": d.k, onclick: () => set(d.k) }, d.t, n));
    d.el.classList.add("pt-panel");
  }
  paint();
  return { el: h("div", { class: "pt-picks" }, bar, ...defs.map((d) => d.el)), set };
}

// Dòng tóm tắt ở đầu mỗi bước: đủ để biết đã điền gì mà không phải mở ra.
function ptSums() {
  const S = PT_UI.steps;
  if (!S) return;
  const c = ptCan(), can = PT.mode === "chon" ? `Căn ${PT.i + 1} · ` : "";
  const two = ptMenh.filter(Boolean);
  S.s1.sum.textContent = ptMenh[0]
    ? PT.nguoi.map((p, i) => (ptMenh[i] ? `${i === 0 ? "Chủ nhà" : "Người thứ hai"} ${p.nam} · ${ptMenh[i].menh.vi}` : null)).filter(Boolean).join(" · ")
      + (two.length === 2 && two[0].menh.group !== two[1].menh.group ? " (khác nhóm)" : "")
    : "Chưa có năm sinh";
  S.s2.sum.textContent = `${can}${c.kieu === "cc" ? "Chung cư" : "Nhà đất"} · ${ptDeg(c[ptMainKey(c)])}${PT_UI.th ? ` · ${PT_UI.th.goi}` : ""}`;
  const cho = [c.kieu !== "cc" && c.cua ? `Cửa ${PT_PHUONG[c.cua]}` : null, c.bep ? `Bếp ${PT_PHUONG[c.bep]}` : null, c.phong ? `Phòng ngủ ${PT_PHUONG[c.phong]}` : null].filter(Boolean);
  const n = c.the_dat.length + c.noi_hinh.length + (c.the_nuoc || []).length;
  S.s3.sum.textContent = can + ([...cho, n ? `đã chọn ${n} điều` : null].filter(Boolean).join(" · ") || "Chưa chọn gì");
  const v = PT_UI.van;
  S.s4.sum.textContent = v ? `${PT_UI.y} · vận ${v.van.so} ${v.van.sao} · sao năm ${v.nien.sao}${PT_UI.phi ? ` · nhà xây vận ${PT_UI.phi.van.so}` : ""}` : "";
  const res = PT_UI.xem;
  S.s5.sum.textContent = !res ? "Cần năm sinh của chủ nhà"
    : res.length > 1 ? `So ${res.length} căn`
    : `${res[0].dem.ky} điều kỵ · ${res[0].cai_tao.length + (res[0].boi_mach || []).length} cách sửa · ${res[0].dem.hop} điều hợp`;
}

// Thẻ kết luận: tọa hướng, cung chủ nhà, ba con số và vài điều nên xem trước. Chạm một điều để mở đúng dòng ở bước 5.
function ptKetLuan() {
  const box = PT_UI.kl;
  if (!box) return;
  const res = PT_UI.xem, chu = ptMenh[0];
  const lbl = (t) => h("span", { class: "lbl" }, t);
  if (!chu || !res) return ptPut(box, lbl("Kết luận"), h("p", { class: "hint" }, "Điền năm sinh của chủ nhà ở bước 1 để có kết luận."));
  const i = res.length > 1 ? Math.min(PT.i, res.length - 1) : 0, r = res[i];
  const tile = (cls, n, t) => h("span", { class: `pt-kl-n ${cls}` }, h("b", {}, String(n)), h("small", {}, t));
  const pick = (k, max) => r.muc.filter((m) => m.loai === k).slice(0, max).map((m, j) => {
    const f = ptFixFor(r, m);
    return h("li", {}, h("button", { type: "button", class: `pt-kl-i ${k}`, onclick: () => ptGoto(i, k, j) },
      h("span", { class: "pt-kl-t" }, ptMucText(m).title), h("em", {}, f.sua.length + f.boi.length ? "có cách sửa" : "xem")));
  });
  const top = [...pick("ky", 3), ...pick("hop", 1)];
  ptPut(box,
    lbl(res.length > 1 ? `Kết luận · căn ${i + 1}` : "Kết luận"),
    h("h2", { class: "serif pt-kl-goi" }, r.toa_huong.goi),
    h("p", { class: "pt-kl-sub" }, `Chủ nhà cung ${chu.menh.vi} `, h("span", { lang: "zh-Hant" }, chu.menh.gua), ` · ${chu.menh.group_vi}`,
      PT_UI.van ? ` · năm ${PT_UI.y} vận ${PT_UI.van.van.so}` : ""),
    h("div", { class: "pt-kl-ns" }, tile("ky", r.dem.ky, "điều kỵ"), tile("sua", r.cai_tao.length + (r.boi_mach || []).length, "cách sửa"), tile("hop", r.dem.hop, "điều hợp")),
    top.length ? h("ul", { class: "pt-kl-top" }, top) : h("p", { class: "hint" }, "Chọn cửa, bếp, phòng hoặc bấm vài điều ở bước 3 để có kết quả."),
    h("button", { type: "button", class: "small pt-kl-go", onclick: () => ptToggle(5, true) }, "Xem đủ kết quả"));
}

// Mở bước 5 ở đúng nhóm và đúng dòng.
function ptGoto(i, k, j) {
  PT_UI.open.add(5);
  ptOpenPaint();
  const sh = (PT_UI.sheets || [])[i];
  if (!sh) return;
  if (sh.host && sh.host.tagName === "DETAILS") sh.host.open = true;
  sh.set(k);
  const row = sh.rows[k][j];
  if (!row) return;
  row.open = true;
  postHeight();
  // Cuộn tới đầu dòng: dòng đã mở thường cao hơn màn hình, canh giữa thì tên dòng trôi mất.
  row.scrollIntoView({ block: "start", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
}

function ptMode(k) {
  PT.mode = k;
  if (k === "o") PT.i = 0;
  ptSave();
  for (const b of PT_UI.mode.children) b.setAttribute("aria-pressed", String(b.dataset.m === k));
  ptHouse();
}

// ---------- Bước 1: người ở ----------
function ptStep1() {
  const { body } = PT_UI.steps.s1;
  const rows = h("div", { class: "pt-people" });
  const out = h("div", { class: "pt-out", "aria-live": "polite" });
  const draw = () => {
    rows.replaceChildren(...PT.nguoi.map((p, i) => ptPerson(p, i, go)),
      PT.nguoi.length < 2
        ? h("button", { type: "button", class: "pt-add", onclick: () => { PT.nguoi.push({ nam: "", gioi: PT.nguoi[0].gioi === "nam" ? "nu" : "nam" }); ptSave(); draw(); go(); } }, "+ Thêm vợ hoặc chồng")
        : h("button", { type: "button", class: "pt-add", onclick: () => { PT.nguoi.length = 1; ptMenh.length = 1; ptSave(); draw(); go(); } }, "Bỏ người thứ hai"));
  };
  const go = async () => {
    clearTimeout(ptTimer);
    ptTimer = setTimeout(async () => {
      ptMenh.length = 0; ptNH = null;
      for (const p of PT.nguoi) {
        const y = Number(p.nam), gioi = p.gioi;
        if (!Number.isInteger(y) || String(p.nam).length !== 4) { ptMenh.push(null); continue; }
        const r = await ptApi("api/bat-trach", { year: y, gender: gioi });
        ptMenh.push(r.ok ? r : null);
      }
      const chu = ptMenh[0];
      if (chu) {
        const r = await ptApi("api/phong-thuy", { action: "ngu_hanh", cung: chu.menh.gua });
        ptNH = r.ok ? r : null;
      }
      ptStep1Out(out);
      ptRefresh();
    }, 300);
  };
  draw();
  ptPut(body, rows, out);
  go();
}

function ptPerson(p, i, go) {
  const num = h("input", { type: "number", inputmode: "numeric", min: "1900", max: "2100", step: "1", value: p.nam || "", placeholder: "1990",
    "aria-label": `Năm sinh âm lịch người ${i + 1}` });
  const seg = h("div", { class: "pt-seg", role: "group", "aria-label": "Giới tính" });
  const paint = () => { for (const b of seg.children) b.setAttribute("aria-pressed", String(b.dataset.g === p.gioi)); };
  for (const [g, t] of [["nam", "Nam"], ["nu", "Nữ"]]) {
    seg.append(h("button", { type: "button", "data-g": g, onclick: () => { p.gioi = g; paint(); ptSave(); go(); } }, t));
  }
  paint();
  num.addEventListener("input", () => { p.nam = num.value; ptSave(); go(); });
  return h("div", { class: "pt-fields" },
    h("label", { class: "row" }, h("span", {}, i === 0 ? "Chủ nhà, năm sinh âm lịch" : "Người thứ hai, năm sinh âm lịch"), num), seg);
}

function ptStep1Out(out) {
  if (!ptMenh[0]) { ptSums(); return ptPut(out, h("p", { class: "hint" }, "Gõ năm sinh âm lịch của chủ nhà, đủ 4 số.")); }
  const tag = (r, i) => {
    const m = r.menh;
    return h("div", { class: "pt-menh" },
      h("span", { class: "lbl" }, i === 0 ? "Chủ nhà" : "Người thứ hai"),
      h("b", { class: "serif" }, h("span", { "data-gloss": "Cung mệnh" }, "Cung"), ` ${m.vi} `, h("span", { lang: "zh-Hant", class: "hanzi-big" }, m.gua)),
      h("small", {}, h("span", { "data-gloss": m.group_vi }, m.group_vi), ` · ${m.ganzhi_vi}`),
      ptNH && i === 0 ? h("small", {}, "Hành của cung: ", h("span", { class: `el-${PT_HANH[ptNH.hanh]}`, "data-gloss": "Ngũ hành" }, PT_HANH[ptNH.hanh])) : null);
  };
  const two = ptMenh.filter(Boolean);
  const khac = two.length === 2 && two[0].menh.group !== two[1].menh.group;
  ptPut(out, 
    h("div", { class: "pt-menhs" }, ...ptMenh.map((r, i) => (r ? tag(r, i) : null))),
    khac ? h("p", { class: "pt-warn", "data-gloss-scan": "" }, "Hai người khác nhóm. Sách lấy cung người chồng làm chính, và chỉ cách chia gian cho vợ ở bước 5.") : null,
    h("details", { class: "pt-more", open: "" }, h("summary", {}, "Tám phương của chủ nhà"),
      renderBatTrach(ptMenh[0])),
    ptNH ? ptNguHanh(ptNH) : null);
  ptSums();
  postHeight();
}

// Lớp ngũ hành: sao hành gì rơi vào phương hành gì, bài 五行生剋訣 nói sao.
function ptNguHanh(r) {
  return h("details", { class: "pt-more" }, h("summary", {}, "Ngũ hành của tám phương"),
    h("p", { class: "hint", "data-gloss-scan": "" }, "Mỗi sao có một hành, mỗi phương cũng có một hành. Sao và phương sinh nhau thì sách cho là tốt hơn, khắc nhau thì kém đi."),
    h("ul", { class: "pt-nh" }, r.phuong.map((x) => h("li", { class: x.sao.tot ? "tot" : "xau" },
      h("span", { class: "pt-nh-p" }, `${x.phuong} · ${x.vi}`),
      h("b", { "data-gloss": ptSaoGloss(x.sao.vi) }, x.sao.vi),
      h("span", { class: "pt-nh-r" },
        h("span", { class: `el-${x.sao.hanh_vi}` }, x.sao.hanh_vi), " vào ", h("span", { class: `el-${x.hanh_cung_vi}` }, x.hanh_cung_vi),
        h("small", {}, x.quan_he_vi)),
      x.sach ? h("small", { class: "pt-nh-s" }, `${PT_KET[x.sach.ket] || ""}. ${x.sach.dich}`) : h("small", { class: "pt-nh-s" }, "Bài này không nói riêng cho Phục Vị.")))));
}

// ---------- Căn nhà: chọn căn (lối Đang chọn nhà), bước 2 và 3 ----------
function ptHouse() {
  ptStep2();
  ptStep3();
  ptRefresh();
}

function ptHouseBar() {
  if (PT.mode !== "chon") return null;
  const bar = h("div", { class: "pt-houses", role: "group", "aria-label": "Căn đang điền" });
  PT.can.forEach((c, i) => bar.append(h("button", { type: "button", "aria-pressed": String(i === PT.i), onclick: () => { PT.i = i; ptSave(); ptHouse(); } }, `Căn ${i + 1}`)));
  if (PT.can.length < PT_MAX_CAN) {
    bar.append(h("button", { type: "button", class: "pt-house-add", onclick: () => {
      const cur = ptCan();
      PT.can.push({ kieu: cur.kieu, lay: cur.lay, ban_cong: cur.ban_cong, huong: cur.huong, cua: "", bep: "", phong: "", xay: "", the_dat: [], noi_hinh: [], the_nuoc: [] });
      PT.i = PT.can.length - 1; ptSave(); ptHouse();
    } }, "+ Thêm căn"));
  }
  if (PT.can.length > 1) {
    bar.append(h("button", { type: "button", class: "pt-house-del", onclick: () => {
      PT.can.splice(PT.i, 1); PT.i = Math.max(0, PT.i - 1); ptSave(); ptHouse();
    } }, `Bỏ căn ${PT.i + 1}`));
  }
  return bar;
}

function ptStep2() {
  const { body } = PT_UI.steps.s2;
  const c = ptCan();
  const mk = ptMainKey(c);
  let d = Number(c[mk]);
  if (c[mk] === "" || !Number.isFinite(d)) d = 180;
  const ring = ptRing();
  PT_UI.ring = ring;
  const num = h("input", { type: "number", inputmode: "decimal", min: "0", max: "359.9", step: "0.5", value: String(d), "aria-label": "Độ la bàn của hướng" });
  const slide = h("input", { type: "range", class: "pt-range", min: "0", max: "359.5", step: "0.5", value: String(d), "aria-label": "Xoay hướng" });
  const out = h("div", { class: "pt-out", "aria-live": "polite" });
  PT_UI.out2 = out;
  const draw = (v, from) => {
    d = ((v % 360) + 360) % 360;
    if (from !== num) num.value = String(d);
    if (from !== slide) slide.value = String(d);
    const hs = ptSonAt(d), ts = ptSonAt((d + 180) % 360);
    ring.set(d, hs.han, ts.han);
    c[mk] = d; ptSave();
    clearTimeout(PT_UI.t2);
    PT_UI.t2 = setTimeout(() => { ptStep2Out(d, out); ptRefresh(true); }, 220);
  };
  num.addEventListener("input", () => { if (num.value !== "" && Number.isFinite(Number(num.value))) draw(Number(num.value), num); });
  slide.addEventListener("input", () => draw(Number(slide.value), slide));
  const comp = ptCompassBtn((deg) => draw(Math.round(deg * 2) / 2, null));
  const cc = c.kieu === "cc";
  const lbl = !cc ? "Độ la bàn của hướng cửa chính" : mk === "ban_cong" ? "Độ la bàn của hướng ban công" : "Độ la bàn của hướng cửa căn hộ";
  ptPut(body, ptHouseBar() || "", ptKieuBar(c),
    h("div", { class: "pt-toa" },
      h("div", { class: "pt-ring-box" }, ring.svg),
      h("div", { class: "pt-side" },
        h("label", { class: "row" }, h("span", {}, lbl), num),
        slide, comp, cc ? ptPhu(c, mk) : null, out)));
  draw(d, null);
}

// Nhà đất hay chung cư: mỗi lựa chọn một nút. Chung cư đo hướng cửa căn hộ (đứng trong nhà nhìn ra cửa).
function ptKieuBar(c) {
  const kieu = (k) => { c.kieu = k; if (k === "cc") c.cua = ""; else c.lay = "cua"; ptSave(); ptHouse(); };
  const lay = (k) => {
    // Lần đầu chọn ban công: tạm lấy phía đối diện cửa căn hộ (căn hộ thường có cửa và ban công hai đầu), rồi đo lại.
    if (k === "ban_cong" && c.ban_cong === "") c.ban_cong = (Number(c.huong) + 180) % 360;
    c.lay = k; ptSave(); ptHouse();
  };
  const btn = (on, f, txt) => h("button", { type: "button", "aria-pressed": String(on), onclick: f }, txt);
  return h("div", { class: "pt-kieu-box" },
    h("div", { class: "pt-houses pt-kieu", role: "group", "aria-label": "Loại nhà" },
      btn(c.kieu !== "cc", () => kieu("nha"), "Nhà đất"), btn(c.kieu === "cc", () => kieu("cc"), "Chung cư")),
    c.kieu === "cc" ? h("div", { class: "pt-houses pt-kieu", role: "group", "aria-label": "Tính theo" },
      btn(c.lay !== "ban_cong", () => lay("cua"), "Theo cửa căn hộ"), btn(c.lay === "ban_cong", () => lay("ban_cong"), "Theo ban công")) : null,
    c.kieu === "cc" ? h("p", { class: "hint", "data-gloss-scan": "" }, c.lay === "ban_cong"
      ? "Ban công là chỗ đón nắng gió, coi như cửa của căn hộ. Sách không nói về chung cư; đây là cách hiểu cho nhà ngày nay (suy luận). Đo khi đứng trong phòng khách nhìn ra ban công."
      : "Sách xét theo cửa, nên mặc định tính theo cửa căn hộ. Đo khi đứng trong nhà nhìn ra cửa.") : null);
}

// Chung cư: ô đo hướng còn lại (ban công hoặc cửa căn hộ) để bước 5 ghi đối chiếu.
function ptPhu(c, mk) {
  const k = mk === "ban_cong" ? "huong" : "ban_cong";
  const inp = h("input", { type: "number", inputmode: "decimal", min: "0", max: "359.9", step: "0.5", value: c[k] === "" ? "" : String(c[k]),
    placeholder: "chưa đo", "aria-label": k === "huong" ? "Độ la bàn của hướng cửa căn hộ" : "Độ la bàn của hướng ban công" });
  inp.addEventListener("input", () => {
    const v = Number(inp.value);
    const ok = inp.value !== "" && Number.isFinite(v) && v >= 0 && v < 360;
    if (ok) c[k] = v; else if (k === "ban_cong") c[k] = "";
    ptSave(); ptRefresh(true);
  });
  return h("label", { class: "row pt-bc" }, h("span", {}, k === "huong" ? "Hướng cửa căn hộ (để đối chiếu)" : "Hướng ban công hoặc cửa sổ lớn phòng khách (để đối chiếu)"), inp);
}

// La bàn điện thoại (nếu máy có). Lấy trung bình vài giây, vẫn nên đo lại bằng la bàn thật.
function ptCompassBtn(done) {
  if (!("DeviceOrientationEvent" in window) || !matchMedia("(pointer: coarse)").matches) return null;
  const note = h("small", { class: "pt-comp-note" });
  const btn = h("button", { type: "button", class: "pt-comp", onclick: async () => {
    try {
      if (typeof DeviceOrientationEvent.requestPermission === "function" && (await DeviceOrientationEvent.requestPermission()) !== "granted") {
        note.textContent = "Máy chưa cho phép đọc la bàn."; return;
      }
    } catch { note.textContent = "Máy chưa cho phép đọc la bàn."; return; }
    note.textContent = "Giữ máy nằm ngang, đầu máy chỉ ra cửa…";
    let sx = 0, sy = 0, n = 0;
    const ev = "ondeviceorientationabsolute" in window ? "deviceorientationabsolute" : "deviceorientation";
    const on = (e) => {
      const deg = typeof e.webkitCompassHeading === "number" ? e.webkitCompassHeading : e.absolute && e.alpha !== null ? 360 - e.alpha : null;
      if (deg === null) return;
      sx += Math.cos(deg * Math.PI / 180); sy += Math.sin(deg * Math.PI / 180); n++;
    };
    window.addEventListener(ev, on);
    setTimeout(() => {
      window.removeEventListener(ev, on);
      if (!n) { note.textContent = "Máy này không đọc được la bàn. Gõ số đo bằng tay."; return; }
      const deg = ((Math.atan2(sy, sx) * 180 / Math.PI) + 360) % 360;
      note.textContent = `Điện thoại đọc được ${ptDeg(Math.round(deg * 2) / 2)}. Số từ điện thoại có thể lệch vài độ, nên đo lại bằng la bàn thật.`;
      done(deg);
    }, 2500);
  } }, "Lấy số từ la bàn điện thoại");
  return h("div", { class: "pt-comp-box" }, btn, note);
}

async function ptStep2Out(d, out) {
  const r = await ptApi("api/phong-thuy", { action: "toa_huong", huong: d });
  if (!r.ok) return showError(out, r);
  PT_UI.th = r;
  const lech = (x) => {
    const v = Math.abs(x.lech);
    if (v < 0.25) return "đúng tâm sơn";
    return `lệch ${ptDeg(v)} về phía ${x.ke.vi}` + (v >= 6 ? " (sát ranh, nên đo lại)" : "");
  };
  const ring = ptNH ? Object.fromEntries(ptNH.phuong.map((x) => [x.cung, x.sao])) : null;
  if (PT_UI.ring) PT_UI.ring.mark(ring ? Object.fromEntries(Object.entries(ring).map(([q, st]) => [q, st.tot])) : null);
  const star = (q) => (ring ? h("span", { class: `pt-star ${ring[q].tot ? "tot" : "xau"}`, "data-gloss": ptSaoGloss(ring[q].vi) }, ring[q].vi) : null);
  const side = (lbl, x, cls) => h("div", { class: `pt-dir ${cls}` },
    h("span", { class: "lbl" }, lbl),
    h("b", { class: "serif" }, h("span", { class: "hanzi-big" }, x.han), ` ${x.vi}`),
    h("small", {}, `${x.phuong} · quái ${x.que_vi}`),
    star(x.que),
    h("small", {}, lech(x)));
  const cc = ptCan().kieu === "cc", bc = ptMainKey(ptCan()) === "ban_cong";
  ptPut(out, 
    h("h3", { class: "serif pt-goi", "data-gloss-scan": "" }, r.goi),
    h("div", { class: "pt-dirs" }, side(bc ? "Hướng (ban công)" : cc ? "Hướng (cửa căn hộ)" : "Hướng (mặt nhà)", r.huong, "h"), side(cc ? "Tọa (phía sau)" : "Tọa (lưng nhà)", r.toa, "t")),
    ring ? null : h("p", { class: "hint" }, "Điền năm sinh ở bước 1 để biết mặt nhà và lưng nhà rơi vào sao nào."),
    ptNotes(r.ghi_chu));
  ptSums();
  postHeight();
}

// ---------- Bước 3: cửa, bếp, phòng; thế đất; trong nhà ----------
function ptStep3() {
  const { body } = PT_UI.steps.s3;
  const c = ptCan();
  const sel = (k, label, first) => {
    const s = h("select", { "aria-label": label, "data-k": k });
    const fill = () => {
      const ring = ptNH ? Object.fromEntries(ptNH.phuong.map((x) => [x.cung, x.sao])) : null;
      s.replaceChildren(h("option", { value: "" }, first),
        ...PT_CUNG.map((g) => h("option", { value: g }, `${PT_PHUONG[g]} (${PT_CUNG_VI[g]})` + (ring ? ` · ${ring[g].vi}` : ""))));
      s.value = c[k] || "";
    };
    fill();
    s.addEventListener("change", () => { c[k] = s.value; ptSave(); ptRefresh(); });
    PT_UI.fills.push(fill);
    return h("label", { class: "row" }, h("span", {}, label), s);
  };
  PT_UI.fills = [];
  const checks = (data, key, title, lead) => {
    const set = new Set((c[key] || []).filter((x) => data.muc.some((m) => m.id === x)));
    const n = h("span", { class: "pt-count" });
    const groups = [];
    const paint = () => {
      c[key] = [...set]; ptSave();
      if (key === "the_dat") ptSet("dat", c[key].join(","));
      if (key !== "noi_hinh" && PT_UI.boiPaint) PT_UI.boiPaint();
      n.textContent = set.size ? String(set.size) : "";
      for (const b of box.querySelectorAll(".pt-dat-item")) b.setAttribute("aria-pressed", String(set.has(b.dataset.id)));
      for (const g of groups) { const k = g.ids.filter((x) => set.has(x)).length; g.n.textContent = k ? `đã chọn ${k}` : `${g.ids.length} điều`; }
    };
    // Mỗi điều là một nút nhỏ; bấm chọn thì nút nở ra, hiện câu sách và lời dịch.
    const item = (m) => h("button", { type: "button", class: `pt-dat-item ${m.loai}`, "data-id": m.id, "aria-pressed": "false",
      onclick: () => { if (set.has(m.id)) set.delete(m.id); else set.add(m.id); paint(); ptRefresh(); } },
      h("span", { class: "pt-dat-viec" }, m.viec),
      h("span", { class: "pt-dat-sach" }, h("small", { class: "pt-dat-tag" }, data.loai[m.loai]), h("span", { lang: "zh-Hant", class: "pt-dat-han" }, m.han)),
      h("small", { class: "pt-dat-dich" }, m.dich));
    // Nhóm đầu và nhóm đã có lựa chọn mở sẵn, các nhóm khác gập.
    const box = h("div", { role: "group", "aria-label": title }, h("p", { class: "hint" }, lead), ...data.nhom.map((g, gi) => {
      const ms = data.muc.filter((m) => m.nhom === g.key), gn = h("small", { class: "pt-count" });
      groups.push({ ids: ms.map((m) => m.id), n: gn });
      return h("details", { class: "pt-dat-g", open: gi === 0 || ms.some((m) => set.has(m.id)) ? "" : null },
        h("summary", {}, h("span", { class: "serif" }, g.ten), gn), g.ghi ? h("p", { class: "hint" }, g.ghi) : null,
        h("div", { class: "pt-dat-list" }, ms.map(item)));
    }));
    paint();
    return { el: box, n };
  };
  const dat = checks(ptDat, "the_dat", "Quanh nhà", "Bấm những điều đúng với quanh nhà. Trước, sau, trái, phải tính khi đứng trong nhà nhìn ra cửa chính.");
  const noi = checks(ptNoi, "noi_hinh", "Trong nhà", "Bấm những điều đúng với bên trong căn nhà.");
  const nuoc = checks(ptNuoc, "the_nuoc", "Sông, rạch, kênh quanh nhà", "Dành cho nhà ở đồng bằng, gần sông rạch. Bấm những điều đúng với dòng nước quanh nhà. Theo Thủy Long Kinh.");
  const boi = ptBoiMach(c);
  const thuoc = ptThuoc();
  ptPut(body,
    PT.mode === "chon" ? h("p", { class: "pt-for" }, `Đang điền cho căn ${PT.i + 1}`) : "",
    h("div", { class: "pt-places" },
      c.kieu === "cc" ? null : sel("cua", "Cửa chính ở phương", "Ở mặt tiền (theo hướng nhà)"),
      sel("bep", "Bếp ở phương", "Chưa biết"),
      sel("phong", "Phòng ngủ ở phương", "Chưa biết")),
    h("details", { class: "pt-notes" }, h("summary", {}, "Cách tính phương, thước cửa"),
      h("p", { class: "hint", "data-gloss-scan": "" }, "Phương tính từ giữa nhà nhìn ra. Sách không nói đứng ở đâu để đo; đây là cách hiểu của KHK. Chung cư lấy cửa căn hộ làm cửa chính (suy luận): sách không nói về chung cư."),
      h("p", { class: "hint", "data-gloss-scan": "" }, "Kích thước cửa: đo ở nút Thước cửa. Sách tính theo thước thợ, không ghi ra cm.")),
    ptPanels("b3", "Phần cần xem", [
      { k: "the_dat", t: "Quanh nhà", n: dat.n, el: dat.el }, { k: "noi_hinh", t: "Trong nhà", n: noi.n, el: noi.el },
      { k: "the_nuoc", t: "Sông, rạch", n: nuoc.n, el: nuoc.el }, { k: "boi", t: "Bồi bổ, giữ mạch", n: boi.n, el: boi.el },
      thuoc ? { k: "thuoc", t: "Thước cửa", el: thuoc } : null], "the_dat").el);
  postHeight();
}

// Bồi bổ và giữ mạch: tấm đọc, không bấm chọn. Câu dính tới điều đã bấm ở "Quanh nhà" và "Sông, rạch" đứng đầu nhóm, có nhãn.
function ptBoiSrc(m) {
  return `${m.nguon.vi}${m.quyen ? `, quyển ${m.quyen}` : ""}, ${m.muc_sach}${m.ban === 2 ? " · đã so hai bản" : ""}`;
}
// Một câu sách: gập còn tên, chạm mới hiện lời dịch, chữ Hán và nguồn.
function ptBoiItem(m, hit) {
  return h("li", { class: `pt-boi-item ${m.goc}${hit ? " hit" : ""}` }, h("details", { class: "pt-row" },
    h("summary", {}, h("b", {}, m.ten), hit ? h("span", { class: "pt-tag" }, "Liên quan nhà này") : null),
    h("p", {}, m.dich),
    m.nay ? h("p", { class: "pt-nay" }, h("em", {}, "Nhà ngày nay: "), m.nay) : null,
    h("small", { lang: "zh-Hant", class: "pt-dat-han" }, m.han),
    h("small", { class: "faint" }, ptBoiSrc(m), m.goc === "am" ? " · sách nói về mộ phần, chỉ lấy nguyên lý" : "")));
}
function ptBoiMach(c) {
  const d = ptBoi, t = d.truyen_thuyet;
  const cnt = h("span", { class: "pt-count" }), body = h("div", {});
  PT_UI.boiPaint = () => {
    const chon = new Set(c.the_dat), nuoc = new Set(c.the_nuoc || []);
    const isHit = (m) => m.the_dat.some((x) => chon.has(x)) || m.the_nuoc.some((x) => nuoc.has(x));
    const n = d.muc.filter(isHit).length;
    cnt.textContent = n ? String(n) : "";
    cnt.title = n ? `${n} câu liên quan` : "";
    body.replaceChildren(...d.nhom.map((g) => {
      const ms = d.muc.filter((m) => m.nhom === g.key).sort((a, b) => isHit(b) - isHit(a)), k = ms.filter(isHit).length;
      return h("details", { class: "pt-dat-g", open: k ? "" : null },
        h("summary", {}, h("span", { class: "serif" }, g.ten), h("small", { class: "pt-count" }, k ? `${k} câu liên quan` : `${ms.length} câu`)),
        g.ghi ? h("p", { class: "hint" }, g.ghi) : null,
        h("ul", { class: "pt-fix pt-boi-list" }, ms.map((m) => ptBoiItem(m, isHit(m)))));
    }));
    if (typeof glossScan === "function" && det.dataset.glossDone) glossScan(body, new Set());
  };
  // Tên tấm ("Bồi bổ và giữ mạch ") nằm trên nút của cụm nút ở bước 3.
  const det = h("div", { class: "pt-boi", role: "group", "aria-label": "Bồi bổ và giữ mạch ".trim(), "data-gloss-scan": "" },
    h("p", { class: "hint" }, "Sách cổ nói gì về việc sửa thế đất: làm được gì, chỗ nào không sửa được, điều gì làm đứt mạch."),
    body,
    // Quét chú giải riêng: "đứt mạch", "mạch đất" ở trên là tên khác của Long mạch, đã gạch chấm lần đầu,
    // nên nếu chung một vùng thì chữ "long mạch" ở nhóm truyền thuyết không còn chạm được.
    h("details", { class: "pt-more pt-tuc", "data-gloss-scan": "" },
      h("summary", {}, "Trấn yểm, khai mở long mạch ", h("span", { class: "pt-tag tuc" }, t.nhan)),
      h("p", { class: "hint" }, "Những chuyện dưới đây hay được nhắc, nhưng sách KHK đã đọc không dạy cách làm. Ghi lại để biết, không phải lời sách."),
      h("ul", { class: "pt-fix pt-tuc-list" }, t.muc.map((x) => h("li", {},
        h("b", {}, x.ten, " ", h("span", { lang: "zh-Hant", class: "pt-dat-han" }, x.han)),
        h("p", {}, x.ke),
        h("small", {}, h("em", {}, "Sách: "), x.sach),
        h("small", {}, h("em", {}, "Lưu ý: "), x.luu_y))))),
    ptNotes(d.ghi_chu));
  PT_UI.boiPaint();
  return { el: det, n: cnt };
}

// ---------- Thước cửa (Thước Lỗ Ban) ----------
// Theo Lỗ Ban Kinh: thước dài 1 thước 4 tấc 4 phân thước thợ, 8 cung, mỗi cung 1 tấc 8 phân. Sách không ghi thước thợ
// dài bao nhiêu cm: nhập cm thì người dùng tự cho độ dài thước thợ; trang không chọn sẵn. Thước đang bán: nhãn tục lệ.
function ptThuoc() {
  const d = ptTlb;
  if (!d) return null;
  let don = ptGet("tlb_don", "cm") === "tac" ? "tac" : "cm";
  const so = h("input", { type: "number", inputmode: "decimal", min: "0.1", step: "0.1", value: ptGet("tlb_so", ""), "aria-label": "Số đo" });
  const tho = h("input", { type: "number", inputmode: "decimal", min: "20", max: "40", step: "0.1", value: ptGet("tlb_tho", ""),
    placeholder: "ví dụ 28,5", "aria-label": "Một thước thợ dài (cm)" });
  const soLbl = h("span", {}), thoRow = h("label", { class: "row" }, h("span", {}, "Một thước thợ dài (cm)"), tho);
  const out = h("div", { class: "pt-out", "aria-live": "polite" });
  const bar = h("div", { class: "pt-pick", role: "group", "aria-label": "Đơn vị" });
  const paint = () => {
    for (const b of bar.children) b.setAttribute("aria-pressed", String(b.dataset.k === don));
    soLbl.textContent = don === "cm" ? "Số đo (cm)" : "Số đo (tấc thước thợ)";
    thoRow.hidden = don !== "cm";
  };
  for (const [k, t] of [["cm", "cm"], ["tac", "Tấc thước thợ"]]) {
    bar.append(h("button", { type: "button", "data-k": k, onclick: () => { don = k; ptSet("tlb_don", k); paint(); go(); } }, t));
  }
  const khoang = (x, cm) => (x ? `${x.cung}: ${cm && x.tu_cm !== undefined ? `${ptNum(x.tu_cm)}–${ptNum(x.den_cm)} cm` : `${ptNum(x.tu)}–${ptNum(x.den)} tấc`}` : null);
  const go = async () => {
    ptSet("tlb_so", so.value); ptSet("tlb_tho", tho.value);
    const v = Number(so.value), t = Number(tho.value);
    if (!(v > 0)) { out.replaceChildren(h("p", { class: "hint" }, "Nhập số đo để xem rơi vào cung nào.")); postHeight(); return; }
    if (don === "cm" && !(t >= 20 && t <= 40)) {
      out.replaceChildren(h("p", { class: "hint" }, "Nhập độ dài một thước thợ (20–40 cm). Sách không ghi số này, nên trang không chọn hộ."));
      postHeight(); return;
    }
    const r = await ptApi("api/phong-thuy", don === "cm" ? { action: "thuoc_lo_ban", cm: v, thuoc_tho_cm: t } : { action: "thuoc_lo_ban", tac: v });
    if (!r.ok) return showError(out, r);
    const cm = don === "cm", k = r.khoang;
    ptPut(out,
      h("div", { class: `pt-tlb-kq ${r.cung.tot ? "tot" : "xau"}` },
        h("span", { class: "lbl" }, "Rơi vào cung"),
        h("b", { class: "serif" }, h("span", { lang: "zh-Hant", class: "hanzi-big" }, r.cung.han), ` ${r.cung.vi}`),
        h("span", { class: `pt-star ${r.cung.tot ? "tot" : "xau"}` }, r.cung.tot ? "cung tốt" : "cung xấu"),
        h("p", {}, r.cung.nghia)),
      h("ul", { class: "pt-fix" },
        h("li", {}, h("span", {}, `Mặt sau: ${r.mat_sau.vi} `, h("span", { lang: "zh-Hant" }, r.mat_sau.han))),
        h("li", {}, `Áp bạch: rơi vào tấc thứ ${r.ap_bach.tac_thu % 10 || 10} của thước thợ, sao ${r.ap_bach.sao}${r.ap_bach.bach ? " (tốt)" : " (không phải sao Bạch)"}`),
        h("li", {}, `Cung này: ${khoang(k.hien_tai, cm)}`),
        k.tot_duoi ? h("li", {}, `Cung tốt gần nhất phía dưới: ${khoang(k.tot_duoi, cm)}`) : null,
        k.tot_tren ? h("li", {}, `Cung tốt gần nhất phía trên: ${khoang(k.tot_tren, cm)}`) : null),
      r.thuoc_nay ? h("details", { class: "pt-more pt-tuc" },
        h("summary", {}, "Trên các thước đang bán ", h("span", { class: "pt-tag tuc" }, r.thuoc_nay.nhan)),
        h("ul", { class: "pt-fix" }, r.thuoc_nay.muc.map((m) => h("li", {}, `Thước ${ptNum(m.cm)} cm, ${m.dung.toLowerCase()}: ${m.cung}`)))) : null,
      ptNotes(r.ghi_chu));
    postHeight();
  };
  let tm = 0;
  for (const i of [so, tho]) i.addEventListener("input", () => { clearTimeout(tm); tm = setTimeout(go, 400); });
  paint();
  const bang = h("details", { class: "pt-more", "data-gloss-scan": "" },
    h("summary", {}, "Tám cung và lời sách"),
    h("p", { class: "hint" }, `${d.do_dai.dich} (${d.do_dai.nguon})`),
    h("ul", { class: "pt-fix pt-boi-list" }, d.cung.map((c, i) => h("li", { class: `pt-boi-item ${c.tot ? "tot" : "xau"}` },
      h("details", { class: "pt-row" },
        h("summary", {}, h("b", {}, `${c.so}. ${c.vi} `, h("span", { lang: "zh-Hant", class: "pt-dat-han" }, c.han)),
          h("span", { class: "pt-tag" }, c.tot ? "tốt" : "xấu")),
        h("p", {}, c.nghia),
        h("small", { class: "faint" }, `Mặt sau: ${d.mat_sau[i].vi} `, h("span", { lang: "zh-Hant" }, d.mat_sau[i].han)),
        h("small", { lang: "zh-Hant", class: "pt-dat-han" }, c.lbk),
        h("small", { lang: "zh-Hant", class: "pt-dat-han" }, c.slqj))))),
    h("details", { class: "pt-more" }, h("summary", {}, "Chỗ các sách lệch nhau"),
      h("ul", { class: "pt-fix" }, d.doi_chieu.map((x) => h("li", {}, h("b", {}, `${x.chu_de}: `), x.chon, h("p", { class: "hint" }, x.ly_do))))),
    h("details", { class: "pt-more pt-tuc" },
      h("summary", {}, "Thước 52,2 / 42,9 / 38,8 cm ", h("span", { class: "pt-tag tuc" }, d.thuoc_nay.nhan)),
      h("ul", { class: "pt-fix" }, d.thuoc_nay.muc.map((m) => h("li", {}, h("b", {}, `${ptNum(m.cm)} cm: `), m.cung.join(", "),
        h("p", { class: "hint" }, m.so_sach))))));
  const box = h("div", { class: "pt-tlb", role: "group", "aria-label": "Thước cửa" },
    h("p", { class: "hint" }, `Đo lòng cửa, cửa sổ hay đồ dùng rồi xem số đo rơi vào cung nào trên Thước Lỗ Ban. Theo ${d.sach.join(", ")}.`),
    bar,
    h("div", { class: "pt-places" }, h("label", { class: "row" }, soLbl, so), thoRow),
    out, bang);
  go();
  return box;
}

// ---------- Bước 4: thời vận ----------
function ptStep4() {
  const { body } = PT_UI.steps.s4;
  const now = new Date().getFullYear();
  const num = h("input", { type: "number", inputmode: "numeric", min: "1504", max: "2400", step: "1", value: String(now), "aria-label": "Năm" });
  const out = h("div", { class: "pt-out", "aria-live": "polite" });
  const go = async () => {
    const y = Number(num.value);
    if (!Number.isInteger(y)) return;
    const r = await ptApi("api/phong-thuy", { action: "van", nam: y });
    if (!r.ok) return showError(out, r);
    PT_UI.van = r; PT_UI.y = y;
    // Chín vận của vòng 180 năm chứa năm này, vận đang xem sáng lên.
    const start = r.van.tu - (r.van.so - 1) * PT_VAN_YEARS;
    const strip = h("ol", { class: "pt-strip", "aria-label": "Chín vận" }, PT_SAO.map((s, i) => {
      const a = start + i * PT_VAN_YEARS;
      return h("li", { class: i + 1 === r.van.so ? "on" : null, "data-n": String(Math.floor(i / 3)) },
        h("b", {}, String(i + 1)), h("span", {}, s), h("small", {}, `${a}–${a + PT_VAN_YEARS - 1}`));
    }));
    PT_UI.vanOut = h("div", {});
    const van = h("div", {},
      h("h3", { class: "serif pt-goi" }, h("span", { "data-gloss": "Vận" }, `Vận ${r.van.so}`), `, sao ${r.van.sao}`),
      h("p", { class: "pt-sub" }, h("span", { "data-gloss": "Tam nguyên" }, r.nguyen.vi), ` ${r.nguyen.tu}–${r.nguyen.den} · vận ${r.van.so} từ ${r.van.tu} đến ${r.van.den}`),
      strip, h("p", { class: "legend pt-yuan" }, h("span", {}, "Vận 1–3 Thượng nguyên"), h("span", {}, "4–6 Trung nguyên"), h("span", {}, "7–9 Hạ nguyên")),
      ptVanLaGi(r, y, start),
      ptLinhChinh(r.linh_chinh), ptNotes(r.ghi_chu));
    const nien = h("section", { class: "pt-nien-box" },
        h("h3", { class: "serif pt-goi pt-nien-t" }, `Sao năm ${y}: ${r.nien.sao} vào giữa`),
        h("p", { class: "pt-sub", "data-gloss-scan": "" }, "Vận đổi 20 năm một lần, sao năm đổi mỗi năm. Hai thứ này khác nhau. Mỗi năm một trong chín sao vào ô giữa, tám sao còn lại xếp ra tám phương theo thứ tự cố định."),
        ptNien(r.nien), PT_UI.vanOut,
        h("p", { class: "hint" }, "Sao năm đổi ở Lập Xuân (khoảng 4/2 dương lịch), không đổi ở Tết."));
    const hk = h("div", {},
      ptPhiTinhBox(),
      h("p", { class: "hint" }, "Phần này dành cho người muốn xem sâu; kết luận ở bước 5 xét theo Bát Trạch."));
    ptPut(out,
      ptPanels("b4", "Phần cần xem", [{ k: "van", t: "Vận 20 năm", el: van }, { k: "nien", t: "Sao năm", el: nien }, { k: "hk", t: "Huyền Không của nhà", el: hk }], "van").el);
    ptVanDoor();
    ptSums(); ptKetLuan();
    postHeight();
  };
  num.addEventListener("input", () => { clearTimeout(PT_UI.t4); PT_UI.t4 = setTimeout(go, 300); });
  const step = (k) => h("button", { type: "button", class: "pt-step", "aria-label": k < 0 ? "Năm trước" : "Năm sau",
    onclick: () => { num.value = String(Number(num.value || now) + k); go(); } }, k < 0 ? "‹" : "›");
  ptPut(body, h("label", { class: "row" }, h("span", {}, "Năm cần xem"), h("span", { class: "pt-year" }, step(-1), num, step(1))), out);
  go();
}

// Tấm "Vận là gì": ba đoạn ngắn cho người chưa biết gì, số năm lấy theo năm đang xem.
// Lời văn theo kế hoạch 28/11/2026, mục 7; phần chưa có sách ghi rõ là suy luận.
function ptVanLaGi(r, y, start) {
  const end = start + 9 * PT_VAN_YEARS;
  const last = r.van.so === 9 ? ` Đây là vận cuối của vòng. Năm ${end} bắt đầu vòng mới, vận 1.` : "";
  const para = (lead, text) => h("p", { "data-gloss-scan": "" }, h("b", {}, lead), " ", text);
  return h("details", { class: "pt-more pt-vlg" }, h("summary", {}, "Vận là gì, đang ở vận nào"),
    para("Vận là gì.", "Người xưa chia thời gian thành từng vòng 180 năm. Mỗi vòng có ba chặng 60 năm, gọi là Thượng nguyên, Trung nguyên, Hạ nguyên. Mỗi chặng lại chia ba, mỗi phần 20 năm, gọi là một vận. Cả vòng có chín vận, đánh số 1 đến 9."),
    para("Đang ở đâu.", `Năm ${y} nằm trong vận ${r.van.so}, kéo dài từ ${r.van.tu} đến ${r.van.den}.${last}`),
    para(`Vận ${r.van.so} nghĩa là gì.`, `Mỗi vận mang tên một trong chín sao. Vận ${r.van.so} mang tên sao ${r.van.sao}. Tên chín sao là số và màu: Nhất Bạch là một trắng, Nhị Hắc hai đen, Tam Bích ba xanh biếc, Tứ Lục bốn xanh lục, Ngũ Hoàng năm vàng, Lục Bạch sáu trắng, Thất Xích bảy đỏ, Bát Bạch tám trắng, Cửu Tử chín tím. Phái Huyền Không coi sao của vận đang chạy là sao mạnh nhất trong 20 năm đó và dùng nó để xét hướng nhà.`),
    para("Phần nào chắc, phần nào chưa.", "Vòng 180 năm và ba chặng 60 năm có ghi trong hai sách KHK đã đọc. Cách chia mỗi vận 20 năm có trong Thẩm Thị Huyền Không Học; chỉ một sách nói thẳng, nên KHK ghi rõ là một nguồn. Phần phi tinh ngay dưới xét căn nhà theo vận, theo sách này. Bước 1 đến bước 3 xét theo Bát Trạch."));
}

// Chính thần, linh thần của vận đang xem: phương nào hợp đất cao, phương nào hợp nước (Thẩm thị quyển 1).
function ptLinhChinh(x) {
  if (!x) return null;
  return h("section", { class: "pt-lc" },
    h("h4", { class: "serif" }, "Phương hợp nước, phương hợp đất cao"),
    h("p", { class: "pt-lc-row" },
      h("span", { class: "pt-lc-b linh" }, h("small", { "data-gloss": "Linh thần" }, "Linh thần"), h("b", {}, x.linh.phuong), h("small", {}, "hợp chỗ thấp, có nước")),
      h("span", { class: "pt-lc-b chinh" }, h("small", { "data-gloss": "Chính thần" }, "Chính thần"), h("b", {}, x.chinh.phuong), h("small", {}, "hợp đất cao, đất đặc"))),
    x.gui ? h("p", { class: "hint" }, "Vận 5 không có phương riêng: mười năm đầu gửi ở Khôn (Tây Nam), mười năm sau gửi ở Cấn (Đông Bắc).") : null,
    h("p", { class: "hint", "data-gloss-scan": "" }, x.ghi + " Phương tính từ giữa nhà nhìn ra; chỉ có nghĩa khi phương đó thật sự có nước hoặc đất cao."));
}

// Sao năm bay vào phương cửa nhà nào (chỉ nêu, sách Bát Trạch không xét sao năm với cửa).
function ptVanDoor() {
  const box = PT_UI.vanOut, r = PT_UI.van, th = PT_UI.th;
  if (!box || !r || !th) return;
  const cua = ptCan().cua || th.huong.que;
  const x = r.nien.cung.find((c) => c.cung === cua);
  ptPut(box, x ? h("p", { class: "pt-sub", "data-gloss-scan": "" },
    `Năm ${PT_UI.y}, phương cửa chính (${x.phuong}) có sao ${x.sao}${PT.mode === "chon" ? ` (căn ${PT.i + 1})` : ""}. Bát Trạch không xét sao năm; đây chỉ là chỗ để xem, chưa có lời sách.`) : "");
}

// ---------- Phi tinh Huyền Không (bước 4) ----------
// Lập theo năm xây xong của căn đang điền và hướng ở bước 2. Lưới chín ô Nam ở trên như bảng sao năm:
// số to giữa ô là vận bàn, số nhỏ bên trái là sơn tinh, bên phải là hướng tinh. Không chấm điểm.
const PT_PT_LOAI = { tot: "Sách nói tốt", ky: "Sách nói kỵ", ghi: "Ghi lại để biết" };
const PT_KIEM = { kiem_duoc: "kiêm được", sai_am_duong: "sai âm dương", xuat_quai: "ra khỏi quái" };
function ptPhiTinhBox() {
  const c = ptCan();
  const num = h("input", { type: "number", inputmode: "numeric", min: "1504", max: "2400", step: "1", placeholder: "2015",
    value: c.xay === "" ? "" : String(c.xay), "aria-label": "Năm xây xong" });
  num.addEventListener("input", () => {
    const y = Number(num.value);
    ptCan().xay = num.value !== "" && Number.isInteger(y) && y >= 1504 && y <= 2400 ? y : "";
    ptSave();
    ptPhiTinhSoon();
  });
  PT_UI.ptYear = num;
  PT_UI.ptOut = h("div", { class: "pt-out", "aria-live": "polite" });
  const box = h("section", { class: "pt-pt-box" },
    h("h3", { class: "serif pt-goi" }, h("span", { "data-gloss": "Phi tinh" }, "Phi tinh"), " của căn nhà"),
    h("p", { class: "pt-sub", "data-gloss-scan": "" }, "Theo Thẩm Thị Huyền Không Học. Nhà xây ở vận nào thì sao của vận đó bay quanh nhà, xét cùng hướng ở bước 2."),
    h("label", { class: "row" }, h("span", {}, "Năm xây xong"), num),
    h("p", { class: "hint" }, "Nhà đã sửa lớn thì lấy năm sửa. Chung cư lấy năm tòa nhà xây xong."),
    PT_UI.ptOut);
  ptPhiTinhSoon();
  return box;
}

function ptPhiTinhSoon() {
  clearTimeout(PT_UI.tPT);
  PT_UI.tPT = setTimeout(ptPhiTinh, 300);
}

async function ptPhiTinh() {
  const out = PT_UI.ptOut;
  if (!out) return;
  const c = ptCan();
  if (PT_UI.ptYear && document.activeElement !== PT_UI.ptYear) PT_UI.ptYear.value = c.xay === "" ? "" : String(c.xay);
  PT_UI.phi = null;
  if (c.xay === "") { ptSums(); return ptPut(out, h("p", { class: "hint" }, "Điền năm xây xong để lập bàn.")); }
  const xem = Number.isInteger(PT_UI.y) ? { nam_xem: PT_UI.y, ...(PT_UI.thang ? { thang_xem: PT_UI.thang } : {}) } : {};
  const r = await ptApi("api/phong-thuy", { action: "phi_tinh", huong: Number(c[ptMainKey(c)]) || 0, nam: c.xay, ...xem });
  if (!r.ok) return showError(out, r);
  PT_UI.phi = r;
  const by = Object.fromEntries(r.cung.map((x) => [x.cung, x]));
  const v = r.van.so;
  const cell = (g) => {
    const x = by[g];
    const lbl = x.la === "son" ? "Sau lưng" : x.la === "huong" ? "Trước mặt" : g === "中" ? "Giữa" : x.phuong;
    const n = (k, cls, gl) => h("span", { class: `pt-pt-n ${cls}` + (x[k] === v ? " vuong" : ""), "data-gloss": gl }, String(x[k]));
    const tp = r.thuy_phap, nuoc = g !== "中" && tp.nuoc.cung === g, cao = g !== "中" && tp.cao.cung === g;
    return h("div", { class: `pt-cung pt-pt-c` + (g === "中" ? " mid" : "") + (x.la ? ` la-${x.la}` : ""), role: "listitem",
      "aria-label": `${lbl}: sơn ${x.son}, hướng ${x.huong}, vận ${x.van}` + (nuoc ? ", hợp nước" : "") + (cao ? ", hợp đất cao" : "") },
      h("span", { class: "pt-cung-p" }, lbl),
      nuoc || cao ? h("span", { class: "pt-tp-mk " + (nuoc ? "nuoc" : "cao"), "aria-hidden": "true", title: nuoc ? "Hợp nước" : "Hợp đất cao" }, nuoc ? "≈" : "▲") : null,
      h("span", { class: "pt-pt-sh" }, n("son", "s", "Sơn tinh"), n("huong", "h", "Hướng tinh")),
      h("b", { class: "serif" }, String(x.van)));
  };
  const kiem = r.kiem.lech >= 0.25 ? ` · lệch ${ptDeg(r.kiem.lech)} về ${r.kiem.ke.vi} (${PT_KIEM[r.kiem.loai]})` : "";
  const groups = Object.entries(PT_PT_LOAI).map(([k, t]) => {
    const xs = r.cach.filter((x) => x.loai === k);
    return xs.length ? h("div", { class: `pt-pt-g ${k}` }, h("h4", {}, t), h("ul", {}, xs.map((x) => h("li", {}, h("details", { class: "pt-row" },
      h("summary", {}, h("b", { "data-gloss-scan": "" }, x.ten)), h("p", { "data-gloss-scan": "" }, x.giai),
      h("small", { class: "pt-src" }, h("span", { lang: x.nguon === "xkbf" ? "zh-Hant" : "zh-Hans" }, x.han), ` (${x.nguon_vi || "Thẩm Thị Huyền Không Học"}, quyển ${x.quyen}, ${x.muc})`)))))) : null;
  });
  ptPut(out,
    h("p", { class: "pt-sub" }, `${r.toa_huong.goi} · xây năm ${r.van.nam}, `, h("span", { "data-gloss": "Vận" }, `vận ${v}`),
      ` (${r.van.tu}–${r.van.den})${kiem}${r.kiem.dung_the ? " · dùng sao thế" : ""}`),
    h("div", { class: "pt-nien pt-pt", role: "list", "aria-label": "Phi tinh chín cung" }, PT_NIEN_LAYOUT.map(cell)),
    h("p", { class: "legend pt-pt-leg" }, h("span", {}, h("i", { class: "s" }, "trái"), " sơn tinh"), h("span", {}, h("i", { class: "h" }, "phải"), " hướng tinh"),
      h("span", {}, h("i", { class: "m" }, "giữa"), " vận bàn"), h("span", {}, h("i", { class: "vuong" }, String(v)), ` sao vượng vận ${v}`)),
    ptThuyPhap(r.thuy_phap),
    ptThangBar(r),
    ...groups,
    h("details", { class: "pt-more" }, h("summary", {}, "Cách đọc bàn"),
      h("p", { "data-gloss-scan": "" }, h("b", {}, "Số to giữa ô."), " Vận bàn: số của vận lúc xây đặt vào ô giữa rồi đi ra tám phương."),
      h("p", { "data-gloss-scan": "" }, h("b", {}, "Hai số nhỏ."), " Số ở ô sau lưng nhà và ô trước mặt nhà lại đặt vào giữa, mỗi số lập một bàn: bên trái là sơn tinh, bên phải là hướng tinh. Sách dẫn câu 山管人丁水管財: sơn lo người, nước lo của."),
      h("p", { "data-gloss-scan": "" }, h("b", {}, `Số ${v} sáng lên.`), ` Đó là sao vượng của vận ${v}, lúc nhà xây. Sách muốn sao này của bàn sơn ở sau lưng nhà, của bàn hướng ở trước mặt nhà.`)),
    ptNotes(r.ghi_chu));
  ptSums();
  postHeight();
}

// Nước và đất cao theo vận đang xem (Thẩm thị quyển 1, 论阴阳零正): sao vượng bàn hướng hợp nước, bàn sơn hợp đất cao.
function ptThuyPhap(tp) {
  if (!tp) return null;
  const o = (x) => (x.giua ? "giữa nhà" : x.phuong);
  return h("section", { class: "pt-lc pt-tp" },
    h("h4", { class: "serif" }, `Vận ${tp.van}: nước ở đâu, đất cao ở đâu`),
    h("p", { class: "pt-lc-row" },
      h("span", { class: "pt-lc-b linh" + (tp.nuoc_tuong_dac ? " hop" : "") }, h("small", {}, "≈ Hợp nước, chỗ thấp"), h("b", {}, o(tp.nuoc)),
        h("small", {}, tp.nuoc_tuong_dac ? "trùng linh thần" : `linh thần ở ${tp.linh.phuong}`)),
      h("span", { class: "pt-lc-b chinh" + (tp.cao_tuong_dac ? " hop" : "") }, h("small", {}, "▲ Hợp đất cao, nhà đặc"), h("b", {}, o(tp.cao)),
        h("small", {}, tp.cao_tuong_dac ? "trùng chính thần" : `chính thần ở ${tp.chinh.phuong}`))),
    h("p", { class: "hint" }, tp.theo === "nam_xem" ? `Tính theo vận của năm ${PT_UI.y}. Có nước hay nhà cao thật ở phía đó mới tính.`
      : "Tính theo vận lúc xây. Có nước hay nhà cao thật ở phía đó mới tính."));
}

// Cụm nút tháng: mỗi tháng một nút; "Cả năm" bỏ chọn. Tháng tính theo tiết, tháng 1 từ Lập Xuân.
function ptThangBar(r) {
  if (!Number.isInteger(PT_UI.y)) return null;
  const st = r.luu_nien && r.luu_nien.thang;
  const bar = h("div", { class: "pt-pick pt-thang", role: "group", "aria-label": "Tháng cần xem" },
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12].map((m) => h("button", { type: "button", "aria-pressed": String((PT_UI.thang || 0) === m),
      onclick: () => { PT_UI.thang = m || null; ptPhiTinhSoon(); } }, m ? String(m) : "Cả năm")));
  const d = (x) => (x ? `${x.slice(8, 10)}/${x.slice(5, 7)}` : "");
  return h("section", { class: "pt-thang-box" },
    h("h4", { class: "serif" }, h("span", { "data-gloss": "Sao tháng" }, "Sao tháng"), ` năm ${PT_UI.y}`),
    bar,
    st ? h("p", { class: "pt-sub" }, `Tháng ${st.thang}` + (st.tiet.tu ? ` (${d(st.tiet.tu)} đến ${d(st.tiet.den)})` : "") + ": "
      + (st.ngu_hoang === "中" ? "Ngũ Hoàng vào giữa, cả tháng không nên động thổ." : `sao ${st.sao} vào giữa, Ngũ Hoàng ở phía ${st.cung.find((c) => c.cung === st.ngu_hoang).phuong}.`))
      : h("p", { class: "hint" }, "Chọn tháng để xem phía nào nên tránh động thổ. Tháng 1 bắt đầu từ Lập Xuân (khoảng 4/2)."));
}

// ---------- Bước 5: tổng hợp ----------
// Mỗi lần đổi dữ liệu: cập nhật nhãn sao ở bước 2, 3, 4; bước 5 đợi một nhịp rồi mới gọi API.
function ptRefresh(fromStep2) {
  if (PT_UI.fills) for (const f of PT_UI.fills) f();
  if (!fromStep2 && PT_UI.out2 && PT_UI.th) ptStep2Out(ptCan()[ptMainKey(ptCan())], PT_UI.out2);
  ptVanDoor();
  ptPhiTinhSoon();
  clearTimeout(PT_UI.t5);
  PT_UI.t5 = setTimeout(ptStep5, 350);
  PT_UI.steps.s5.el.classList.toggle("wait", !ptMenh[0]);
  ptSums();
}

async function ptStep5() {
  const { body } = PT_UI.steps.s5;
  if (!ptMenh[0]) { PT_UI.xem = null; PT_UI.sheets = []; ptSums(); ptKetLuan(); return ptPut(body, h("p", { class: "hint" }, "Cần năm sinh của chủ nhà ở bước 1.")); }
  const nguoi = ptMenh.filter(Boolean).map((r) => r.menh.gua);
  const cans = ptCans();
  const res = await Promise.all(cans.map((c) => ptApi("api/phong-thuy", { action: "xem_nha", nguoi, huong: c.huong,
    ...(c.cua ? { cua: c.cua } : {}), ...(c.bep ? { bep: c.bep } : {}), ...(c.phong ? { phong: c.phong } : {}),
    ...(c.kieu === "cc" && c.ban_cong !== "" ? { ban_cong: c.ban_cong, lay: c.lay } : {}),
    the_dat: c.the_dat, noi_hinh: c.noi_hinh, ...((c.the_nuoc || []).length ? { the_nuoc: c.the_nuoc } : {}) })));
  const bad = res.find((r) => !r.ok);
  if (bad) return showError(body, bad);
  // Tính theo ban công: mục "cửa" là ban công.
  for (const r of res) if (r.lay === "ban_cong") for (const m of r.muc) if (m.cho === "cua") m.cho_vi = "Ban công";
  PT_UI.xem = res;
  PT_UI.sheets = res.map((r) => ptSheet(r));
  ptPut(body,
    res.length > 1 ? ptCompare(res) : null,
    ...PT_UI.sheets.map((sh, i) => {
      if (res.length === 1) return sh.el;
      sh.host = h("details", { class: "pt-more", open: i === PT.i ? "" : null }, h("summary", {}, `Chi tiết căn ${i + 1}: ${res[i].toa_huong.goi}`), sh.el);
      return sh.host;
    }),
    ptNotes(res[0].ghi_chu),
    ptSaveBar());
  ptSums(); ptKetLuan();
  postHeight();
}

// So các căn theo từng mục, không cộng điểm.
function ptCompare(res) {
  const sao = (r, cho, vai) => {
    const m = r.muc.find((x) => x.nhom === "sao" && x.cho === cho && (x.vai || "chu") === (vai || "chu"));
    // Màu theo lời sách cho chỗ đó (bếp ở sao tốt là kỵ), không theo sao tốt xấu.
    return m ? h("span", { class: `pt-star ${{ hop: "tot", ky: "xau", ghi: "ghi" }[m.loai]}` }, `${m.phuong} · ${m.sao.vi}`) : h("span", { class: "faint" }, "chưa chọn");
  };
  const rows = [
    ["Hướng nhà", (r) => r.toa_huong.goi],
    ["Cửa chính", (r) => sao(r, "cua")],
    ["Lưng nhà", (r) => sao(r, "toa")],
    ["Bếp", (r) => sao(r, "bep")],
    ["Phòng ngủ", (r) => sao(r, "phong")],
    ...(res.some((r) => r.doi_chieu) ? [["Hướng đối chiếu", (r) => (r.doi_chieu
      ? h("span", { class: `pt-star ${r.doi_chieu.sao.tot ? "tot" : "xau"}` }, `${PT_DC[r.doi_chieu.la]} ${r.doi_chieu.phuong} · ${r.doi_chieu.sao.vi}`)
      : h("span", { class: "faint" }, "chưa đo"))]] : []),
    ["Điều sách nói hợp", (r) => h("b", { class: "pt-n-hop" }, String(r.dem.hop))],
    ["Điều sách nói kỵ", (r) => h("b", { class: "pt-n-ky" }, String(r.dem.ky))],
    ["Cách sửa có sách", (r) => String(r.cai_tao.length)],
  ];
  return h("div", { class: "pt-cmp-wrap" }, h("table", { class: "pt-cmp" },
    h("thead", {}, h("tr", {}, h("th", {}, ""), ...res.map((_, i) => h("th", { scope: "col" }, `Căn ${i + 1}`)))),
    h("tbody", {}, ...rows.map(([t, f]) => h("tr", {}, h("th", { scope: "row" }, t), ...res.map((r) => h("td", {}, f(r))))))));
}

// Lời của một mục, dùng chung cho trang, file .md và bản in.
function ptMucText(m) {
  if (m.nhom !== "sao") return { title: m.ten, why: m.dich, nh: "", han: m.han || "" };
  const who = m.vai === "nguoi_2" ? " (người thứ hai)" : "";
  const cho = m.cho_vi || PT_CHO[m.cho];
  const why = m.cho === "bep"
    ? (m.sao.tot ? "Sách dặn bếp đặt ở phương sao xấu để đè cái xấu; đây là phương sao tốt." : "Bếp ở phương sao xấu, đúng lời sách dặn.")
    : m.cho === "toa" ? "Sách xét theo cửa và hướng nhà, không xét riêng lưng nhà. Ghi lại để biết."
    : m.sao.tot ? "Phương sao tốt: sách dặn đặt cửa và chỗ ở." : "Phương sao xấu: sách dặn dùng làm chỗ phụ.";
  const nh = m.ngu_hanh && m.ngu_hanh.ket ? `Ngũ hành: sao ${PT_HANH[m.sao.hanh]} vào phương ${PT_HANH[ptCungHanh(m.cung)]}, ${PT_KET[m.ngu_hanh.ket]}.` : "";
  return { pre: `${cho}${who} ở ${m.phuong}: `, sao: m.sao.vi, title: `${cho}${who} ở ${m.phuong}: ${m.sao.vi}`, why, nh, han: "" };
}

// Cách sửa và câu bồi bổ đi kèm một điều của căn nhà (máy chủ trả "khop": điều nào làm cách sửa hiện ra).
function ptFixFor(r, m) {
  const code = m.nhom === "trach" ? "cua" : m.nhom === "sao" ? { cua: "cua", phong: "o", toa: "cao" }[m.cho] : null;
  const sua = r.cai_tao.filter((c) => {
    const k = c.khop || {};
    if (m.nhom === "vo_chong") return c.vi_sao.includes("khac_nhom");
    if (m.nhom === "sao" && m.cho === "bep") return m.loai === "ky" && c.vi_sao.includes("bep_tot");
    if (code) return !m.sao || !m.sao.tot ? (k.sao_xau || []).includes(code) : false;
    return (k[m.nhom] || []).includes(m.id);
  });
  const boi = m.id ? (r.boi_mach || []).filter((b) => (b[m.nhom] || []).includes(m.id)) : [];
  return { sua, boi };
}

// Một cách sửa: tên và lời dịch hiện ngay, chữ Hán và nguồn gập lại.
function ptFix(c) {
  return h("div", { class: "pt-fixb" + (c.loai === "tran" ? " tran" : "") },
    h("small", { class: "pt-fixb-k" }, c.loai === "tran" ? "Vật trấn trong sách" : "Cách sửa trong sách"),
    h("b", {}, c.ten),
    h("p", {}, c.dich),
    c.nay ? h("p", { class: "pt-nay" }, h("em", {}, "Nhà ngày nay: "), c.nay) : null,
    h("small", { class: "pt-why" }, "Vì: " + c.vi_sao.map((w) => PT_WHY[w] || w).join(", ")),
    h("small", { lang: "zh-Hant", class: "pt-dat-han" }, c.han),
    h("small", { class: "faint" }, `Dương Trạch Thập Thư, quyển ${c.quyen}, ${c.muc_sach}`));
}
function ptBoiFix(m) {
  return h("div", { class: "pt-fixb boi" },
    h("small", { class: "pt-fixb-k" }, "Bồi bổ thế đất theo sách"),
    h("b", {}, m.ten),
    h("p", {}, m.dich),
    m.nay ? h("p", { class: "pt-nay" }, h("em", {}, "Nhà ngày nay: "), m.nay) : null,
    h("small", { lang: "zh-Hant", class: "pt-dat-han" }, m.han),
    h("small", { class: "faint" }, ptBoiSrc(m), m.goc === "am" ? " · sách nói về mộ phần, chỉ lấy nguyên lý" : ""));
}

// Một điều của căn nhà: một dòng; chạm thì hiện lời sách và cách sửa của chính điều đó.
function ptMuc(m, f) {
  const t = ptMucText(m), n = f ? f.sua.length + f.boi.length : 0;
  const det = h("details", { class: "pt-row" },
    h("summary", {}, t.sao ? h("b", {}, t.pre, h("span", { "data-gloss": ptSaoGloss(t.sao) }, t.sao)) : h("b", {}, t.title),
      n ? h("span", { class: "pt-tag" }, m.loai === "ky" ? "có cách sửa" : "có lưu ý") : null),
    h("small", { "data-gloss-scan": "" }, t.why),
    t.nh ? h("small", {}, t.nh) : null,
    t.han ? h("small", { lang: "zh-Hant", class: "pt-dat-han" }, t.han) : null,
    ...(f ? [...f.sua.map(ptFix), ...f.boi.map(ptBoiFix)] : []));
  return { li: h("li", { class: `pt-muc ${m.loai}` }, det), det };
}
const ptCungHanh = (g) => ({ 坎: "水", 離: "火", 震: "木", 巽: "木", 乾: "金", 兌: "金", 坤: "土", 艮: "土" }[g]);

// Tờ kết quả của một căn: cụm nút Cần sửa / Hợp / Ghi lại / Tục lệ, mỗi nhóm một danh sách dòng gập.
function ptSheet(r) {
  const used = new Set(), rows = {};
  const list = (k) => {
    rows[k] = [];
    const ms = r.muc.filter((m) => m.loai === k);
    return h("ul", { class: "pt-muc-list" }, ms.map((m) => {
      const f = ptFixFor(r, m);
      f.sua.forEach((c) => used.add(c.id)); f.boi.forEach((b) => used.add(`b:${b.id}`));
      const x = ptMuc(m, f);
      rows[k].push(x.det);
      return x.li;
    }));
  };
  const ky = list("ky"), hop = list("hop"), ghi = list("ghi");
  // Cách sửa không gắn được vào một điều cụ thể thì để cuối nhóm Cần sửa.
  const le = [...r.cai_tao.filter((c) => !used.has(c.id)).map(ptFix), ...(r.boi_mach || []).filter((b) => !used.has(`b:${b.id}`)).map(ptBoiFix)];
  const dc = ptDoiChieu(r), tuc = ptTucLe(r);
  const empty = (t) => h("p", { class: "hint" }, t);
  const panels = ptPanels("b5", "Nhóm kết quả", [
    { k: "ky", t: "Cần sửa", n: r.dem.ky, el: h("div", {}, r.dem.ky ? ky : empty("Không có điều nào sách nói kỵ."),
      le.length ? h("section", { class: "pt-sum-g sua" }, h("h3", { class: "serif" }, "Cách sửa chung"), ...le) : null) },
    { k: "hop", t: "Hợp", n: r.dem.hop, el: h("div", {}, r.dem.hop ? hop : empty("Chưa có điều nào sách nói hợp.")) },
    r.dem.ghi || dc ? { k: "ghi", t: "Ghi lại", n: r.dem.ghi, el: h("div", {}, ghi, dc) } : null,
    tuc ? { k: "tuc", t: "Tục lệ", el: tuc } : null], r.dem.ky ? "ky" : "hop");
  const el = h("div", { class: "pt-sum" },
    r.dem.ky === 0 && r.dem.hop === 0 ? h("p", { class: "hint" }, "Chưa có gì để tổng hợp. Chọn cửa, bếp, phòng hoặc bấm vài điều ở bước 3.") : null,
    panels.el);
  return { el, rows, set: panels.set, host: null };
}

// Chung cư: hướng còn lại chỉ để đối chiếu, không tính vào số điều hợp, kỵ.
const PT_DC = { cua: "Cửa căn hộ", ban_cong: "Ban công" };
function ptDoiChieu(r) {
  const b = r.doi_chieu;
  if (!b) return null;
  return h("section", { class: "pt-sum-g bc" }, h("h3", { class: "serif" }, `Nếu lấy ${PT_DC[b.la].toLowerCase()} làm hướng`),
    h("p", { "data-gloss-scan": "" }, `${b.goi}. ${PT_DC[b.la]} ở ${b.phuong}, rơi vào sao `,
      h("span", { class: `pt-star ${b.sao.tot ? "tot" : "xau"}`, "data-gloss": ptSaoGloss(b.sao.vi) }, b.sao.vi), " của chủ nhà."),
    h("small", { class: "hint" }, b.ghi));
}

// Tục lệ dân gian: một nút riêng ở bước 5, nhãn "chưa có sách", mục khớp điều kỵ đã chọn đứng đầu, mỗi mục gập còn tên.
function ptTucLe(r) {
  const t = r.tuc_le;
  if (!t || !t.muc.length) return null;
  return h("div", { class: "pt-tuc" },
    h("p", { class: "hint" }, h("span", { class: "pt-tag tuc" }, t.nhan), " Những cách dưới đây người ta hay làm, nhưng các sách KHK đã đọc không dặn. Ghi lại để biết, không phải lời sách."),
    h("ul", { class: "pt-fix pt-tuc-list" }, t.muc.map((x) => h("li", {}, h("details", { class: "pt-row" },
      h("summary", {}, h("b", {}, x.ten, " ", h("span", { lang: "zh-Hant", class: "pt-dat-han" }, x.han)), x.vi_sao.length ? h("span", { class: "pt-tag" }, "liên quan") : null),
      x.vi_sao.length ? h("small", { class: "pt-why" }, "Hay dùng khi: " + x.vi_sao.map((w) => PT_WHY[w] || w).join(", ")) : null,
      h("p", {}, x.tuc),
      x.goi_y ? h("p", { class: "pt-nay" }, h("em", {}, "Theo cung mệnh: "), x.goi_y) : null,
      h("small", {}, h("em", {}, "Sách: "), x.sach),
      h("small", {}, h("em", {}, "Lưu ý: "), x.luu_y))))));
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
  return { svg, mark(by) {
    // Tô vòng sơn theo sao của quái chứa sơn đó: by = {quái: true nếu sao tốt}.
    for (const g of svg.querySelectorAll(".pt-son")) {
      const q = ptSon.find((x) => x.han === g.dataset.han).que;
      g.classList.toggle("g-tot", !!by && by[q] === true);
      g.classList.toggle("g-xau", !!by && by[q] === false);
    }
  }, set(d, huong, toa) {
    needle.style.setProperty("--rot", `${d}deg`);
    for (const g of svg.querySelectorAll(".pt-son")) {
      g.classList.toggle("on-h", g.dataset.han === huong);
      g.classList.toggle("on-t", g.dataset.han === toa);
    }
  } };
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

// Ghi chú của công cụ: tách phần đánh dấu (Suy luận…) / (Giả định…) cho dễ thấy.
function ptNotes(list) {
  if (!list || !list.length) return null;
  return h("details", { class: "pt-notes" }, h("summary", {}, "Ghi chú và chỗ còn suy luận"),
    h("ul", {}, list.map((x) => {
      const m = /\((Suy luận[^)]*|Giả định[^)]*)\)\s*$/.exec(x);
      return h("li", {}, m ? x.slice(0, m.index) : x, m ? h("em", {}, m[1]) : null);
    })));
}

// ---------- Lưu: file .md và bản in, soạn trên máy này từ kết quả bước 5 (không gọi thêm máy chủ) ----------
const PT_LOAI = [["ky", "Sách nói kỵ"], ["hop", "Sách nói hợp"], ["ghi", "Ghi lại để biết"]];

// Nội dung tờ tổng hợp dưới dạng khối: {t: h1|h2|h3|p|li|table, x: chữ hoặc bảng}. File .md và bản in cùng đọc danh sách này.
function ptBlocks() {
  const res = PT_UI.xem || [], B = [];
  const add = (t, x) => B.push({ t, x });
  const today = new Date().toLocaleDateString("vi-VN", { day: "2-digit", month: "2-digit", year: "numeric" });
  add("h1", res.length > 1 ? `Phong thủy: so ${res.length} căn nhà` : "Phong thủy: xem căn nhà");
  add("p", `Lập ngày ${today}. Xét theo Bát Trạch của Dương Trạch Thập Thư. Trang chỉ kể điều sách nói, không cộng điểm.`);
  add("h2", "Người ở");
  ptMenh.forEach((r, i) => {
    if (!r) return;
    const p = PT.nguoi[i], m = r.menh;
    add("li", `${i === 0 ? "Chủ nhà" : "Người thứ hai"}: sinh năm ${p.nam} (${m.ganzhi_vi}), ${p.gioi === "nu" ? "nữ" : "nam"}, cung ${m.vi} (${m.gua}), ${m.group_vi}.`);
  });
  if (res.length > 1) {
    const sao = (r, cho) => {
      const m = r.muc.find((x) => x.nhom === "sao" && x.cho === cho && x.vai === "chu");
      return m ? `${m.phuong}, ${m.sao.vi} (${{ hop: "sách nói hợp", ky: "sách nói kỵ", ghi: "ghi lại" }[m.loai]})` : "chưa chọn";
    };
    add("h2", "So các căn");
    add("table", [["", ...res.map((_, i) => `Căn ${i + 1}`)],
      ["Hướng nhà", ...res.map((r) => r.toa_huong.goi)],
      ...["cua", "toa", "bep", "phong"].map((k) => [PT_CHO[k], ...res.map((r) => sao(r, k))]),
      ["Điều sách nói hợp", ...res.map((r) => String(r.dem.hop))],
      ["Điều sách nói kỵ", ...res.map((r) => String(r.dem.ky))],
      ["Cách sửa có sách", ...res.map((r) => String(r.cai_tao.length))]]);
  }
  res.forEach((r, i) => {
    const th = r.toa_huong;
    add("h2", `${res.length > 1 ? `Căn ${i + 1}: ` : ""}${th.goi}`);
    add("p", `Hướng ${th.huong.do}° (${th.huong.phuong}). Có ${r.dem.hop} điều sách nói hợp, ${r.dem.ky} điều sách nói kỵ, ${r.dem.ghi} điều ghi lại.`);
    for (const [k, t] of PT_LOAI) {
      const ms = r.muc.filter((m) => m.loai === k);
      if (!ms.length) continue;
      add("h3", t);
      for (const m of ms) {
        const x = ptMucText(m);
        add("li", [x.title + ".", x.why, x.nh].filter(Boolean).join(" "));
      }
      if (k === "ky" && r.cai_tao.length) {
        add("h3", "Cách sửa có trong sách");
        for (const c of r.cai_tao) {
          add("li", `${c.loai === "tran" ? "Vật trấn: " : ""}${c.ten}. ${c.dich}${c.nay ? ` Nhà ngày nay: ${c.nay}` : ""} (Dương Trạch Thập Thư, quyển ${c.quyen}, ${c.muc_sach}; vì ${c.vi_sao.map((w) => PT_WHY[w] || w).join(", ")}.)`);
        }
      }
    }
    if ((r.boi_mach || []).length) {
      add("h3", "Bồi bổ thế đất theo sách");
      for (const m of r.boi_mach) add("li", `${m.ten}. ${m.dich}${m.nay ? ` Nhà ngày nay: ${m.nay}` : ""} (${ptBoiSrc(m)}.)`);
    }
    if (r.lay === "ban_cong") add("p", "Chung cư, đang tính theo ban công (cách hiểu cho nhà ngày nay, sách không nói về chung cư).");
    if (r.doi_chieu) {
      const b = r.doi_chieu;
      add("h3", `Nếu lấy ${PT_DC[b.la].toLowerCase()} làm hướng`);
      add("p", `${b.goi}. ${PT_DC[b.la]} ở ${b.phuong}, sao ${b.sao.vi} của chủ nhà. ${b.ghi}`);
    }
    const tl = r.tuc_le ? r.tuc_le.muc.filter((x) => x.vi_sao.length) : [];
    if (tl.length) {
      add("h3", `Tục lệ dân gian (${r.tuc_le.nhan.toLowerCase()})`);
      for (const x of tl) add("li", `${x.ten} (${x.han}): ${x.tuc}${x.goi_y ? ` ${x.goi_y}` : ""} Sách: ${x.sach} Lưu ý: ${x.luu_y}`);
    }
  });
  if (PT_UI.van) {
    const v = PT_UI.van;
    add("h2", "Thời vận");
    add("p", `Năm ${PT_UI.y} thuộc ${v.nguyen.vi} (${v.nguyen.tu}–${v.nguyen.den}), vận ${v.van.so} sao ${v.van.sao} (${v.van.tu}–${v.van.den}). Sao năm vào giữa: ${v.nien.sao}.`);
    if (v.linh_chinh) add("p", `${v.linh_chinh.giai} (${v.linh_chinh.ghi})`);
  }
  if (PT_UI.phi) {
    const r = PT_UI.phi, by = Object.fromEntries(r.cung.map((x) => [x.cung, x]));
    add("h2", "Phi tinh (Huyền Không, theo Thẩm Thị Huyền Không Học)");
    add("p", `${r.toa_huong.goi}, xây năm ${r.van.nam}, vận ${r.van.so}${r.kiem.dung_the ? ", dùng sao thế" : ""}. Mỗi ô ghi: sơn tinh, hướng tinh, vận bàn.`);
    const cellT = (g) => { const x = by[g]; return `${g === "中" ? "Giữa" : x.phuong}${x.la === "son" ? " (sau lưng)" : x.la === "huong" ? " (trước mặt)" : ""}: ${x.son} · ${x.huong} · ${x.van}`; };
    add("table", [["Phía Đông", "Giữa trục Nam Bắc", "Phía Tây"], PT_NIEN_LAYOUT.slice(0, 3).map(cellT), PT_NIEN_LAYOUT.slice(3, 6).map(cellT), PT_NIEN_LAYOUT.slice(6, 9).map(cellT)]);
    for (const [k, t] of Object.entries(PT_PT_LOAI)) {
      const xs = r.cach.filter((x) => x.loai === k);
      if (!xs.length) continue;
      add("h3", t);
      for (const x of xs) add("li", `${x.ten}. ${x.giai} (${x.han}; quyển ${x.quyen}, ${x.muc}.)`);
    }
  }
  if (res[0]) { add("h2", "Ghi chú"); for (const g of res[0].ghi_chu) add("li", g); }
  return B;
}

function ptMd() {
  const L = [];
  let list = false;
  for (const b of ptBlocks()) {
    if (b.t !== "li" && list) { L.push(""); list = false; }
    if (b.t === "h1") L.push(`# ${b.x}`, "");
    else if (b.t === "h2") L.push(`## ${b.x}`, "");
    else if (b.t === "h3") L.push(`### ${b.x}`, "");
    else if (b.t === "p") L.push(b.x, "");
    else if (b.t === "li") { L.push(`- ${b.x}`); list = true; }
    else if (b.t === "table") {
      const row = (r) => `| ${r.map((c) => String(c).replace(/\|/g, "\\|")).join(" | ")} |`;
      L.push(row(b.x[0]), `|${b.x[0].map(() => " --- ").join("|")}|`, ...b.x.slice(1).map(row), "");
    }
  }
  L.push("", "---", "", "*QMystic · Khảo Huyền Kinh. Tra cứu theo sách cổ, để tham khảo; không thay cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu. File này do người xem tự tải về; máy chủ không lưu dữ liệu.*", "");
  return L.join("\n");
}

function ptSaveBar() {
  const msg = h("small", { class: "hint", role: "status" });
  const save = () => {
    const url = URL.createObjectURL(new Blob([ptMd()], { type: "text/markdown;charset=utf-8" }));
    const name = `khk-phong-thuy-${new Date().toISOString().slice(0, 10)}.md`;
    const a = h("a", { href: url, download: name, hidden: true });
    document.body.append(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 4000);
    msg.textContent = `Đã tải ${name}`;
  };
  return h("div", { class: "pt-save" },
    h("button", { type: "button", class: "small", onclick: save }, "Tải file .md"),
    h("button", { type: "button", class: "ghost small", onclick: ptPrint }, "In hoặc lưu PDF"), msg);
}

// Bản in: trang trắng chữ đen, chỉ tờ tổng hợp. Trên hộp thoại in chọn "Lưu thành PDF" để có file.
function ptPrint() {
  const sheet = h("div", { class: "pt-print" });
  let ul = null;
  for (const b of ptBlocks()) {
    if (b.t === "li") { if (!ul) { ul = h("ul", {}); sheet.append(ul); } ul.append(h("li", {}, b.x)); continue; }
    ul = null;
    if (b.t === "table") {
      sheet.append(h("table", {}, h("thead", {}, h("tr", {}, ...b.x[0].map((c) => h("th", {}, c)))),
        h("tbody", {}, ...b.x.slice(1).map((r) => h("tr", {}, h("th", {}, r[0]), ...r.slice(1).map((c) => h("td", {}, c)))))));
    } else sheet.append(h(b.t, {}, b.x));
  }
  sheet.append(h("p", { class: "pt-print-foot" }, "QMystic · Khảo Huyền Kinh. Tra cứu theo sách cổ, để tham khảo; không thay cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu."));
  for (const old of document.querySelectorAll(".pt-print")) old.remove();
  const done = () => { sheet.remove(); document.body.classList.remove("pt-printing"); window.removeEventListener("afterprint", done); };
  document.body.append(sheet);
  document.body.classList.add("pt-printing");
  window.addEventListener("afterprint", done);
  window.print();
}
