/* Lịch vạn niên: lịch tháng âm dương, chạm một ngày để xem can chi, tiết khí, trực, giờ hoàng đạo.
   Dùng các hàm chung của app.js (h, $, api, loading, showError…), nạp trước app.js nhưng chỉ chạy khi app.js gọi showLich().
   Dữ liệu lấy từ POST api/lich-thang; không có dữ liệu cá nhân. */
"use strict";

const LV_MIN = 1901, LV_MAX = 2100;
const LV_WD = ["", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy", "Chủ nhật"];
const lvCache = new Map();   // "năm-tháng" → kết quả API
let lvY = 0, lvM = 0, lvSel = "";

const lvP2 = (x) => String(x).padStart(2, "0");
const lvDM = (iso) => `${Number(iso.slice(8))}/${Number(iso.slice(5, 7))}`;
function lvToday() { const t = new Date(); return `${t.getFullYear()}-${lvP2(t.getMonth() + 1)}-${lvP2(t.getDate())}`; }

function showLich() {
  current = null;
  setNav("lich-van-nien");
  $("mon-title").textContent = "Lịch vạn niên";
  $("mon-desc").textContent = "";
  $("mon-glyph").textContent = "曆";
  const form = $("form");
  form.classList.remove("done");
  if (!lvY) { lvSel = lvToday(); lvY = Number(lvSel.slice(0, 4)); lvM = Number(lvSel.slice(5, 7)); }

  const mSel = h("select", { name: "m", "aria-label": "Tháng" }, Array.from({ length: 12 }, (_, i) => h("option", { value: i + 1 }, `Tháng ${i + 1}`)));
  const yInp = h("input", { name: "y", type: "number", min: LV_MIN, max: LV_MAX, step: 1, inputmode: "numeric", "aria-label": "Năm" });
  const go = (y, m, day) => {
    if (m < 1) { m = 12; y--; } else if (m > 12) { m = 1; y++; }
    if (!Number.isInteger(y) || y < LV_MIN || y > LV_MAX) { yInp.value = lvY; return; }
    // Đổi tháng thì giữ số ngày đang xem (ngày 31 sang tháng ngắn hơn thì lùi về cuối tháng).
    const d = Math.min(day || Number(lvSel.slice(8)) || 1, new Date(y, m, 0).getDate());
    lvY = y; lvM = m; lvSel = `${y}-${lvP2(m)}-${lvP2(d)}`;
    mSel.value = m; yInp.value = y;
    now.hidden = lvSel === lvToday();           // chỉ hiện "Hôm nay" khi đang xem ngày khác
    lvLoad();
  };
  const step = (n, label, text) => h("button", { type: "button", class: "ghost small", "aria-label": label, onclick: () => go(lvY, lvM + n) }, text);
  const now = h("button", { type: "button", class: "ghost small lv-now", hidden: lvSel === lvToday(),
    onclick: () => { const t = lvToday(); go(Number(t.slice(0, 4)), Number(t.slice(5, 7)), Number(t.slice(8))); } }, "Hôm nay");
  form.replaceChildren(h("div", { class: "row wide lv-nav" }, step(-1, "Tháng trước", "‹"), mSel, yInp, step(1, "Tháng sau", "›"), now));
  form.lvNow = now;
  mSel.addEventListener("change", () => go(Number(yInp.value) || lvY, Number(mSel.value)));
  yInp.addEventListener("change", () => go(Number(yInp.value), lvM));
  form.onsubmit = (e) => { e.preventDefault(); go(Number(yInp.value), Number(mSel.value)); };
  form.oninput = null; form.onchange = null;
  mSel.value = lvM; yInp.value = lvY;
  lvLoad();
}

async function lvLoad() {
  const key = `${lvY}-${lvM}`, box = $("result");
  let r = lvCache.get(key);
  if (!r) {
    const pending = loading();
    box.replaceChildren(pending);
    r = await api("api/lich-thang", { year: lvY, month: lvM });
    if (!pending.isConnected) return;         // đã chuyển trang hoặc chọn tháng khác
    if (!r.ok) return showError(box, r);
    lvCache.set(key, r);
  }
  lvRender(r);
}

function lvRender(r) {
  const box = $("result");
  const byDate = new Map(r.days.map((d) => [d.date, d]));
  if (!byDate.has(lvSel)) lvSel = r.days[0].date;
  const today = lvToday();
  const lead = (r.days[0].weekday + 6) % 7;      // tuần bắt đầu Thứ Hai
  const cells = [];
  for (let i = 0; i < lead; i++) cells.push(h("span", { class: "d empty", "aria-hidden": "true" }));
  r.days.forEach((x, i) => {
    const l = x.lunar, d = Number(x.date.slice(8));
    const lab = `${d}/${r.month}, âm lịch ${l.day}/${l.month}${l.is_leap ? " nhuận" : ""}, ngày ${x.ganzhi.day.vi}`
      + (x.than.hoang_dao ? ", hoàng đạo" : "") + (x.term ? `, ${x.term.vi}` : "") + x.folk.map((f) => `, ${f.vi}`).join("");
    cells.push(h("button", { type: "button", "data-date": x.date, "aria-label": lab, title: lab, "aria-pressed": String(x.date === lvSel),
      class: `d${x.date === today ? " today" : ""}${x.date === lvSel ? " sel" : ""}${x.weekday === 7 ? " sun" : ""}`, onclick: () => lvPick(r, x.date) },
      h("span", { class: "sd" }, d),
      h("span", { class: `ld${l.day === 1 || l.day === 15 ? " key" : ""}` }, l.day === 1 || i === 0 ? `${l.day}/${l.month}${l.is_leap ? "n" : ""}` : l.day),
      h("span", { class: "cz" }, x.ganzhi.day.vi),
      h("span", { class: "lvm", "aria-hidden": "true" }, x.than.hoang_dao ? h("i", { class: "m-hd" }) : null, x.term ? h("i", { class: "m-tk" }) : null, x.folk.length ? h("i", { class: "m-fk" }) : null)));
  });
  const head = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"].map((t) => h("span", { class: "wd" }, t));
  const lm = r.lunar_months;
  const sum = h("div", { class: "lv-sum" },
    h("span", {}, `Âm lịch tháng ${lm.map((m) => `${m.month}${m.is_leap ? " nhuận" : ""}`).join(", ")} · ${[...new Set(lm.map((m) => m.year_vi))].join(", ")}`),
    h("span", { class: "tk" }, r.terms.map((t) => `${t.vi} ${Number(t.date.slice(8))}`).join(" · ")));
  const legend = h("div", { class: "lv-legend" },
    h("span", {}, h("i", { class: "m-hd" }), "hoàng đạo"), h("span", {}, h("i", { class: "m-tk" }), "tiết khí"), h("span", {}, h("i", { class: "m-fk" }), "ngày kỵ dân gian"));
  box.replaceChildren(
    h("div", { class: "cn-grid card big lv-grid" }, sum, h("div", { class: "days" }, head, cells), legend),
    h("div", { id: "lv-detail" }), warnings(r));
  lvDetail(r, byDate.get(lvSel), false);
  postHeight();
}

function lvPick(r, iso) {
  lvSel = iso;
  if ($("form").lvNow) $("form").lvNow.hidden = iso === lvToday();
  for (const c of $("result").querySelectorAll(".lv-grid .d[data-date]")) {
    const on = c.dataset.date === iso;
    c.classList.toggle("sel", on); c.setAttribute("aria-pressed", String(on));
  }
  lvDetail(r, r.days.find((d) => d.date === iso), true);
}

// Nhãn ngắn trên chip tuổi xung; tên đầy đủ ở thẻ chú giải "Xung mệnh".
const LV_XUNG = { "天剋地衝": "thiên khắc", "天比地衝": "thiên tỷ", "納音剋": "nạp âm khắc" };

function lvDetail(r, x, scroll) {
  const l = x.lunar, [Y, M, D] = x.date.split("-");
  // "01:00-02:59" thành "1–3h" cho gọn.
  const span = (w) => { const a = Number(w.slice(0, 2)); return `${a}–${(a + 2) % 24}h`; };
  const hours = r.hoang_dao[x.ganzhi.day.han[1]] || [];
  const tiet = x.term ? `${x.term.vi} lúc ${x.term.time}` : `${x.tiet.current.vi} từ ${lvDM(x.tiet.current.since)}`;
  const row = (label, body, gloss) => body && (!Array.isArray(body) || body.length) ? [h("dt", gloss ? { "data-gloss": gloss } : {}, label), h("dd", {}, body)] : [];
  const panel = h("div", { class: `card cn-day lv-day${x.than.hoang_dao ? " is-hd" : ""}`, role: "region", "aria-label": `Ngày ${x.date}` },
    h("div", { class: "cn-day-head" },
      h("div", {}, h("strong", { class: "serif" }, `${LV_WD[x.weekday]}, ${Number(D)}/${Number(M)}/${Y}`),
        h("div", { class: "hint" }, `${l.day} tháng ${l.month}${l.is_leap ? " nhuận" : ""} năm ${l.year_vi}`)),
      h("div", { class: "badge", "data-gloss": "Ngày hoàng đạo" }, h("b", { class: "serif" }, x.than.vi), h("small", {}, x.than.hoang_dao ? "hoàng đạo" : "hắc đạo"))),
    h("dl", {},
      // KA-02: tháng, năm can chi đổi theo tiết khí (năm đổi ở Lập Xuân), không theo ngày âm lịch ở dòng trên.
      row("Can chi", [`Ngày ${x.ganzhi.day.vi} · tháng ${x.ganzhi.month.vi} · năm ${x.ganzhi.year.vi} `,
        h("span", { class: "lv-tiet", "data-gloss": "Lập Xuân" }, "(theo tiết khí)"),
        x.ganzhi.year.vi !== l.year_vi ? h("small", { class: "lv-nam" }, `Năm âm lịch (${l.year_vi}) đổi ở mùng 1 Tết; năm can chi (${x.ganzhi.year.vi}) đổi ở Lập Xuân, khoảng 4/2.`) : null]),
      row("Nạp âm", x.nap_am.vi),
      row("Tiết khí", `${tiet} · ${x.tiet.next.vi} ${lvDM(x.tiet.next.at)}`),
      row("Trực", x.truc ? x.truc.vi : ""),
      row("Giờ hoàng đạo", hours.map((g) => h("span", { class: "chip hd", title: g.than_vi }, g.branch_vi, h("small", {}, span(g.window))))),
      row("Sao", h("span", { title: `${x.tu.han} · ${x.tu.chinh.han}` }, x.tu.vi, h("small", { class: "lv-sub" }, x.tu.chinh.vi)), "Nhị thập bát tú"),
      row("Xung tuổi", (x.xung.ages || []).map((a) => h("span", { class: "chip", title: a.years.join(", ") }, a.vi,
        a.kinds.length ? h("small", {}, a.kinds.map((k) => LV_XUNG[k]).join(", ")) : null)), "Xung mệnh"),
      row("Ngày kỵ dân gian", x.folk.length ? x.folk.map((f) => h("span", { class: "chip warn" }, f.vi)) : null),
      row("Thần sát", x.factors.map((f) => h("span", { class: "chip", title: f.han }, f.vi)), "Thần sát trong ngày")),
    x.alt ? h("p", { class: "hint lv-alt" }, `Giao tiết sau 12 giờ. Lịch in tính cả ngày theo tháng mới, nên ghi trực ${x.alt.truc.vi}, ${x.alt.than.vi}.`) : null,
    h("p", { class: "lv-more" }, h("a", { href: "#chon-ngay" }, "Chọn ngày cho một việc")));
  const slot = $("lv-detail");
  slot.replaceChildren(panel);
  if (scroll) panel.scrollIntoView({ behavior: "smooth", block: "nearest" });
  if (window.khkFx) window.khkFx.refresh(panel);
}
