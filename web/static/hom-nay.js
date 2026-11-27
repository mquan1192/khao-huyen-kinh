/* Thẻ "Hôm nay theo KHK": đọc api/hom-nay (công khai, không dữ liệu riêng) và vẽ thẻ nhỏ để nhúng iframe. */
(function () {
  "use strict";

  const $ = (id) => document.getElementById(id);
  const THEME_LABEL = { light: "Sáng", dark: "Tối" };
  // Thứ tự Lạc Thư khi vẽ 3x3: hàng trên 4 9 2, giữa 3 5 7, dưới 8 1 6.
  const LUOSHU = [4, 9, 2, 3, 5, 7, 8, 1, 6];
  // Quái của từng cung (hào dưới lên trên, 1 = dương): Khảm 1, Khôn 2, Chấn 3, Tốn 4, Càn 6, Đoài 7, Cấn 8, Ly 9.
  const GUA = { 1: [0, 1, 0], 2: [0, 0, 0], 3: [1, 0, 0], 4: [0, 1, 1], 6: [1, 1, 1], 7: [1, 1, 0], 8: [0, 0, 1], 9: [1, 0, 1] };
  function triView(no, label) {
    const bits = GUA[no];
    if (!bits) return null;
    return h("span", { class: "tri", role: "img", "aria-label": label, title: label }, bits.map((b) => h("i", { class: b ? "yang" : "yin" })));
  }
  const ELEMENT_CLASS = { "Mộc": "el-Mộc", "Hỏa": "el-Hỏa", "Thổ": "el-Thổ", "Kim": "el-Kim", "Thủy": "el-Thủy" };

  function h(tag, attrs, ...kids) {
    const el = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs || {})) {
      if (v === null || v === undefined || v === false) continue;
      if (k === "class") el.className = v;
      else el.setAttribute(k, v === true ? "" : String(v));
    }
    for (const kid of kids.flat()) {
      if (kid === null || kid === undefined || kid === false) continue;
      el.append(kid instanceof Node ? kid : document.createTextNode(String(kid)));
    }
    return el;
  }

  const store = {
    get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } },
    set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* chế độ riêng tư */ } },
  };

  // Một chạm là đổi Sáng/Tối; chưa chọn thì theo giờ mặt trời ở TP.HCM (theme-boot.js).
  function paintTheme() {
    const root = document.documentElement, theme = root.dataset.theme === "light" ? "light" : "dark";
    const other = THEME_LABEL[theme === "light" ? "dark" : "light"].toLowerCase();
    const auto = root.dataset.themeMode === "auto" ? ", tự đổi theo mặt trời" : "";
    const btn = $("theme-btn");
    $("theme-label").textContent = THEME_LABEL[theme];
    btn.title = "Đang " + THEME_LABEL[theme].toLowerCase() + auto + ". Chạm để đổi sang " + other;
    btn.setAttribute("aria-label", btn.title);
    btn.setAttribute("aria-pressed", String(theme === "dark"));
  }
  function setupTheme() {
    const kt = window.khkTheme;
    paintTheme();
    if (!kt) return;
    $("theme-btn").addEventListener("click", () => { kt.toggle(); paintTheme(); });
    kt.follow(() => { if (document.documentElement.dataset.themeMode === "auto") { kt.apply("auto"); paintTheme(); } });
  }

  function hm(s) { return String(s || "").slice(11, 16); }
  function dmy(s) { const d = String(s || "").slice(0, 10).split("-"); return d.length === 3 ? `${d[2]}/${d[1]}/${d[0]}` : ""; }

  function renderPillars(gz) {
    const cols = [["Năm", gz.year], ["Tháng", gz.month], ["Ngày", gz.day], ["Giờ", gz.hour]];
    $("hn-pillars").replaceChildren(...cols.map(([lab, p], i) => h("div", { class: "hn-pillar" + (i === 2 ? " day" : "") + (i === 3 ? " hour" : "") },
      h("small", {}, lab),
      h("span", { class: "big han", lang: "zh" }, p.han),
      h("span", { class: "vi" }, p.vi))));
  }

  function renderTerm(st) {
    $("hn-term-han").textContent = st.current.han;
    $("hn-term-vi").textContent = st.current.vi;
    const left = Number(st.next.days_left);
    const leftText = left < 1 ? `còn ${Math.max(1, Math.round(left * 24))} giờ` : `còn ${Math.ceil(left)} ngày`;
    $("hn-term-next").replaceChildren(
      h("span", { "aria-hidden": "true" }, "→ "), h("strong", {}, st.next.vi), h("span", { class: "han", lang: "zh" }, " " + st.next.han),
      h("br"), h("small", { title: `${dmy(st.next.at)} ${hm(st.next.at)}` }, leftText));
    const pct = Math.max(0, Math.min(100, Math.round(Number(st.progress) * 1000) / 10));
    $("hn-orbit").setAttribute("aria-valuenow", String(pct));
    $("hn-orbit").setAttribute("aria-valuetext", `Đã qua ${pct}% tiết ${st.current.vi}`);
    // CSP chặn thuộc tính style trong HTML, nhưng cho phép đặt qua CSSOM.
    $("hn-orbit-fill").style.width = Math.max(pct, 2) + "%";
    $("hn-orbit-moon").style.left = pct + "%";
  }

  function renderQimen(qm) {
    $("hn-qm-sum").replaceChildren(
      h("span", { class: "chip" }, `${qm.dun_vi} ${qm.ju} cục`),
      h("span", { class: "chip" }, qm.yuan_vi),
      h("span", { class: "chip fu" }, h("small", {}, "Phù "), qm.zhifu_vi),
      h("span", { class: "chip shi" }, h("small", {}, "Sử "), qm.zhishi_vi + " môn"));
    const byNo = new Map(qm.palaces.map((p) => [p.palace, p]));
    $("hn-luoshu").replaceChildren(...LUOSHU.map((no, i) => {
      const p = byNo.get(no) || { palace: no, palace_vi: String(no), stars_vi: [] };
      const isShi = p.door_vi && p.door_vi === qm.zhishi_vi;
      const isFu = (p.stars_vi || []).includes(qm.zhifu_vi);
      const cell = h("div", { class: "hn-gong" + (no === 5 ? " mid" : "") + (isShi ? " shi" : "") + (isFu ? " fu" : "") },
        h("span", { class: "num", "aria-hidden": "true" }, no),
        triView(no, p.palace_vi));
      cell.style.animationDelay = (i * 60) + "ms";
      if (no !== 5) {
        cell.append(
          h("span", { class: "door" }, p.door_vi || ""),
          h("span", { class: "star" }, (p.stars_vi || []).join(", ")),
          h("span", { class: "spirit" }, p.spirit_vi || ""));
      }
      return cell;
    }));
  }

  function hexView(caption, hex, moving, delayBase) {
    const lines = h("div", { class: "lines" });
    (hex.bits || []).forEach((b, i) => {
      const line = h("span", { class: "line" + (b ? "" : " yin") + (moving === i + 1 ? " moving" : "") });
      line.style.animationDelay = (delayBase + i * 170) + "ms";
      lines.append(line);
    });
    return h("figure", { class: "hex hn-hex" },
      h("figcaption", {}, caption), lines,
      h("span", { class: "name han", lang: "zh" }, hex.han),
      h("small", {}, hex.vi));
  }

  function trigram(t) {
    return h("span", { class: "hn-tri" }, h("span", { class: "han", lang: "zh" }, t.han), " " + t.vi + " ",
      h("span", { class: ELEMENT_CLASS[t.element_vi] || "" }, "· " + t.element_vi));
  }

  function renderMai(mh) {
    const out = $("hn-mai-out");
    const rel = mh.relations_vi || {};
    out.replaceChildren(
      h("div", { class: "hexes hn-hexes" },
        hexView("Quẻ chủ", mh.main, mh.moving_line, 0),
        h("span", { class: "hex-arrow", "aria-hidden": "true" }, "⟶"),
        hexView("Quẻ biến", mh.changed, null, 1100)),
      h("div", { class: "hn-chips hn-mai-chips" },
        h("span", { class: "chip moving" }, "Hào " + mh.moving_line + " động"),
        h("span", { class: "chip" }, h("small", {}, "Hỗ "), h("span", { class: "han", lang: "zh" }, mh.mutual)),
        h("span", { class: "chip" }, h("small", {}, "Thể "), trigram(mh.body)),
        h("span", { class: "chip" }, h("small", {}, "Dụng "), trigram(mh.use)),
        rel.use ? h("span", { class: "chip rel" }, "Dụng " + rel.use) : null,
        rel.changed ? h("span", { class: "chip rel" }, "Biến " + rel.changed) : null));
  }

  let data = null;
  let timer = 0;

  function render(r) {
    data = r;
    const s = r.slot;
    $("hn-when").replaceChildren(
      h("span", {}, dmy(s.date) + " · "),
      h("strong", { class: "today-line" }, "Giờ " + s.branch_vi), h("span", { class: "han", lang: "zh" }, " " + s.branch),
      h("span", {}, ` · ${hm(s.start)}–${hm(s.end)}`));
    renderPillars(r.ganzhi);
    renderTerm(r.solar_term);
    renderQimen(r.qimen);
    if (r.boundaries && r.boundaries.note) $("hn-open").title = r.boundaries.note;
    const out = $("hn-mai-out");
    const cast = $("hn-cast");
    if (!out.hidden) renderMai(r.mai_hoa);
    cast.disabled = false;
    $("hn").setAttribute("aria-busy", "false");
    scheduleRefresh(s.end, r.utc_offset);
  }

  // Tự tải lại khi sang canh giờ mới (thẻ để mở cả ngày trên dashboard).
  function scheduleRefresh(end, offsetHours) {
    clearTimeout(timer);
    // Giờ trong API là giờ địa phương theo utc_offset (mặc định +7), không theo múi giờ của trình duyệt.
    const off = Number.isFinite(Number(offsetHours)) ? Number(offsetHours) : 7;
    const sign = off < 0 ? "-" : "+";
    const abs = Math.abs(off);
    const tz = sign + String(Math.floor(abs)).padStart(2, "0") + ":" + String(Math.round((abs % 1) * 60)).padStart(2, "0");
    const t = Date.parse(String(end).replace(" ", "T") + ":00" + tz);
    const wait = Number.isFinite(t) ? t - Date.now() + 20000 : 600000;
    timer = setTimeout(load, Math.min(Math.max(wait, 30000), 2 * 3600 * 1000));
  }

  async function load() {
    try {
      const res = await fetch("api/hom-nay", { headers: { Accept: "application/json" }, cache: "no-store" });
      const r = await res.json();
      if (!res.ok || !r.ok) throw new Error((r.error && r.error.message) || "Không đọc được dữ liệu");
      render(r);
    } catch (e) {
      $("hn-when").textContent = "Chưa lấy được thiên tượng, sẽ thử lại sau ít phút.";
      $("hn").setAttribute("aria-busy", "false");
      clearTimeout(timer);
      timer = setTimeout(load, 120000);
    }
  }

  function setupCast() {
    const cast = $("hn-cast");
    cast.disabled = true;
    cast.addEventListener("click", () => {
      if (!data) return;
      const out = $("hn-mai-out");
      document.body.classList.add("casting");
      cast.classList.add("spark");
      renderMai(data.mai_hoa);
      out.hidden = false;
      if (window.khkFx) window.khkFx.burst(cast, 90);
      cast.hidden = true;
      setTimeout(() => document.body.classList.remove("casting"), 1800);
    });
  }

  // Thẻ nằm trong iframe: link mở KHK đầy đủ ở tab mới, giữ nguyên giao diện đang chọn.
  function setupOpen() {
    const params = new URLSearchParams(location.search);
    if (params.get("gon") === "1") document.body.classList.add("gon");
    const q = params.get("theme");
    if (q === "light" || q === "dark") $("hn-open").href = "./?theme=" + q;
  }

  setupTheme();
  setupCast();
  setupOpen();
  load();
})();
