/* QMystic, màn Lá số: phần tương tác thêm cho trang đã dựng ở máy chủ (đi cùng css/la-so.css).
   1. Biểu mẫu: nhớ lần nhập gần nhất trên máy này (khóa "khk.laso" như bản cũ), hiện ô "sinh 23 giờ" khi cần,
      khóa ô giờ khi chọn "Không rõ giờ sinh". Ô ngày và ô giờ ở ngay.js.
   2. Kết quả: ba thẻ Tử Vi, Bát Tự, Sổ (trượt theo hướng bấm); Sổ chỉ soạn khi mở thẻ lần đầu.
   3. Lá số: chạm một ô thì ô ấy, ô đối diện và hai ô tam hợp sáng lên, sky.js nối chúng như chòm sao (qm:cung);
      chế độ Gọn, Đủ sao, Đọc từng ô nhớ ở khóa "khk-laso-full".
   4. Chỉ từng bước trên lá số (template[data-tour]), thẻ hướng dẫn mở sẵn ở lần đầu, tải file Markdown.
   5. Sổ của tôi (khi máy chủ bật đăng nhập): lấy lá số từ sổ (/la-so?so=<mã>), lưu lá số đang xem.
   Không có vòng lặp chạy mãi. */
"use strict";
(() => {
  const { $, $$, el, emit, store, reduce } = window.QM;
  const KHOA = "khk.laso", KHOA_CHE_DO = "khk-laso-full";
  const trang = $(".la-so");
  if (!trang) return;

  let moLuu = false;

  // ---- 1. biểu mẫu ----
  const form = $(".ls-form", trang);
  if (form) {
    form.classList.add("js");
    const o = (n) => form.elements[n];
    let cu = {};
    try { cu = JSON.parse(store.get(KHOA) || "{}") || {}; } catch (e) { cu = {}; }
    const chon = (n, v) => { const r = form.querySelector(`[name="${n}"][value="${v}"]`); if (r) r.checked = true; };
    if (cu.cal) chon("cal", cu.cal);
    if (cu.g) chon("g", cu.g);
    for (const k of ["d", "m", "y", "t"]) if (cu[k] != null && cu[k] !== "" && !o(k).value) o(k).value = String(cu[k]);
    o("leap").checked = !!cu.leap;
    o("kg").checked = !!cu.kg;
    const ty = $(".o-ty", form), late = o("late");
    if (cu.late) late.value = cu.late;
    const oGio = $$(".o-gio input", form);
    const dongBo = () => {
      // Không rõ giờ: khóa ô giờ để trình duyệt không đòi và không gửi.
      const kg = o("kg").checked, on = !kg && /^23:/.test(o("t").value);
      for (const i of oGio) i.disabled = kg;
      ty.classList.toggle("is-on", on);
      late.required = on;
    };
    form.addEventListener("input", dongBo);
    // Báo cho ô ngày, ô giờ (ngay.js) soát lại giá trị vừa điền, nếu không trình duyệt chặn gửi.
    const bao = () => { for (const k of ["d", "t"]) o(k).dispatchEvent(new Event("input", { bubbles: true })); };
    bao();
    form.addEventListener("submit", () => {
      const cal = form.querySelector('[name="cal"]:checked'), g = form.querySelector('[name="g"]:checked');
      store.set(KHOA, JSON.stringify({ cal: cal ? cal.value : "solar", d: Number(o("d").value), m: Number(o("m").value),
        y: Number(o("y").value), leap: o("leap").checked, t: o("t").value, late: late.value, kg: o("kg").checked, g: g ? g.value : "nam" }));
    });

    // Lá số trong sổ của tài khoản: điền đủ các ô rồi gửi như người dùng bấm Xem.
    const dien = (n) => {
      window.QM.giuTk(KHOA);
      chon("cal", n.cal);
      chon("g", n.g);
      for (const k of ["d", "m", "y", "t", "late"]) o(k).value = n[k] || "";
      o("utc").value = n.utc || "7";
      o("leap").checked = !!n.leap;
      o("kg").checked = !!n.kg;
      bao();
      form.requestSubmit();
    };
    const q = new URLSearchParams(location.search), so = q.get("so");
    if (so || q.has("luu")) history.replaceState(history.state, "", location.pathname);
    if (window.qid) window.qid.then(async (m) => {
      if (!m.signed_in) return;
      // Vừa đăng nhập từ nút "Đăng nhập để lưu": mở lại lá số đang xem với ô đặt tên.
      if (q.has("luu") && cu.y) { moLuu = true; form.requestSubmit(); }
      const r = await window.QM.so();
      if (!r.ok || !r.so.la_so.length) return;
      const ds = r.so.la_so, hop = el("label", "o"), chonSo = el("select");
      chonSo.append(new Option("(chọn)", ""), ...ds.map((l) => new Option(l.ten, l.id)));
      hop.append(el("span", "", "Lấy từ sổ"), chonSo);
      form.prepend(hop);
      const mo = (id) => { const l = ds.find((x) => String(x.id) === id); if (l) { dien(l.nhap); window.QM.so({ viec: "xem", muc: "la-so", la_so: l.id }); } };
      chonSo.addEventListener("change", () => mo(chonSo.value));
      if (so) { chonSo.value = so; mo(so); }
    });
  }

  // ---- lưu lá số đang xem vào sổ ----
  function luuSo(hop) {
    const nut = $("[data-luu]", hop), f = $("form", hop), msg = $(".ls-luu-msg", hop);
    const mo = () => { f.hidden = false; nut.hidden = true; f.elements.ten.focus({ preventScroll: true }); };
    nut.addEventListener("click", mo);
    f.addEventListener("submit", async (e) => {
      e.preventDefault();
      if (f.classList.contains("dang-gui")) return;
      f.classList.add("dang-gui");
      const r = await window.QM.so({ viec: "luu", ten: f.elements.ten.value, nhap: JSON.parse(hop.dataset.so) });
      f.classList.remove("dang-gui");
      msg.textContent = r.ok ? "Đã lưu vào sổ." : r.loi;
      if (r.ok) { window.QM.giuTk(KHOA); f.hidden = true; }
    });
    if (moLuu) { moLuu = false; mo(); }
  }

  // ---- thẻ hướng dẫn: mở sẵn ở lần đầu vào (trừ điện thoại hẹp), các lần sau gập cho gọn ----
  const hep = matchMedia("(max-width: 560px)");
  function huongDan(goc) {
    for (const d of $$("details[data-help]", goc)) {
      const k = "khk.help." + d.dataset.help;
      if (store.get(k) === null) {
        store.set(k, "0");
        if (!hep.matches) { d.open = true; const cap = d.closest(".help-pair"); if (cap) cap.classList.add("lan-dau"); }
      }
    }
  }
  huongDan(trang);

  // ---- 3. chọn ô ----
  function chonO(pane, b) {
    const laso = $(".laso", pane);
    if (!laso) return;
    const o = $(`.cung[data-b="${b}"]`, laso);
    if (!o) return;
    const hop = String(o.dataset.hop || "").split(",");
    for (const c of $$(".cung", laso)) {
      const la = c === o;
      c.classList.toggle("is-sel", la);
      c.classList.toggle("is-doi", c.dataset.b === o.dataset.doi);
      c.classList.toggle("is-hop", hop.includes(c.dataset.b));
      c.setAttribute("aria-pressed", String(la));
    }
    for (const p of $$(".pc", pane)) p.classList.toggle("is-sel", p.dataset.b === b);
    emit("cung", { b, partners: [o.dataset.doi, ...hop], grid: laso });
  }
  const cheDo = (pane) => { const r = $(".ls-che-do input:checked", pane); return r ? r.value : "0"; };
  const veLai = (pane) => { const s = $(".laso .cung.is-sel", pane); if (s) chonO(pane, s.dataset.b); };

  // ---- 4a. chỉ từng bước ----
  let tourDang = null;
  function tour(pane, tpl) {
    if (tourDang) tourDang.thoi();
    const r0 = $('.ls-che-do input[value="0"]', pane);
    if (r0 && !r0.checked) { r0.checked = true; r0.dispatchEvent(new Event("change", { bubbles: true })); }
    const thay = (s) => { const e = $(s, pane); return e && e.getClientRects().length > 0; };
    const buoc = $$("li", tpl.content).map((li) => ({ dich: li.dataset.dich.split("|"), chu: li.textContent, qh: li.dataset.qh, qv: li.dataset.qv, qs: li.dataset.qs }))
      .filter((s) => s.dich.some(thay));
    if (!buoc.length) return;
    const bar = el("section", "tour");
    bar.setAttribute("role", "dialog");
    bar.setAttribute("aria-label", tpl.dataset.nhan || "Chỉ từng bước");
    const dem = el("p", "tour-count"), chu = el("p", "tour-text"), nhay = el("div", "tour-jump");
    const src = el("details", "tour-src"), srcT = el("summary", "", "Lời sách"), cau = el("blockquote", "cau");
    src.append(srcT, cau);
    const act = el("div", "tour-actions");
    const lui = el("button", "nut-nho", "‹ Quay lại"), thoi = el("button", "nut-nho", "Thôi"), toi = el("button", "nut-phu", "Tiếp ›");
    for (const b of [lui, thoi, toi]) b.type = "button";
    act.append(lui, thoi, toi);
    bar.append(dem, chu, nhay, src, act);
    document.body.append(bar);
    const laso = $(".laso", pane);
    let i = 0, sang = [];
    const xoa = () => { for (const e of sang) e.classList.remove("tour-on", "tour-cell"); sang = []; if (laso) laso.classList.remove("tour-focus"); };
    const hien = () => {
      xoa();
      const s = buoc[i];
      dem.textContent = `Bước ${i + 1} / ${buoc.length}`;
      chu.textContent = s.chu;
      sang = s.dich.map((q) => $(q, pane)).filter(Boolean);
      for (const e of sang) e.classList.add("tour-on");
      const o = sang.filter((e) => e.classList.contains("cung"));
      if (o.length && laso) { laso.classList.add("tour-focus"); for (const e of o) e.classList.add("tour-cell"); }
      nhay.replaceChildren(...(o.length > 1 ? o.map((e) => {
        const b = el("button", "chip", e.dataset.cung || "");
        b.type = "button";
        b.addEventListener("click", () => { chonO(pane, e.dataset.b); e.scrollIntoView({ block: "start", behavior: reduce.matches ? "auto" : "smooth" }); });
        return b;
      }) : []));
      nhay.hidden = o.length < 2;
      src.hidden = !s.qh;
      if (s.qh) {
        const h = el("button", "han cau-han", s.qh);
        h.type = "button"; h.lang = "zh-Hant"; h.dataset.h = s.qh;
        cau.replaceChildren(h, el("small", "", `${s.qv || ""}${s.qs ? ` (${s.qs})` : ""}`));
      }
      lui.disabled = i === 0;
      toi.textContent = i === buoc.length - 1 ? "Xong" : "Tiếp ›";
      if (o.length === 1) chonO(pane, o[0].dataset.b);
      const toi0 = o.length > 1 && laso ? laso : sang[0];
      // thanh hướng dẫn nằm dưới màn hình nên đưa chỗ đang chỉ lên phía trên
      if (toi0) toi0.scrollIntoView({ block: "start", behavior: reduce.matches ? "auto" : "smooth" });
    };
    const het = () => { xoa(); bar.remove(); document.removeEventListener("keydown", phim); tourDang = null; };
    const phim = (e) => { if (e.key === "Escape") het(); };
    lui.addEventListener("click", () => { if (i > 0) { i--; hien(); } });
    toi.addEventListener("click", () => { if (i < buoc.length - 1) { i++; hien(); } else het(); });
    thoi.addEventListener("click", het);
    document.addEventListener("keydown", phim);
    tourDang = { thoi: het };
    hien();
    toi.focus({ preventScroll: true });
  }

  // ---- 4b. tải, chép file Markdown (gọi api/xuat-md; máy chủ không lưu gì) ----
  function xuat(khung) {
    const msg = $(".xuat-msg", khung), ve = $("[data-xuat-ve]", khung);
    let luu = null, luuKhoa = "";
    const noi = (t) => { msg.textContent = t; };
    async function lay() {
      const k = String(ve.checked);
      if (luu && luuKhoa === k) return luu;
      noi("Đang soạn tệp…");
      const headers = { "Content-Type": "application/json", "Accept": "application/json" };
      const ma = window.QM.ma();
      if (ma) headers.Authorization = "Bearer " + ma;
      let r;
      try {
        const res = await fetch(khung.dataset.url, { method: "POST", headers, credentials: "same-origin",
          body: JSON.stringify({ kind: "la-so", input: JSON.parse(khung.dataset.xuat), mermaid: ve.checked }) });
        r = await res.json();
      } catch (e) { r = { ok: false, error: { message: "Không kết nối được máy chủ. Kiểm tra mạng rồi thử lại." } }; }
      if (!r || !r.ok) { noi((r && r.error && r.error.message) || "Chưa soạn được tệp."); return null; }
      luu = r; luuKhoa = k;
      return r;
    }
    $("[data-xuat-tai]", khung).addEventListener("click", async () => {
      const r = await lay();
      if (!r) return;
      const url = URL.createObjectURL(new Blob([r.text], { type: "text/markdown;charset=utf-8" }));
      const a = el("a");
      a.href = url; a.download = r.filename; a.hidden = true;
      document.body.append(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 4000);
      noi(`Đã tải ${r.filename}`);
    });
    $("[data-xuat-chep]", khung).addEventListener("click", async () => {
      const r = await lay();
      if (!r) return;
      try { await navigator.clipboard.writeText(r.text); window.QM.tich($("[data-xuat-chep]", khung)); noi("Đã chép nội dung. Dán vào ghi chú hoặc app đọc Markdown."); }
      catch (e) { noi("Máy không cho chép. Dùng nút Tải tệp."); }
    });
  }

  // ---- 2. kết quả ----
  function ketQua(kq) {
    if (kq.classList.contains("js")) return;
    kq.classList.add("js");
    trang.classList.add("co-kq");
    const tabs = $$('[role="tab"]', kq), panes = $$(".ls-pane", kq);
    const tv = $("#ls-tv", kq);
    function moThe(k, tuBam) {
      const cu = tabs.findIndex((t) => t.getAttribute("aria-selected") === "true");
      const moi = tabs.findIndex((t) => t.dataset.k === k);
      tabs.forEach((t, j) => { t.setAttribute("aria-selected", String(j === moi)); t.tabIndex = j === moi ? 0 : -1; });
      for (const p of panes) {
        const on = p.dataset.k === k;
        p.classList.remove("vao-phai", "vao-trai");
        p.classList.toggle("is-on", on);
        if (on && tuBam && cu !== moi) {
          void p.offsetWidth;
          p.classList.add(moi > cu ? "vao-phai" : "vao-trai");
        }
      }
      if (k === "tv" && tv) requestAnimationFrame(() => veLai(tv));
      if (k === "bt") {
        const d = $(".dayun", kq), n = d && $(".step.now", d);
        if (n) d.scrollLeft = n.offsetLeft - (d.clientWidth - n.offsetWidth) / 2;
      }
      if (k === "so") {
        const f = $(".ls-so-form", kq), nd = $("#ls-so-nd", kq);
        if (f && nd && !nd.hasAttribute("aria-busy") && (!nd.children.length || $(":scope > p.loi", nd))) window.QM.sendForm(f);
      }
    }
    for (const t of tabs) t.addEventListener("click", () => moThe(t.dataset.k, true));
    const tl = $('[role="tablist"]', kq);
    if (tl) tl.addEventListener("keydown", (e) => {
      const i = tabs.indexOf(document.activeElement);
      if (i < 0) return;
      const j = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1 }[e.key];
      if (j === undefined) return;
      e.preventDefault();
      const t = tabs[(j + tabs.length) % tabs.length];
      t.focus();
      moThe(t.dataset.k, true);
    });
    for (const p of panes) p.addEventListener("animationend", (e) => { if (e.target === p) p.classList.remove("vao-phai", "vao-trai"); });
    moThe((tabs.find((t) => t.getAttribute("aria-selected") === "true") || tabs[0]).dataset.k, false);

    for (const sua of $$("[data-sua]", kq)) sua.addEventListener("click", () => {
      trang.classList.remove("co-kq");
      if (!form) return;
      const gio = sua.dataset.sua === "gio", kg = form.elements.kg;
      if (gio) { kg.checked = false; kg.dispatchEvent(new Event("input", { bubbles: true })); }
      form.elements[gio ? "t" : "d"].focus({ preventScroll: true });
      form.scrollIntoView({ block: "start", behavior: reduce.matches ? "auto" : "smooth" });
    });

    if (tv && $(".ls-che-do", tv)) {
      const r = $(`.ls-che-do input[value="${store.get(KHOA_CHE_DO) || "0"}"]`, tv);
      if (r) r.checked = true;
      $(".ls-che-do", tv).addEventListener("change", (e) => {
        store.set(KHOA_CHE_DO, e.target.value);
        if (e.target.value !== "2") requestAnimationFrame(() => veLai(tv));
      });
      tv.addEventListener("click", (e) => {
        const o = e.target.closest(".laso .cung");
        if (o) { chonO(tv, o.dataset.b); return; }
        const j = e.target.closest("[data-chon]");
        if (!j) return;
        chonO(tv, j.dataset.chon);
        const the = $(`.pc[data-b="${j.dataset.chon}"]`, tv);
        if (cheDo(tv) === "2" && the) the.scrollIntoView({ block: "start", behavior: reduce.matches ? "auto" : "smooth" });
      });
      requestAnimationFrame(() => veLai(tv));
    }
    kq.addEventListener("click", (e) => {
      const b = e.target.closest("[data-tour-chay]");
      if (!b) return;
      const pane = b.closest(".ls-pane");
      const tpl = pane && $(`template[data-tour="${b.dataset.tourChay}"]`, pane);
      if (tpl) tour(pane, tpl);
    });
    const x = $(".xuat-md", kq);
    if (x) xuat(x);
    const luu = $(".ls-luu[data-so]", kq);
    if (luu) luuSo(luu);
    huongDan(kq);
    const h = $("#h-kq", kq);
    if (h) { h.focus({ preventScroll: true }); trang.scrollIntoView({ block: "start", behavior: reduce.matches ? "auto" : "smooth" }); }
  }

  document.addEventListener("qm:phan", (e) => {
    const { dest } = e.detail;
    if (tourDang) tourDang.thoi();
    const kq = $(".ls-kq", dest);
    if (kq) ketQua(kq);
    else if (dest.id === "ls-so-nd") huongDan(dest);
    else if (dest.id === "ket-qua") trang.classList.remove("co-kq");
  });
  const san = $(".ls-kq", trang);
  if (san) ketQua(san);
})();
