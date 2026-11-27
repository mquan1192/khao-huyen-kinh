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
  if (vkhBai) return vkhOpen(vkhBai);
  vkhHome();
}

async function vkhLoadList() {
  if (vkhList) return vkhList;
  const r = await api("api/van-khan", { action: "list" });
  if (r.ok) vkhList = r;
  return r;
}

async function vkhHome() {
  const box = $("result");
  box.replaceChildren(loading());
  const r = await vkhLoadList();
  if (!r.ok) return showError(box, r);
  if (!r.nhom.some((g) => g.key === vkhNhom)) vkhNhom = r.nhom[0].key;
  const pills = h("div", { class: "vkh-pills", role: "group", "aria-label": "Nhóm lễ" });
  const list = h("div", { class: "vkh-list" });
  const draw = () => {
    for (const b of pills.children) b.setAttribute("aria-pressed", String(b.dataset.key === vkhNhom));
    list.replaceChildren(...r.le.filter((x) => x.nhom === vkhNhom).map((x) =>
      h("button", { type: "button", class: "vkh-le", onclick: () => vkhOpen(x.id) },
        h("strong", { class: "serif" }, x.ten), h("small", {}, x.khi), h("span", { class: "vkh-go", "aria-hidden": "true" }, "›"))));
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
  box.replaceChildren(loading());
  const body = { bai: id, phat: vkhPhat() };
  if (vkhNgay) body.ngay = vkhNgay;
  const r = await api("api/van-khan", body);
  if (!r.ok) { vkhBai = ""; return showError(box, r); }
  vkhLast = r;
  vkhNgay = r.ngay.duong;
  box.replaceChildren(vkhView(r));
}

function vkhAm(r) {
  const a = r.ngay.am;
  return `Âm lịch ${a.day} tháng ${VKH_THANG[a.month - 1]}${a.is_leap ? " nhuận" : ""}, năm ${a.year_vi} · ngày ${r.ngay.can_chi_ngay}`;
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
  const date = h("input", { type: "date", value: r.ngay.duong, "aria-label": "Ngày cúng (dương lịch)",
    onchange: (e) => { if (e.target.value) { vkhNgay = e.target.value; vkhOpen(r.id, true); } } });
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
    onclick: () => { vkhTab = k; vkhTabs(tabs); vkhDraw(body, r); } }, t));
  vkhTabs(tabs);
  vkhDraw(body, r);
  return h("section", { class: "vkh vkh-one" },
    h("div", { class: "vkh-head" }, back),
    h("div", { class: "card vkh-top" },
      h("h2", { class: "serif" }, r.ten),
      h("p", { class: "vkh-khi" }, r.khi_cung),
      h("div", { class: "vkh-when" }, h("label", { class: "row" }, h("span", {}, "Ngày cúng"), date), h("p", { class: "vkh-am" }, vkhAm(r))),
      r.truong.length ? fields : null,
      r.truong.length ? h("small", { class: "hint" }, "Tên và địa chỉ chỉ lưu trên máy này, không gửi đi.") : null,
      phatSeg),
    tabs, body, vkhMore(r));
}

const vkhLabel = (k) => ({ tin_chu: "Người khấn", dia_chi: "Nơi ở", ho: "Họ gia tiên", nguoi_mat: "Người được cúng" })[k] || k;
const vkhHint = (k) => ({ tin_chu: "Nguyễn Văn A", dia_chi: "Phường, quận, tỉnh", ho: "Nguyễn", nguoi_mat: "Hiển khảo Nguyễn Văn B" })[k] || "";

function vkhTabs(tabs) {
  for (const b of tabs.children) b.setAttribute("aria-selected", String(b.dataset.key === vkhTab));
}

function vkhDraw(body, r) {
  if (vkhTab === "sam") {
    const s = r.sam_le;
    body.replaceChildren(h("div", { class: "card vkh-sam" },
      h("ul", { class: "vkh-ul" }, (s.chung || []).map((x) => h("li", {}, x))),
      s.nam ? h("div", { class: "vkh-mien nam" }, h("h3", {}, VKH_MIEN.nam), h("ul", { class: "vkh-ul" }, s.nam.map((x) => h("li", {}, x)))) : null,
      ...["bac", "trung"].filter((k) => s[k]).map((k) => h("details", { class: "vkh-mien" }, h("summary", {}, VKH_MIEN[k]), h("ul", { class: "vkh-ul" }, s[k].map((x) => h("li", {}, x)))))));
    return;
  }
  if (vkhTab === "trinh") {
    body.replaceChildren(h("div", { class: "card" }, h("ol", { class: "vkh-ol" }, r.trinh_tu.map((x) => h("li", {}, x)))));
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
      (r.ghi_chu || []).length ? h("ul", { class: "vkh-ul" }, r.ghi_chu.map((x) => h("li", {}, x))) : null,
      di.length ? h("dl", { class: "vkh-di" }, di.map((x) => [h("dt", {}, x.muc), h("dd", {}, x.ghi)])) : null) : null,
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
