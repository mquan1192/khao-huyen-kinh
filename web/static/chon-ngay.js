/* Chọn ngày theo việc, dạng lịch năm/tháng. Dùng các hàm chung của app.js (h, $, api, store, loading, showError…),
   nạp trước app.js nhưng chỉ chạy khi app.js gọi showChonNgay(). Không lưu ngày sinh lên máy chủ. */
"use strict";

const CN_KEY = "khk.chonngay";
const CN_ACTIONS = [
  ["嫁娶", "Cưới gả", "囍"], ["納采問名", "Dạm hỏi", "聘"], ["興造動土", "Động thổ", "土"], ["修造動土", "Sửa nhà", "修"],
  ["移徙", "Chuyển nhà", "宅"], ["開市", "Khai trương", "市"], ["交易", "Giao dịch", "易"], ["出行", "Xuất hành", "行"],
  ["安葬", "An táng", "葬"],
];
const CN_HOUSE = new Set(["興造動土", "修造動土", "移徙", "安牀"]);
const CN_SITTING = [["", "(chưa rõ, bỏ qua)"], ["子", "Tý · lưng quay Bắc"], ["丑", "Sửu · Đông Bắc lệch Bắc"], ["寅", "Dần · Đông Bắc lệch Đông"],
  ["卯", "Mão · lưng quay Đông"], ["辰", "Thìn · Đông Nam lệch Đông"], ["巳", "Tỵ · Đông Nam lệch Nam"], ["午", "Ngọ · lưng quay Nam"],
  ["未", "Mùi · Tây Nam lệch Nam"], ["申", "Thân · Tây Nam lệch Tây"], ["酉", "Dậu · lưng quay Tây"], ["戌", "Tuất · Tây Bắc lệch Tây"],
  ["亥", "Hợi · Tây Bắc lệch Bắc"]];
// Dùng khi chưa tải được bảng vai từ máy chủ (api/xem-ngay/roles).
const CN_ROLES_FALLBACK = [{ key: "chinh", vi: "Người làm việc", main: true, first: true }, { key: "khac", vi: "Người đi cùng", main: false }];
const WD = ["", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy", "Chủ nhật"];
const MONTH_VI = (m) => `Tháng ${m}`;

let cnData = null;      // kết quả API gần nhất
let cnView = "year";    // "year" | "month"
let cnMonth = 1;

function cnLoad() { try { return JSON.parse(store.get(CN_KEY) || "{}"); } catch { return {}; } }

function showChonNgay() {
  current = null;
  setNav("chon-ngay");
  $("mon-title").textContent = "Chọn ngày";
  $("mon-desc").textContent = "Chọn việc, nhập ngày sinh theo vai, xem cả năm trên lịch.";
  $("mon-glyph").textContent = "擇";
  const form = $("form");
  form.classList.remove("done");
  const last = cnLoad();
  let laso = {};
  try { laso = JSON.parse(store.get("khk.laso") || "{}"); } catch { laso = {}; }
  const p2 = (x) => String(x).padStart(2, "0");
  const fromLaso = laso.cal === "solar" && laso.y ? `${laso.y}-${p2(laso.m)}-${p2(laso.d)}` : "";
  // Mỗi việc nhớ riêng danh sách người của nó (đổi việc rồi quay lại không mất ngày sinh đã nhập).
  const mem = { ...(last.by_action || {}) };
  if (last.people && last.people.length && last.action) mem[last.action] = last.people;
  let shownAct = null;
  const action = last.action || "嫁娶";
  const year = new Date().getFullYear();

  const actGrid = h("div", { class: "acts", role: "radiogroup", "aria-label": "Việc" }, CN_ACTIONS.map(([han, vi, g]) =>
    h("label", { class: "act" }, h("input", { type: "radio", name: "act", value: han, checked: han === action }),
      h("span", {}, h("b", { class: "glyph", "aria-hidden": "true" }, g), vi))));
  const other = h("select", { name: "other", "aria-label": "Việc khác" }, h("option", { value: "" }, "Việc khác…"));
  api("api/trach-nhat/actions").then((r) => {
    if (!r.ok) return;
    for (const [han, vi] of Object.entries(r.actions)) other.append(h("option", { value: han, selected: han === action && !CN_ACTIONS.some((a) => a[0] === han) }, `${vi} ${han}`));
  });
  // Người theo vai của từng việc: vai chính hiện sẵn, "+ Thêm người" để thêm vai phụ (bố mẹ, người mượn tuổi…).
  const plist = h("div", { class: "people" });
  let roleSet = CN_ROLES_FALLBACK, maxPeople = 6;
  const roleOf = (key) => roleSet.find((r) => r.key === key) || roleSet[roleSet.length - 1];
  const addPerson = (p) => {
    const sel = h("select", { name: "prole", "aria-label": "Vai" }, roleSet.map((r) => h("option", { value: r.key, selected: r.key === p.role }, r.vi)));
    const hint = h("small", { class: "hint role-hint" });
    const row = h("div", { class: "person" },
      sel,
      h("input", { name: "pname", "aria-label": "Tên (tùy chọn)", placeholder: "Tên (tùy chọn)", value: p.name || "", maxlength: 40 }),
      h("input", { name: "pbirth", type: "date", "aria-label": "Ngày sinh dương lịch", title: "Ngày sinh dương lịch", min: "1900-01-01", value: p.birth_date || "" }),
      h("button", { type: "button", class: "ghost small del", "aria-label": "Bỏ người này", onclick: () => { row.remove(); syncAdd(); } }, "✕"),
      hint);
    const syncRole = () => { const r = roleOf(sel.value); row.classList.toggle("main", !!r.main); hint.textContent = r.hint_vi || ""; hint.hidden = !r.hint_vi; };
    sel.addEventListener("change", syncRole);
    syncRole();
    plist.append(row);
    syncAdd();
  };
  const addBtn = h("button", { type: "button", class: "ghost small", onclick: () => {
    const used = new Set([...plist.querySelectorAll('[name="prole"]')].map((x) => x.value));
    const next = roleSet.find((r) => !r.first && !used.has(r.key)) || roleSet[roleSet.length - 1];
    addPerson({ role: next.key });
  } }, "+ Thêm người");
  const syncAdd = () => { addBtn.hidden = plist.children.length >= maxPeople; for (const d of plist.querySelectorAll(".del")) d.hidden = plist.children.length <= 1; };
  const readPeople = () => [...plist.querySelectorAll(".person")].map((row) => ({
    role: row.querySelector('[name="prole"]').value, name: row.querySelector('[name="pname"]').value.trim(),
    birth_date: row.querySelector('[name="pbirth"]').value }));
  // Vẽ lại các dòng người cho một việc: người chưa có vai (dữ liệu cũ) được xếp lần lượt vào các vai chính;
  // vai chính còn thiếu thì thêm dòng trống.
  const setRoles = (roles, keep) => {
    roleSet = roles && roles.length ? roles : CN_ROLES_FALLBACK;
    const firsts = roleSet.filter((r) => r.first);
    const out = [], used = new Set();
    keep.filter((p) => p.birth_date || p.name).forEach((p) => {
      let key = roleSet.some((r) => r.key === p.role) ? p.role : null;
      if (!key) { const f = firsts.find((r) => !used.has(r.key)); key = (f || roleSet[roleSet.length - 1]).key; }
      used.add(key);
      out.push({ ...p, role: key });
    });
    for (const r of firsts) if (!used.has(r.key) && out.length < maxPeople) out.push({ role: r.key });
    out.sort((x, y) => roleSet.findIndex((r) => r.key === x.role) - roleSet.findIndex((r) => r.key === y.role));
    plist.replaceChildren();
    out.slice(0, maxPeople).forEach(addPerson);
  };
  const site = h("label", { class: "row site wide" }, h("span", {}, "Nhà tọa (hướng lưng nhà)"),
    h("select", { name: "site" }, CN_SITTING.map(([v, t]) => h("option", { value: v, selected: v === (last.site || "") }, t))),
    h("small", { class: "hint" }, "Việc nhà cần tọa hướng để xét xung; chưa rõ thì ngày chỉ ở mức xem lại."));
  const yearSel = h("select", { name: "year" }, [year, year + 1, year + 2].map((y) => h("option", { value: y, selected: y === (last.year || year) }, `Năm ${y}`)));

  form.replaceChildren(
    h("div", { class: "row wide" }, h("span", { class: "lbl" }, "Việc"), actGrid, other),
    h("div", { class: "row wide" }, h("span", { class: "lbl" }, "Người · ngày sinh dương lịch"), plist, addBtn),
    site,
    h("label", { class: "row" }, h("span", {}, "Xem trong"), yearSel),
    h("div", { class: "actions" }, h("button", { type: "submit" }, "Xem lịch")));
  const curAction = () => other.value || (form.querySelector('[name="act"]:checked') || {}).value;
  let rolesAll = null;  // bảng vai từ máy chủ; chưa có thì chưa vẽ dòng người
  const sync = () => {
    const act = curAction();
    site.hidden = !CN_HOUSE.has(act);
    if (!rolesAll) return;
    const rs = rolesAll.roles[act] || rolesAll.default;
    if (shownAct && shownAct !== act) mem[shownAct] = readPeople();
    let src = shownAct === act ? readPeople() : mem[act];
    if (!src) {
      // Việc chưa nhập lần nào: mang theo những người có vai dùng chung với việc vừa rời (chủ nhà, người thân…);
      // nếu không có ai thì lấy ngày sinh ở "Xem lá số" cho vai chính (xem cưới: nam là chú rể, nữ là cô dâu).
      src = (shownAct ? mem[shownAct] || [] : []).filter((p) => p.birth_date && rs.some((r) => r.key === p.role));
      if (!src.some((p) => (rs.find((r) => r.key === p.role) || {}).main) && fromLaso) {
        const own = rs.find((r) => r.key === (laso.g === "nam" ? "chu_re" : "co_dau")) || rs[0];
        src.unshift({ name: "", birth_date: fromLaso, role: own.key });
      }
    }
    setRoles(rs, src);
    shownAct = act;
  };
  api("api/xem-ngay/roles").then((r) => {
    rolesAll = r.ok ? r : { roles: {}, default: CN_ROLES_FALLBACK };
    maxPeople = r.max_people || 6;
    sync();
  });
  form.cnMem = () => ({ ...mem, [curAction()]: readPeople() });
  other.addEventListener("change", () => { if (other.value) for (const r of form.querySelectorAll('[name="act"]')) r.checked = false; sync(); });
  for (const r of form.querySelectorAll('[name="act"]')) r.addEventListener("change", () => { other.value = ""; sync(); });
  sync();
  form.onsubmit = (e) => { e.preventDefault(); submitChonNgay(curAction()); };
  form.oninput = null; form.onchange = null;
  $("result").replaceChildren();
}

async function submitChonNgay(action) {
  const form = $("form");
  const people = [...form.querySelectorAll(".person")].map((row) => ({
    role: row.querySelector('[name="prole"]').value,
    name: row.querySelector('[name="pname"]').value.trim(),
    birth_date: row.querySelector('[name="pbirth"]').value,
  })).filter((p) => p.birth_date);
  if (!people.length) { const f = form.querySelector('[name="pbirth"]'); if (f) { f.setCustomValidity("Nhập ngày sinh ít nhất một người"); f.reportValidity(); f.oninput = () => f.setCustomValidity(""); } return; }
  const year = Number(form.querySelector('[name="year"]').value);
  const siteVal = form.querySelector('[name="site"]').value;
  store.set(CN_KEY, JSON.stringify({ action, people, year, site: siteVal, by_action: form.cnMem ? form.cnMem() : {} }));
  const body = { action, start_date: `${year}-01-01`, end_date: `${year}-12-31`, people };
  if (siteVal && CN_HOUSE.has(action)) body.site = { sitting_branch: siteVal };
  const box = $("result");
  box.replaceChildren(loading());
  const r = await api("api/xem-ngay", body);
  if (!r.ok) return showError(box, r);
  cnData = r;
  const today = new Date();
  cnMonth = today.getFullYear() === year ? today.getMonth() + 1 : 1;
  cnView = "year";
  collapseForm([r.action_vi, `Năm ${year}`, ...r.people.map((p) => `${p.name === p.role_vi || !p.role_vi ? p.name : `${p.role_vi} ${p.name}`} · ${p.year_ganzhi_vi}`)].concat(r.site ? [`Tọa ${r.site.sitting_branch}`] : []));
  renderChonNgay();
}

function cnLevel(key) { return (cnData.scale || []).find((s) => s.key === key) || {}; }

function renderChonNgay() {
  const r = cnData;
  const box = $("result");
  const byDate = new Map(r.days.map((d) => [d.date, d]));
  const legend = h("div", { class: "cn-legend" }, r.scale.map((s) =>
    h("details", { class: `lv lv-${s.key}` }, h("summary", {}, h("i", { class: "sw", "aria-hidden": "true" }), h("b", {}, s.vi), ` ${s.min}–${s.max} điểm `, h("span", { class: "n" }, `· ${r.counts[s.key] || 0} ngày`), h("span", { class: "info", "aria-label": "Giải thích" }, "ⓘ")),
      h("p", {}, s.rule_vi))));
  const scaleNote = h("p", { class: "hint cn-note" }, "Điểm chỉ là cách hiện mức của sách (đạt lọc chặt, cần xem lại, kỵ) cho dễ nhìn, không phải xác suất.");
  const best = r.days.filter((d) => d.score >= 7).sort((a, b) => b.score - a.score || a.date.localeCompare(b.date)).slice(0, 6);
  const bestRow = best.length ? h("div", { class: "cn-best" }, h("span", { class: "lbl" }, "Ngày điểm cao nhất"),
    h("div", { class: "chips" }, best.map((d) => h("button", { type: "button", class: `chip lv-${d.level}`, onclick: () => cnDetail(d) },
      `${d.date.slice(8)}/${d.date.slice(5, 7)}`, h("small", {}, ` ${d.score}đ`))))) :
    h("p", { class: "hint" }, "Không có ngày đạt lọc chặt trong năm này cho việc này" + (r.needs_site ? " (chưa khai tọa nhà nên tối đa là mức xem lại)." : "."));
  const tuc = cnTucViet(r);
  const toggle = h("div", { class: "seg cn-view" },
    h("label", {}, h("input", { type: "radio", name: "cnv", checked: cnView === "year", onchange: () => { cnView = "year"; renderChonNgay(); } }), h("span", {}, "Cả năm")),
    h("label", {}, h("input", { type: "radio", name: "cnv", checked: cnView === "month", onchange: () => { cnView = "month"; renderChonNgay(); } }), h("span", {}, "Từng tháng")));
  const year = Number(r.range[0].slice(0, 4));
  let cal;
  if (cnView === "year") {
    cal = h("div", { class: "cn-year" }, Array.from({ length: 12 }, (_, i) => cnMonthGrid(year, i + 1, byDate, true)));
  } else {
    cal = h("div", { class: "cn-month-wrap" },
      h("div", { class: "cn-month-nav" },
        h("button", { type: "button", class: "ghost small", "aria-label": "Tháng trước", disabled: cnMonth <= 1, onclick: () => { cnMonth--; renderChonNgay(); } }, "‹"),
        h("strong", { class: "serif" }, `${MONTH_VI(cnMonth)} · ${year}`),
        h("button", { type: "button", class: "ghost small", "aria-label": "Tháng sau", disabled: cnMonth >= 12, onclick: () => { cnMonth++; renderChonNgay(); } }, "›")),
      cnMonthGrid(year, cnMonth, byDate, false));
  }
  box.replaceChildren(
    h("div", { class: "card cn-head" }, h("div", { class: "cn-top" }, h("strong", { class: "serif" }, `${r.action_vi} · ${year}`), toggle), legend, scaleNote, bestRow),
    tuc, cal, h("div", { id: "cn-detail" }), warnings(r));
  postHeight();
}

function cnMonthGrid(year, month, byDate, mini) {
  const first = new Date(year, month - 1, 1);
  const days = new Date(year, month, 0).getDate();
  const lead = (first.getDay() + 6) % 7;  // tuần bắt đầu Thứ Hai
  const p2 = (x) => String(x).padStart(2, "0");
  const todayIso = (() => { const t = new Date(); return `${t.getFullYear()}-${p2(t.getMonth() + 1)}-${p2(t.getDate())}`; })();
  const cells = [];
  for (let i = 0; i < lead; i++) cells.push(h("span", { class: "d empty", "aria-hidden": "true" }));
  for (let d = 1; d <= days; d++) {
    const iso = `${year}-${p2(month)}-${p2(d)}`;
    const x = byDate.get(iso);
    const lab = x ? `${d}/${month}: ${x.level_vi} ${x.score} điểm${(x.tuc_ngay || []).map((t) => ", " + t.vi).join("")}` : `${d}/${month}`;
    const cell = h("button", { type: "button", class: `d ${x ? "lv-" + x.level : ""}${iso === todayIso ? " today" : ""}${x && (x.tuc_ngay || []).length ? " folk" : ""}`, "aria-label": lab, title: lab, onclick: x ? () => cnDetail(x) : null },
      h("span", { class: "sd" }, d),
      !mini && x && x.lunar ? h("span", { class: "ld" }, x.lunar.day === 1 ? `${x.lunar.day}/${x.lunar.month}` : x.lunar.day) : null,
      !mini && x ? h("span", { class: "sc" }, x.score) : null);
    cells.push(cell);
  }
  const head = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"].map((t) => h("span", { class: "wd" }, t));
  const title = mini ? h("button", { type: "button", class: "mt serif", onclick: () => { cnView = "month"; cnMonth = month; renderChonNgay(); } }, MONTH_VI(month)) : null;
  return h("div", { class: `cn-grid card ${mini ? "mini" : "big"}` }, title, h("div", { class: "days" }, head, cells));
}

function cnTucViet(r) {
  const items = (r.tuc_viet || []);
  if (!items.length) return null;
  const hit = items.filter((t) => t.flags.length);
  return h("details", { class: "card cn-tuc", open: hit.length > 0 },
    h("summary", {}, h("b", {}, "Tục lệ Việt"), " ", hit.length ? h("span", { class: "warn-txt" }, `${hit.length} năm có phạm`) : h("span", { class: "ok-txt" }, "không phạm"), h("span", { class: "info" }, " ⓘ")),
    h("p", { class: "hint" }, "Tục dân gian Việt, xét đúng vai (cưới: cô dâu; làm nhà: chủ nhà hoặc người mượn tuổi). Tính theo tuổi mụ; báo riêng, không tính vào điểm."),
    h("ul", {}, items.map((t) => h("li", {}, h("b", {}, t.person), ` · năm âm ${t.lunar_year_vi} · ${t.tuoi_mu} tuổi mụ: `,
      t.flags.length ? t.flags.map((f) => h("span", { class: "chip warn", title: f.note_vi || "" }, f.vi, f.note_vi ? h("small", {}, " · thuộc 8 tuổi không kỵ") : null)) : h("span", { class: "ok-txt" }, "không phạm")))),
    (r.people || []).filter((p) => p.note_vi).map((p) => h("p", { class: "hint" }, p.note_vi)));
}

function cnDetail(x) {
  const lv = cnLevel(x.level);
  const names = (xs) => xs.length ? xs.map((n) => h("span", { class: "chip", title: n.han }, n.vi, h("small", { class: "han", lang: "zh" }, ` ${n.han}`))) : "–";
  const p = (x.lunar ? `${x.lunar.day}/${x.lunar.month}${x.lunar.is_leap ? " nhuận" : ""} âm lịch` : "");
  const tuc = (cnData.tuc_viet || []).filter((t) => x.lunar && t.lunar_year === x.lunar.year && t.flags.length);
  // Giờ hoàng đạo theo chi ngày; đánh dấu giờ bị loại (phá, hình với ngày) và giờ trùng với giờ hợp của sách.
  const off = new Set(x.hd_off || []), liked = new Set(x.hours.filter((g) => g.relation && g.relation !== "NEUTRAL").map((g) => g.branch));
  const hd = ((cnData.hoang_dao || {})[x.day_ganzhi[1]] || []).map((g) => ({ ...g, off: off.has(g.branch), both: liked.has(g.branch) && !off.has(g.branch) }));
  const panel = h("div", { class: `card cn-day lv-${x.level}`, role: "dialog", "aria-label": `Ngày ${x.date}` },
    h("div", { class: "cn-day-head" },
      h("div", {}, h("strong", { class: "serif" }, `${WD[x.weekday]}, ${x.date.split("-").reverse().join("/")}`), h("div", { class: "hint" }, `${p} · ngày ${x.day_ganzhi_vi || ""} ${x.day_ganzhi}`)),
      h("div", { class: "badge" }, h("b", {}, x.score), h("small", {}, lv.vi || ""))),
    h("dl", {},
      h("dt", {}, "Sách"), h("dd", {}, x.decision_vi || ""),
      h("dt", {}, "Nghi khớp"), h("dd", {}, names(x.yi)),
      h("dt", {}, "Kỵ khớp"), h("dd", {}, names(x.ji)),
      x.supports.length ? h("dt", {}, "Hợp tuổi") : null, x.supports.length ? h("dd", {}, x.supports.map((c) => `${c.person}: ${c.relation_vi}`).join(" · ")) : null,
      x.conflicts.length ? h("dt", {}, "Xung tuổi") : null, x.conflicts.length ? h("dd", { class: "warn-txt" }, x.conflicts.map((c) => `${c.person}: ${c.relation_vi}`).join(" · ")) : null,
      (x.conflicts_other || []).length ? h("dt", {}, "Nên tránh mặt") : null, (x.conflicts_other || []).length ? h("dd", {}, x.conflicts_other.map((c) => `${c.person}: ${c.relation_vi}`).join(" · ")) : null,
      h("dt", {}, "Giờ dùng được"), h("dd", {}, x.hours.slice(0, 6).map((g) => h("span", { class: "chip" }, `${g.branch_vi} ${g.window}`, g.relation_vi ? h("small", {}, ` ${g.relation_vi}`) : null))),
      hd.length ? h("dt", {}, "Giờ hoàng đạo") : null, hd.length ? h("dd", {}, hd.map((g) => h("span", { class: `chip hd${g.off ? " off" : ""}${g.both ? " both" : ""}`, title: g.off ? "Giờ này phá hoặc hình với ngày" : g.than }, `${g.branch_vi} ${g.window}`, h("small", {}, ` ${g.than_vi}`)))) : null,
      (x.tuc_ngay || []).length ? h("dt", {}, "Ngày kỵ dân gian") : null, (x.tuc_ngay || []).length ? h("dd", {}, x.tuc_ngay.map((t) => h("span", { class: "chip warn" }, t.vi))) : null,
      x.reasons_vi.length ? h("dt", {}, "Cần xem lại vì") : null, x.reasons_vi.length ? h("dd", {}, x.reasons_vi.join("; ")) : null,
      tuc.length ? h("dt", {}, "Tục lệ Việt") : null, tuc.length ? h("dd", {}, tuc.map((t) => h("span", { class: "chip warn" }, `${t.person}: ${t.flags.map((f) => f.vi).join(", ")}`))) : null),
    h("p", { class: "hint" }, `Điểm ${x.score}/10 · mức ${lv.vi}: ${lv.rule_vi || ""} Giờ: ${x.hour_source_vi || ""}.`),
    h("button", { type: "button", class: "ghost small", onclick: () => { slot.replaceChildren(); } }, "Đóng"));
  const slot = $("cn-detail");
  slot.replaceChildren(panel);
  panel.scrollIntoView({ behavior: "smooth", block: "nearest" });
  if (window.khkFx) window.khkFx.refresh(panel);
}
