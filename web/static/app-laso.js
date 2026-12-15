/* Trang Xem lá số: nhập ngày giờ sinh một lần, xem Tử Vi, Bát Tự, Sổ vận mệnh.
   Tách từ app.js (audit 15/12/2026). Các tệp app-*.js là script thường (defer), chạy theo thứ tự trong index.html
   và dùng chung biến toàn cục; app.js nạp cuối cùng và gọi boot(). */
"use strict";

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
