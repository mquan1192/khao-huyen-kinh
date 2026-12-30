/* Hỏi một việc và Công cụ khác: chọn cách hỏi hoặc công cụ, điền giờ và năm hiện tại, Điền ví dụ, gieo sáu
   hào bằng ba đồng xu, hiện ô "Sinh 23 giờ" khi cần, lưu kết quả thành Markdown, thanh "chỉ từng bước"
   trên quẻ Mai Hoa và bàn Kỳ Môn. Việc hỏi và số gieo chỉ nằm trong thân POST; không lưu gì ở máy. */
"use strict";
(() => {
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const p2 = (n) => String(n).padStart(2, "0");

  // ---- Thẻ chọn: chỉ hiện một biểu mẫu ----
  function chon(ma, ghi) {
    $$("[data-tabs] [data-tab]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.tab === ma)));
    $$("[data-bang]").forEach((p) => { p.hidden = p.dataset.bang !== ma; });
    $$("[data-cu]").forEach((p) => { p.hidden = p.dataset.cu !== ma; });
    if (ghi && history.replaceState) history.replaceState(null, "", "#" + ma);
  }
  $$("[data-tabs]").forEach((bar) => bar.addEventListener("click", (e) => {
    const b = e.target.closest("[data-tab]");
    if (b) chon(b.dataset.tab, true);
  }));
  const dau = $$("[data-tab]").map((b) => b.dataset.tab);
  const ban = $("[data-tabs] [aria-pressed=true]");
  chon(dau.includes(location.hash.slice(1)) ? location.hash.slice(1) : ban ? ban.dataset.tab : dau[0]);

  // ---- Giờ và năm hiện tại của máy người dùng ----
  const nay = new Date();
  $$("input[data-mac-dinh=gio]").forEach((i) => { if (!i.value) i.value = `${nay.getFullYear()}-${p2(nay.getMonth() + 1)}-${p2(nay.getDate())}T${p2(nay.getHours())}:${p2(nay.getMinutes())}`; });
  $$("input[data-mac-dinh=nam]").forEach((i) => { if (!i.value) i.value = String(nay.getFullYear()); });

  $$("select[data-mac-dinh=canh]").forEach((i) => { i.value = String(Math.ceil(nay.getHours() / 2) % 12); });

  // ---- Mộng và điềm: nút vừa bấm giữ dấu đang chọn ----
  document.addEventListener("submit", (e) => {
    $$(".md-nut[aria-pressed]").forEach((b) => b.removeAttribute("aria-pressed"));
    if (e.submitter && e.submitter.matches(".md-nut")) e.submitter.setAttribute("aria-pressed", "true");
  });

  // ---- Điền ví dụ ----
  document.addEventListener("click", (e) => {
    const b = e.target.closest("[data-vi-du]");
    if (!b) return;
    let d; try { d = JSON.parse(b.dataset.viDu); } catch (x) { return; }
    const f = b.closest("form");
    for (const [k, v] of Object.entries(d)) {
      const el = f.elements[k];
      if (!el || typeof v === "object" && !Array.isArray(v)) continue;
      const s = Array.isArray(v) ? v.join(",") : String(v);
      el.value = el.type === "datetime-local" ? s.replace(" ", "T").slice(0, 16) : s;
      el.dispatchEvent(new Event("input", { bubbles: true }));
    }
  });

  // ---- Lục Hào: gieo sáu lần, mỗi lần ba đồng xu (ngửa 3, sấp 2): 6 lão âm, 7 thiếu dương, 8 thiếu âm, 9 lão dương ----
  document.addEventListener("click", (e) => {
    const b = e.target.closest("[data-gieo]");
    if (!b) return;
    const f = b.closest("form");
    const buf = new Uint8Array(18);
    crypto.getRandomValues(buf);
    const hao = [0, 1, 2, 3, 4, 5].map((i) => [0, 1, 2].reduce((t, j) => t + (buf[i * 3 + j] & 1 ? 3 : 2), 0));
    const o = f.elements[b.dataset.gieo];
    if (o) { o.value = hao.join(","); o.dispatchEvent(new Event("input", { bubbles: true })); }
    const tb = $("[data-gieo-tb]", f);
    if (tb) tb.textContent = `Đã gieo: ${hao.join(", ")} (từ hào sơ lên).`;
  });

  // ---- Ô "Sinh 23:00–23:59 thì" chỉ hiện khi giờ nhập rơi vào 23 giờ ----
  $$("label[data-khi-23]").forEach((lb) => {
    const f = lb.closest("form");
    const t = f && f.elements.birth_time;
    const sel = $("select", lb);
    if (!t) return;
    const dong = () => { const on = /T23:\d\d/.test(t.value); lb.hidden = !on; sel.required = on; if (!on) sel.value = ""; };
    t.addEventListener("input", dong);
    dong();
  });

  // ---- Sau khi có kết quả: đưa kết quả vào tầm nhìn khi nó nằm dưới biểu mẫu (điện thoại) ----
  document.addEventListener("qm:phan", (e) => {
    tourEnd();
    const d = e.detail.dest;
    if (d && d.getBoundingClientRect().top > innerHeight * 0.6) d.scrollIntoView({ block: "start", behavior: reduce ? "auto" : "smooth" });
  });

  // ---- Lưu kết quả thành Markdown (POST api/xuat-md với đúng dữ liệu đã gửi) ----
  async function laySoan(box) {
    const tb = $(".xuat-tb", box);
    const say = (t) => { tb.textContent = t; };
    say("Đang soạn tệp…");
    const headers = { "Content-Type": "application/json", Accept: "application/json" };
    const ma = window.QM.ma();
    if (ma) headers.Authorization = "Bearer " + ma;
    try {
      const res = await fetch(document.documentElement.dataset.goc + "api/xuat-md", { method: "POST", headers, credentials: "same-origin",
        body: JSON.stringify({ kind: box.dataset.xuat, input: JSON.parse(box.dataset.dauVao), mermaid: $("[data-xuat-hinh]", box).checked }) });
      const r = await res.json();
      if (!r.ok) { say((r.error && r.error.message) || "Chưa soạn được tệp."); return null; }
      return { r, say };
    } catch (x) { say("Chưa soạn được tệp."); return null; }
  }
  document.addEventListener("click", async (e) => {
    const box = e.target.closest(".xuat");
    if (!box) return;
    const tai = e.target.closest("[data-xuat-tai]"), chep = e.target.closest("[data-xuat-chep]");
    if (!tai && !chep) return;
    const soan = laySoan(box);
    if (chep) {
      const say = (t) => { $(".xuat-tb", box).textContent = t; };
      try { await window.QM.chep(soan.then((k) => k.r.text)); window.QM.tich(chep); say("Đã chép nội dung. Dán vào ghi chú hoặc app đọc Markdown."); }
      catch (x) { if (await soan) say("Máy không cho chép. Dùng nút Tải tệp."); }
      return;
    }
    const kq = await soan;
    if (kq) {
      const { r, say } = kq;
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([r.text], { type: "text/markdown;charset=utf-8" }));
      a.download = r.filename;
      document.body.append(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(a.href), 4000);
      say(`Đã tải ${r.filename}`);
    }
  });

  // ---- Chỉ từng bước: sáng lần lượt các phần tử của kết quả, kèm lời chỉ và câu sách ----
  let tour = null;
  function tourEnd() {
    if (!tour) return;
    $$(".tb-sang").forEach((x) => x.classList.remove("tb-sang"));
    tour.bar.remove();
    const nut = tour.nut; tour = null;
    if (nut && document.contains(nut)) nut.focus({ preventScroll: true });
  }
  function tourStart(nut) {
    const ol = document.getElementById(nut.dataset.tungBuoc);
    if (!ol) return;
    tourEnd();
    const buoc = [...ol.children].map((li) => ({
      ids: (li.dataset.chi || "").split(/\s+/).filter(Boolean),
      chu: $("p", li) ? $("p", li).textContent : "",
      trich: $("blockquote", li),
    })).filter((b) => b.ids.some((id) => document.getElementById(id)));
    if (!buoc.length) return;
    const el = (tag, cls, text) => { const x = document.createElement(tag); if (cls) x.className = cls; if (text != null) x.textContent = text; return x; };
    const dem = el("small", "tb-dem"), chu = el("p", "tb-chu"), trich = el("details", "hd-loi");
    chu.setAttribute("aria-live", "polite");
    trich.append(el("summary", null, "Lời sách"));
    const lui = el("button", "nut phu", "‹ Quay lại"), thoi = el("button", "nut phu", "Thôi"), tiep = el("button", "nut", "Tiếp ›");
    [lui, thoi, tiep].forEach((b) => { b.type = "button"; });
    const nutBox = el("div", "tb-nut"); nutBox.append(lui, thoi, tiep);
    const bar = el("section", "tb-bar"); bar.setAttribute("role", "dialog"); bar.setAttribute("aria-label", ol.dataset.ten || "Chỉ từng bước");
    bar.append(dem, chu, trich, nutBox);
    document.body.append(bar);
    tour = { bar, nut, i: 0 };
    const hien = (i) => {
      tour.i = i;
      $$(".tb-sang").forEach((x) => x.classList.remove("tb-sang"));
      const b = buoc[i];
      const els = b.ids.map((id) => document.getElementById(id)).filter(Boolean);
      els.forEach((x) => x.classList.add("tb-sang"));
      chu.textContent = b.chu;
      trich.hidden = !b.trich;
      trich.open = false;
      [...trich.children].slice(1).forEach((x) => x.remove());
      if (b.trich) trich.append(b.trich.cloneNode(true));
      dem.textContent = `Bước ${i + 1} / ${buoc.length}`;
      lui.disabled = i === 0;
      tiep.textContent = i === buoc.length - 1 ? "Xong" : "Tiếp ›";
      if (els[0]) els[0].scrollIntoView({ block: "center", behavior: reduce ? "auto" : "smooth" });
    };
    lui.addEventListener("click", () => hien(Math.max(0, tour.i - 1)));
    tiep.addEventListener("click", () => (tour.i >= buoc.length - 1 ? tourEnd() : hien(tour.i + 1)));
    thoi.addEventListener("click", tourEnd);
    hien(0);
    tiep.focus({ preventScroll: true });
  }
  document.addEventListener("click", (e) => { const b = e.target.closest("[data-tung-buoc]"); if (b) tourStart(b); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && tour) tourEnd(); });
})();
