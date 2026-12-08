/* Văn khấn: chọn lễ, xem sắm lễ, trình tự và bài khấn đã điền ngày âm, can chi, tên Hành khiển.
   Dùng các hàm chung của app.js (h, $, api, loading, showError, setNav, store); chỉ chạy khi app.js gọi showVanKhan().
   Tên người khấn, nơi ở, họ, người được cúng chỉ lưu trên máy này (localStorage) và điền ngay trên trình duyệt:
   API trả bài khấn còn nguyên chỗ trống {tin_chu}… nên các thông tin đó không gửi lên máy chủ. */
"use strict";

const VKH_KEY = "khk.vk.";              // + tên trường, + "phat"
const VKH_TAB = [["bai", "Bài khấn"], ["sam", "Sắm lễ"], ["trinh", "Trình tự"]];
const VKH_MIEN = { nam: "Miền Nam", bac: "Miền Bắc làm khác", trung: "Miền Trung làm khác" };
const VKH_THANG = ["Giêng", "Hai", "Ba", "Tư", "Năm", "Sáu", "Bảy", "Tám", "Chín", "Mười", "Mười một", "Chạp"];
let vkhList = null, vkhNhom = "", vkhBai = "", vkhNgay = "", vkhTab = "bai", vkhLast = null, vkhLock = null;

const vkhGet = (k) => store.get(VKH_KEY + k) || "";
const vkhPhat = () => store.get(VKH_KEY + "phat") !== "0";

function showVanKhan() {
  current = null;
  setNav("van-khan");
  $("mon-title").textContent = "Văn khấn";
  $("mon-desc").textContent = "";
  $("mon-glyph").textContent = "祝";
  const form = $("form");
  form.classList.remove("done");
  form.replaceChildren(); form.hidden = true;
  form.onsubmit = (e) => e.preventDefault(); form.oninput = null; form.onchange = null;
  if (vkhBai) return vkhOpen(vkhBai, true);
  vkhHome();
}

// Mở thẳng một bài với ngày đã chọn (gọi từ Chọn ngày).
function vkhGo(id, ngay) {
  vkhBai = id; vkhNgay = ngay || ""; vkhTab = "bai";
  if (location.hash === "#van-khan") showVanKhan(); else location.hash = "#van-khan";
}

async function vkhLoadList() {
  if (vkhList) return vkhList;
  const r = await api("api/van-khan", { action: "list" });
  if (r.ok) vkhList = r;
  return r;
}

async function vkhHome() {
  const box = $("result");
  const pending = loading();
  box.replaceChildren(pending);
  const r = await vkhLoadList();
  if (!pending.isConnected) return;
  if (!r.ok) return showError(box, r);
  if (!r.nhom.some((g) => g.key === vkhNhom)) vkhNhom = r.nhom[0].key;
  const pills = h("div", { class: "vkh-pills", role: "group", "aria-label": "Nhóm lễ" });
  const list = h("div", { class: "vkh-list" });
  const draw = () => {
    for (const b of pills.children) b.setAttribute("aria-pressed", String(b.dataset.key === vkhNhom));
    list.replaceChildren(...r.le.filter((x) => x.nhom === vkhNhom).map((x) =>
      h("button", { type: "button", class: "vkh-le", onclick: () => vkhOpen(x.id) },
        h("strong", { class: "serif" }, x.ten), h("small", {}, vkhNoCite(x.khi)), h("span", { class: "vkh-go", "aria-hidden": "true" }, "›"))));
  };
  for (const g of r.nhom) pills.append(h("button", { type: "button", class: "vkh-pill", "data-key": g.key, onclick: () => { vkhNhom = g.key; draw(); } }, g.ten));
  draw();
  box.replaceChildren(h("section", { class: "vkh" }, pills, list,
    h("p", { class: "hint vkh-foot" }, "Bản phổ thông, theo lối miền Nam, đã so nhiều nguồn. Nhà có lệ riêng thì theo lệ nhà.")));
}

async function vkhOpen(id, keepDate) {
  vkhBai = id;
  if (!keepDate) vkhNgay = "";
  const box = $("result");
  const pending = loading();
  box.replaceChildren(pending);
  const body = { bai: id, phat: vkhPhat() };
  if (vkhNgay) body.ngay = vkhNgay;
  const r = await api("api/van-khan", body);
  if (!pending.isConnected) return;
  if (!r.ok) { vkhBai = ""; return showError(box, r); }
  vkhLast = r;
  vkhNgay = r.ngay.duong;
  box.replaceChildren(vkhView(r));
}

function vkhAm(r) {
  const a = r.ngay.am;
  return `Âm lịch ${a.day} tháng ${VKH_THANG[a.month - 1]}${a.is_leap ? " nhuận" : ""}, năm ${a.year_vi} · ngày ${r.ngay.can_chi_ngay}`;
}

// Lời khấn thành chữ thường, điền tên và nơi ở trên máy này (dùng cho file .md và bản in).
function vkhPlain(text) {
  return text.replace(/\{([a-z_]+)\}/g, (_, k) => vkhGet(k).trim() || "……");
}

// Bỏ mã nguồn kiểu "(vne_tao)", "(vnn_r7, plo_m1)" ở mọi chỗ người đọc thấy: đã có danh sách nguồn riêng.
// Một món có thể là {"tên mâm": "các món"} (mùng Một Tết): ghi thành "tên mâm: các món".
const vkhNoCite = (t) => (t && typeof t === "object" ? Object.entries(t).map(([k, v]) => `${k}: ${v}`).join("; ") : String(t ?? "")).replace(/\s*\((?:[a-z0-9]+_[a-z0-9_]+(?:,\s*)?)+\)/g, "");

function vkhMd(r) {
  const L = [`# ${r.ten}`, "", `Ngày cúng: ${r.ngay.duong.split("-").reverse().join("/")} dương lịch. ${vkhAm(r)}.`, "", vkhNoCite(r.khi_cung), ""];
  for (const s of r.bai_khan) {
    L.push(`## ${s.ten}`, "");
    if (s.noi_khan) L.push(`*${s.noi_khan}*`, "");
    for (const x of s.loi) L.push(vkhPlain(x), "");
  }
  const sl = r.sam_le;
  L.push("## Sắm lễ", "", ...(sl.chung || []).map((x) => `- ${vkhNoCite(x)}`));
  for (const k of ["nam", "bac", "trung"]) if (sl[k]) L.push("", `**${VKH_MIEN[k]}**`, "", ...sl[k].map((x) => `- ${vkhNoCite(x)}`));
  L.push("", "## Trình tự", "", ...r.trinh_tu.map((x, i) => `${i + 1}. ${vkhNoCite(x)}`), "");
  L.push("## Nguồn", "", ...r.nguon.map((n) => `- ${n.ten}${n.url ? ` (${n.url})` : ""}`), "",
    "Bản phổ thông KHK soạn lại theo khung chung của các bản đã so. Nhà có lệ riêng thì theo lệ nhà.", "");
  return L.join("\n");
}

function vkhSave(r) {
  const url = URL.createObjectURL(new Blob([vkhMd(r)], { type: "text/markdown;charset=utf-8" }));
  const a = h("a", { href: url, download: `van-khan-${r.id}-${r.ngay.duong}.md`, hidden: true });
  document.body.append(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

// Bản in: trang trắng chữ đen, đủ bài khấn, sắm lễ, trình tự. Trên hộp thoại in chọn "Lưu thành PDF" để có file.
function vkhPrint(r) {
  const sl = r.sam_le;
  const ul = (xs) => h("ul", {}, xs.map((x) => h("li", {}, vkhNoCite(x))));
  const sheet = h("div", { class: "vkh-print" },
    h("h1", {}, r.ten),
    h("p", { class: "vkh-print-date" }, `Ngày cúng ${r.ngay.duong.split("-").reverse().join("/")} dương lịch. ${vkhAm(r)}.`),
    ...r.bai_khan.map((s) => h("section", {}, h("h2", {}, s.ten), s.noi_khan ? h("p", { class: "vkh-print-noi" }, s.noi_khan) : null,
      ...s.loi.map((x) => h("p", {}, vkhPlain(x))))),
    h("section", { class: "vkh-print-break" }, h("h2", {}, "Sắm lễ"), ul(sl.chung || []),
      ...["nam", "bac", "trung"].filter((k) => sl[k]).map((k) => [h("h3", {}, VKH_MIEN[k]), ul(sl[k])]).flat(),
      h("h2", {}, "Trình tự"), h("ol", {}, r.trinh_tu.map((x) => h("li", {}, vkhNoCite(x))))));
  for (const old of document.querySelectorAll(".vkh-print")) old.remove();
  const done = () => { sheet.remove(); document.body.classList.remove("vkh-printing"); window.removeEventListener("afterprint", done); };
  document.body.append(sheet);
  document.body.classList.add("vkh-printing");
  window.addEventListener("afterprint", done);
  window.print();
}

// Một dòng lời khấn: chỗ trống người dùng ({tin_chu}…) điền từ máy này; chưa có thì hiện "……" mờ.
function vkhLine(text) {
  const out = [];
  let last = 0;
  for (const m of text.matchAll(/\{([a-z_]+)\}/g)) {
    out.push(text.slice(last, m.index));
    const v = vkhGet(m[1]).trim();
    out.push(v ? h("b", { class: "vkh-val" }, v) : h("span", { class: "vkh-blank", title: "Điền ở ô phía trên" }, "……"));
    last = m.index + m[0].length;
  }
  out.push(text.slice(last));
  return out;
}

function vkhView(r) {
  const back = h("button", { type: "button", class: "ghost small vkh-back", onclick: () => { vkhBai = ""; vkhHome(); } }, "‹ Các lễ");
  // Ô ngày dùng chung của web (app.js). Gõ xong ngày khác (rời ô hoặc bấm Enter), đủ và có thật, thì soạn lại bài theo ngày đó.
  const date = dateBox({ value: r.ngay.duong, label: "Ngày cúng (dương lịch)", lazy: true,
    onchange: (v) => { if (v && v !== r.ngay.duong) { vkhNgay = v; vkhOpen(r.id, true); } } });
  const phatSeg = h("div", { class: "vkh-seg", role: "group", "aria-label": "Câu Nam mô" },
    ...[["1", "Có câu Nam mô"], ["0", "Không"]].map(([v, t]) => h("button", { type: "button", "aria-pressed": String((vkhPhat() ? "1" : "0") === v),
      onclick: () => { store.set(VKH_KEY + "phat", v); vkhOpen(r.id, true); } }, t)));
  const body = h("div", { class: "vkh-body" });
  const fields = h("div", { class: "vkh-fields" }, r.truong.map((f) =>
    h("label", { class: "row" }, h("span", {}, vkhLabel(f.key)),
      h("input", { type: "text", maxlength: 120, value: vkhGet(f.key), placeholder: vkhHint(f.key), autocomplete: "off",
        oninput: (e) => { store.set(VKH_KEY + f.key, e.target.value); if (vkhTab === "bai") vkhDraw(body, r); } }))));
  const tabs = h("div", { class: "vkh-tabs", role: "tablist", "aria-label": "Phần của lễ" });
  for (const [k, t] of VKH_TAB) tabs.append(h("button", { type: "button", role: "tab", "data-key": k,
    onclick: () => {
      const dir = VKH_TAB.findIndex(([x]) => x === k) - VKH_TAB.findIndex(([x]) => x === vkhTab);
      vkhTab = k; vkhTabs(tabs); vkhDraw(body, r);
      if (dir && window.khkChuyen) window.khkChuyen.the(body, dir); // phần mới hiện dần, trượt theo hướng thẻ
    } }, t));
  vkhTabs(tabs);
  tabKeys(tabs);
  vkhDraw(body, r);
  return h("section", { class: "vkh vkh-one" },
    h("div", { class: "vkh-head" }, back),
    h("div", { class: "card vkh-top" },
      h("h2", { class: "serif" }, r.ten),
      h("p", { class: "vkh-khi" }, vkhNoCite(r.khi_cung)),
      h("div", { class: "vkh-when" }, h("div", { class: "row" }, h("span", { class: "lbl" }, "Ngày cúng"), date), h("p", { class: "vkh-am" }, vkhAm(r))),
      r.truong.length ? fields : null,
      r.truong.length ? h("small", { class: "hint" }, "Tên và địa chỉ chỉ lưu trên máy này, không gửi đi.") : null,
      phatSeg),
    tabs, body,
    h("div", { class: "vkh-out", role: "group", "aria-label": "Tải về, in" },
      h("button", { type: "button", class: "vkh-read-btn", onclick: () => vkhSave(r) }, "Tải file .md"),
      h("button", { type: "button", class: "vkh-read-btn", onclick: () => vkhPrint(r) }, "In hoặc lưu PDF")),
    vkhMore(r));
}

const vkhLabel = (k) => ({ tin_chu: "Người khấn", dia_chi: "Nơi ở", ho: "Họ gia tiên", nguoi_mat: "Người được cúng", ten_be: "Tên bé" })[k] || k;
const vkhHint = (k) => ({ tin_chu: "Nguyễn Văn A", dia_chi: "Phường, quận, tỉnh", ho: "Nguyễn", nguoi_mat: "Hiển khảo Nguyễn Văn B", ten_be: "Nguyễn Minh An" })[k] || "";

function vkhTabs(tabs) {
  for (const b of tabs.children) b.setAttribute("aria-selected", String(b.dataset.key === vkhTab));
  tabSync(tabs);
}

function vkhDraw(body, r) {
  if (vkhTab === "sam") {
    const s = r.sam_le;
    body.replaceChildren(h("div", { class: "card vkh-sam" },
      h("ul", { class: "vkh-ul" }, (s.chung || []).map((x) => h("li", {}, vkhNoCite(x)))),
      s.nam ? h("div", { class: "vkh-mien nam" }, h("h3", {}, VKH_MIEN.nam), h("ul", { class: "vkh-ul" }, s.nam.map((x) => h("li", {}, vkhNoCite(x))))) : null,
      ...["bac", "trung"].filter((k) => s[k]).map((k) => h("details", { class: "vkh-mien" }, h("summary", {}, VKH_MIEN[k]), h("ul", { class: "vkh-ul" }, s[k].map((x) => h("li", {}, vkhNoCite(x))))))));
    return;
  }
  if (vkhTab === "trinh") {
    body.replaceChildren(h("div", { class: "card" }, h("ol", { class: "vkh-ol" }, r.trinh_tu.map((x) => h("li", {}, vkhNoCite(x))))));
    return;
  }
  body.replaceChildren(...r.bai_khan.map((s) => h("article", { class: "card vkh-bai" },
    h("div", { class: "vkh-bai-head" },
      h("div", {}, h("h3", { class: "serif" }, s.ten), s.noi_khan ? h("small", {}, s.noi_khan) : null),
      h("button", { type: "button", class: "vkh-read-btn", onclick: () => vkhRead(s) }, "Đọc khi khấn")),
    h("div", { class: "vkh-loi" }, s.loi.map((x) => h("p", {}, vkhLine(x)))))));
}

// Ghi chú, chỗ các bản khác nhau, nguồn: gấp lại, ai cần mới mở.
function vkhMore(r) {
  const di = r.di_ban || [];
  return h("div", { class: "vkh-more" },
    (r.ghi_chu || []).length || di.length ? h("details", { class: "card vkh-det" }, h("summary", {}, "Ghi chú và chỗ các bản khác nhau"),
      (r.ghi_chu || []).length ? h("ul", { class: "vkh-ul" }, r.ghi_chu.map((x) => h("li", {}, vkhNoCite(x)))) : null,
      di.length ? h("dl", { class: "vkh-di" }, di.map((x) => [h("dt", {}, x.muc), h("dd", {}, vkhNoCite(x.ghi))])) : null) : null,
    h("details", { class: "card vkh-det" }, h("summary", {}, `Nguồn (${r.nguon.length})`),
      h("ul", { class: "vkh-ul vkh-src" }, r.nguon.map((n) => h("li", {}, n.url ? h("a", { href: n.url, target: "_blank", rel: "noopener noreferrer" }, n.ten, " ↗") : n.ten)))));
}

// Đọc khi khấn: toàn màn hình, chữ rất to, giữ màn hình sáng nếu trình duyệt cho.
async function vkhRead(s) {
  const close = () => { wrap.remove(); document.removeEventListener("keydown", esc); if (vkhLock) { vkhLock.release().catch(() => {}); vkhLock = null; } };
  const esc = (e) => { if (e.key === "Escape") close(); };
  const btn = h("button", { type: "button", class: "vkh-close", "aria-label": "Đóng", onclick: close }, "Đóng");
  const wrap = h("div", { class: "vkh-read", role: "dialog", "aria-modal": "true", "aria-label": s.ten },
    h("div", { class: "vkh-read-bar" }, h("strong", { class: "serif" }, s.ten), btn),
    h("div", { class: "vkh-read-text" }, s.loi.map((x) => h("p", {}, vkhLine(x)))));
  document.body.append(wrap);
  document.addEventListener("keydown", esc);
  btn.focus();
  try { if ("wakeLock" in navigator) vkhLock = await navigator.wakeLock.request("screen"); } catch { vkhLock = null; }
}
