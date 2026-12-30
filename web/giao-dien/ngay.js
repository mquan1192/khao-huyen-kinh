/* Ô ngày và giờ dùng chung (đi cùng phần "ô ngày, giờ" của css/nen.css): ba ô Ngày / Tháng / Năm và Giờ : Phút gõ
   liền tay (đủ số thì sang ô kế, dán cả ngày cũng được), nút mở bảng lịch hoặc bảng canh giờ, lời báo tiếng Việt.
   - .dp do máy chủ dựng (Lá số, Thử mù, Hợp tuổi, giỗ): giữ nguyên tên các ô d, m, y; data-lich và data-am là tên và
     giá trị của nút chọn "Âm lịch" (data-am="1" là luôn âm lịch).
   - input kiểu date, time, datetime-local: đổi thành ô ẩn giữ đúng tên và dạng giá trị cũ, nên máy chủ và các tệp khác
     không phải đổi; đặt .value cho ô ẩn thì các ô nhìn thấy theo cùng.
   Dòng thêm sau (nhân từ template) gọi QM.oNgay(dòng). Không có JavaScript thì ô gốc của trình duyệt vẫn dùng được. */
"use strict";
(() => {
  const QM = window.QM, { $, $$, el } = QM;
  const lang = document.documentElement.lang || "vi";
  const p2 = (n) => String(n).padStart(2, "0");
  const CAN = "Giáp Ất Bính Đinh Mậu Kỷ Canh Tân Nhâm Quý".split(" ");
  const CHI = "Tý Sửu Dần Mão Thìn Tỵ Ngọ Mùi Thân Dậu Tuất Hợi".split(" ");
  const THU = "T2 T3 T4 T5 T6 T7 CN".split(" ");
  const dang = (o) => new Intl.DateTimeFormat(lang, { ...o, timeZone: "UTC" });
  const fThang = dang({ month: lang === "en" ? "short" : "long" }), fNgay = dang({ dateStyle: "full" });
  const utc = (y, m, d) => new Date(Date.UTC(y, m - 1, d));
  const hoa = (s) => s.charAt(0).toUpperCase() + s.slice(1);
  const soNgay = (y, m) => utc(y, m + 1, 0).getUTCDate();
  const iso = (y, m, d) => `${y}-${p2(m)}-${p2(d)}`;
  const nay = () => { const n = new Date(); return { y: n.getFullYear(), m: n.getMonth() + 1, d: n.getDate(), t: `${p2(n.getHours())}:${p2(n.getMinutes())}` }; };
  const goc = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value");
  const bao = (i) => { for (const e of ["input", "change"]) i.dispatchEvent(new Event(e, { bubbles: true })); };
  function hinh(ma) {
    const ns = "http://www.w3.org/2000/svg", s = document.createElementNS(ns, "svg"), u = document.createElementNS(ns, "use");
    s.setAttribute("class", "ic"); s.setAttribute("aria-hidden", "true"); u.setAttribute("href", "#" + ma);
    s.append(u);
    return s;
  }
  function nut(chu, nhan, lam) {
    const b = el("button", "", typeof chu === "string" ? chu : null);
    b.type = "button";
    if (typeof chu !== "string") b.append(chu);
    if (nhan) b.setAttribute("aria-label", nhan);
    b.addEventListener("click", lam);
    return b;
  }

  // ---- khung một nhóm ô: gõ, dán, sang ô, báo lỗi khi rời nhóm ----
  function nhom(dp, o, kiem, tach) {
    const loi = el("span", "dp-loi");
    loi.id = "dp-" + Math.random().toString(36).slice(2, 9);
    loi.hidden = true;
    loi.setAttribute("role", "alert");
    dp.append(loi);
    // kiem() trả [ô sai, lời báo] hoặc null; lời báo gắn vào chính ô sai để trình duyệt chặn gửi.
    const soat = (hien) => {
      const sai = o[0].disabled ? null : kiem();
      for (const i of o) {
        i.setCustomValidity(sai && sai[0] === i ? sai[1] : "");
        if (hien || !sai) {
          i.toggleAttribute("aria-invalid", !!(hien && sai && sai[0] === i));
          if (sai) i.setAttribute("aria-describedby", loi.id); else i.removeAttribute("aria-describedby");
        }
      }
      if (hien || !sai) { loi.hidden = !(hien && sai); loi.textContent = hien && sai ? sai[1] : ""; }
      return !sai;
    };
    // Trình duyệt báo ô sai (lúc gửi, hoặc trang gọi reportValidity): hiện lời báo ngay dưới ô, không dùng bong bóng.
    for (const i of o) i.addEventListener("invalid", (e) => {
      e.preventDefault();
      loi.textContent = i.validationMessage; loi.hidden = false;
      i.setAttribute("aria-invalid", "true"); i.setAttribute("aria-describedby", loi.id);
      const f = i.form;
      if (!f || f.querySelector(":is(input,select,textarea):invalid") === i) { i.focus(); i.scrollIntoView({ block: "nearest" }); }
    });
    o.forEach((i, k) => {
      const toi = (j) => { if (o[j]) { o[j].focus(); o[j].select(); } };
      i.addEventListener("focus", () => i.select());
      // Safari bỏ bôi đen lúc nhả chuột, gõ đè lên số cũ sẽ lệch ô: cú bấm vừa đưa con trỏ vào ô thì giữ bôi đen.
      let moiVao = false;
      i.addEventListener("mousedown", () => { moiVao = document.activeElement !== i; });
      i.addEventListener("mouseup", (e) => { if (moiVao) { e.preventDefault(); i.select(); } moiVao = false; });
      i.addEventListener("input", (e) => {
        if (!e.isTrusted) return;
        const nhay = /\D$/.test(i.value) && /\d/.test(i.value);
        i.value = i.value.replace(/\D/g, "");
        // Chữ số đầu đã đủ biết (ngày 4–9, tháng 2–9, giờ 3–9) thì sang ô kế luôn.
        const du = i.value.length >= i.maxLength || Number(i.value) > Number(i.dataset.mot || 99);
        if (nhay || (du && String(e.inputType || "").startsWith("insert"))) toi(k + 1);
      });
      i.addEventListener("keydown", (e) => {
        const dau = i.selectionStart === 0 && i.selectionEnd === 0, cuoi = i.selectionStart === i.value.length;
        if (["/", "-", ".", ":", " "].includes(e.key)) { e.preventDefault(); if (i.value) toi(k + 1); }
        else if (e.key === "Backspace" && !i.value && k) { e.preventDefault(); toi(k - 1); }
        else if (e.key === "ArrowLeft" && dau && k) { e.preventDefault(); toi(k - 1); }
        else if (e.key === "ArrowRight" && cuoi && o[k + 1]) { e.preventDefault(); toi(k + 1); }
      });
      i.addEventListener("paste", (e) => {
        const v = tach((e.clipboardData || { getData: () => "" }).getData("text"));
        if (!v) return;
        e.preventDefault();
        o.forEach((x, j) => { x.value = v[j]; });
        bao(o[o.length - 1]);
        o[o.length - 1].focus();
      });
      i.addEventListener("blur", () => { if (i.value && i.maxLength === 2) i.value = p2(i.value); });
    });
    dp.addEventListener("focusout", (e) => { if (!o.includes(e.relatedTarget)) soat(o.some((i) => i.value)); });
    dp.addEventListener("input", () => soat(false));
    return soat;
  }
  function oSo(nhan, goi, dai, mot) {
    const i = el("input", "dp-o");
    i.type = "text"; i.inputMode = "numeric"; i.autocomplete = "off"; i.maxLength = dai; i.placeholder = goi;
    i.setAttribute("aria-label", nhan);
    if (mot) i.dataset.mot = mot;
    return i;
  }

  // ---- bảng nổi dùng chung (lịch hoặc canh giờ) ----
  let bang = null, chu = null, vuaDong = 0, chuCu = null;
  function dat() {
    if (!chu) return;
    const r = chu.getBoundingClientRect(), w = bang.offsetWidth, h = bang.offsetHeight;
    const duoi = r.bottom + 6, tren = r.top - 6 - h;
    const top = duoi + h <= innerHeight - 8 || tren < 8 ? Math.min(duoi, innerHeight - h - 8) : tren;
    bang.style.left = `${Math.max(8, Math.min(r.left, innerWidth - w - 8))}px`;
    bang.style.top = `${Math.max(8, top)}px`;
  }
  function mo(khung, nhan, dung) {
    if (chuCu === khung && performance.now() - vuaDong < 300) { chuCu = null; return; }
    if (!bang) {
      bang = el("div", "dp-bang");
      bang.setAttribute("popover", "auto");
      bang.setAttribute("role", "dialog");
      bang.addEventListener("beforetoggle", (e) => { if (e.newState === "closed") { vuaDong = performance.now(); chuCu = chu; chu = null; } });
      document.body.append(bang);
      addEventListener("scroll", dat, { passive: true });
      addEventListener("resize", dat);
    }
    bang.setAttribute("aria-label", nhan);
    bang.replaceChildren();
    const chon = dung(bang);
    chu = khung;
    bang.showPopover();
    dat();
    const f = chon && chon();
    if (f) f.focus({ preventScroll: true });
  }
  const dong = () => bang.hidePopover();

  // ---- bảng lịch: tuần bắt đầu Thứ Hai; âm lịch thì chỉ 30 ngày, không có thứ ----
  function lich(c) {
    const am = c.am(), [lo, hi] = c.khoang, n = nay(), cu = c.doc();
    let y = cu.y >= lo.y && cu.y <= hi.y ? cu.y : Math.min(Math.max(n.y, lo.y), hi.y);
    let m = cu.m >= 1 && cu.m <= 12 ? cu.m : n.m, tieu = 0;
    const duoc = (d) => am || (iso(y, m, d) >= c.min && iso(y, m, d) <= c.max);
    const toiDa = () => (am ? 30 : soNgay(y, m));
    return (b) => {
      const sm = el("select"), sy = el("select"), luoi = el("table", "dp-luoi");
      sm.setAttribute("aria-label", "Tháng");
      sy.setAttribute("aria-label", "Năm");
      for (let i = 1; i <= 12; i++) sm.append(new Option(am ? `Tháng ${i}` : hoa(fThang.format(utc(2024, i, 1))), i));
      if (c.coNam) for (let i = hi.y; i >= lo.y; i--) sy.append(new Option(`${i} ${CAN[(i + 6) % 10]} ${CHI[(i + 8) % 12]}`, i));
      const lui = nut(hinh("i-trai"), "Tháng trước", () => sang(-1)), toi = nut(hinh("i-phai"), "Tháng sau", () => sang(1));
      const ve = (giu) => {
        sm.value = m; if (c.coNam) sy.value = y;
        lui.disabled = c.coNam && y === lo.y && m === 1;
        toi.disabled = c.coNam && y === hi.y && m === 12;
        const max = toiDa(), lech = am ? 0 : (utc(y, m, 1).getUTCDay() + 6) % 7;
        const nam = (v) => v.m === m && (!c.coNam || v.y === y);
        if (giu) tieu = Math.min(Math.max(giu, 1), max);
        else tieu = nam(cu) && cu.d >= 1 && cu.d <= max ? cu.d : !am && nam(n) ? n.d : 1;
        const than = el("tbody");
        for (let i = 0; i < lech + max; i++) {
          if (i % 7 === 0) than.append(el("tr"));
          const td = el("td"), d = i - lech + 1;
          than.lastChild.append(td);
          if (d < 1) continue;
          const o = nut(String(d), am ? `Ngày ${d} âm lịch` : fNgay.format(utc(y, m, d)), () => { c.ghi({ y, m, d }); dong(); });
          o.dataset.d = d;
          o.tabIndex = d === tieu ? 0 : -1;
          o.disabled = !duoc(d);
          if (nam(cu) && cu.d === d) o.setAttribute("aria-pressed", "true");
          if (!am && nam(n) && n.d === d) o.setAttribute("aria-current", "date");
          td.append(o);
        }
        const dau = el("thead"), tr = el("tr");
        THU.forEach((t) => { const th = el("th", "", t); th.scope = "col"; tr.append(th); });
        if (!am) dau.append(tr);
        luoi.replaceChildren(dau, than);
        dat();
      };
      const oDang = () => $(`[data-d="${tieu}"]`, luoi);
      function sang(k, d) {
        const t = m - 1 + k, yy = c.coNam ? y + Math.floor(t / 12) : y;
        if (yy < lo.y || yy > hi.y) return false;
        y = yy; m = ((t % 12) + 12) % 12 + 1;
        ve(d);
        return true;
      }
      sm.addEventListener("change", () => { m = Number(sm.value); ve(); });
      sy.addEventListener("change", () => { y = Number(sy.value); ve(); });
      luoi.addEventListener("keydown", (e) => {
        const thu = am ? (tieu - 1) % 7 : (utc(y, m, tieu).getUTCDay() + 6) % 7;
        const k = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7, Home: -thu, End: 6 - thu }[e.key];
        if (e.key === "PageUp" || e.key === "PageDown") sang((e.key === "PageUp" ? -1 : 1) * (e.shiftKey ? 12 : 1), tieu);
        else if (k === undefined) return;
        else {
          const d = tieu + k, max = toiDa();
          if (d < 1) { const t = m === 1 ? 12 : m - 1; sang(-1, d + (am ? 30 : soNgay(m === 1 ? y - 1 : y, t))); }
          else if (d > max) sang(1, d - max);
          else ve(d);
        }
        e.preventDefault();
        const o = oDang();
        if (o) o.focus();
      });
      const dau = el("div", "dp-dau"), chan = el("div", "dp-chan");
      dau.append(lui, sm, ...(c.coNam ? [sy] : []), toi);
      if (!am && iso(n.y, n.m, n.d) >= c.min && iso(n.y, n.m, n.d) <= c.max) chan.append(nut(c.luc ? "Bây giờ" : "Hôm nay", "", () => { c.ghi(n, true); dong(); }));
      if (!c.can && c.o.some((i) => i.value)) chan.append(nut("Xóa ngày", "", () => { c.ghi(null); dong(); }));
      b.append(dau, luoi, ...(chan.children.length ? [chan] : []));
      ve();
      return oDang;
    };
  }

  // ---- bảng canh giờ: mỗi canh ghi giờ giữa canh, giờ Tý tách hai nửa vì từ 23 giờ có thể tính sang hôm sau ----
  function canh(c) {
    return (b) => {
      const l = el("div", "dp-canh"), cu = c.o[0].value ? Number(c.o[0].value) : -1;
      const muc = [[0, 0, 1, "00:30"], ...Array.from({ length: 11 }, (_, i) => [i + 1, 2 * i + 1, 2 * i + 3, `${p2(2 * i + 2)}:00`]), [0, 23, 24, "23:30"]];
      for (const [chi, a, z, gt] of muc) {
        const o = nut("", "", () => { c.ghi(gt); dong(); });
        o.append(el("b", "", CHI[chi]), el("span", "", `${a}–${z} giờ`));
        if (cu >= a && cu < z) o.setAttribute("aria-pressed", "true");
        l.append(o);
      }
      b.append(el("p", "dp-nhac", "Chỉ nhớ khoảng giờ thì chọn canh giờ, ô giờ sẽ ghi giờ giữa canh."), l);
      return () => $("[aria-pressed]", l) || l.firstChild;
    };
  }

  const tachNgay = (s) => {
    let k = /^\s*(\d{4})\D(\d{1,2})\D(\d{1,2})\b/.exec(s);
    if (k) return [p2(k[3]), p2(k[2]), k[1]];
    k = /^\s*(\d{1,2})\D(\d{1,2})(?:\D(\d{4}))?\s*$/.exec(s);
    return k ? [p2(k[1]), p2(k[2]), k[3] || ""] : null;
  };
  const tachGio = (s) => { const k = /^\s*(\d{1,2})\s*[:hg.]\s*(\d{2})/i.exec(s); return k ? [p2(k[1]), k[2]] : null; };

  /* Gắn vào một khung .dp đã có ba ô (hoặc hai ô ngày, tháng). `c.can`: bắt buộc. */
  function ngay(dp, c) {
    const h = $(".dp-h", dp), o = c.o = $$(".dp-o", h), coNam = c.coNam = o.length > 2;
    o[0].dataset.mot = 3; o[1].dataset.mot = 1;
    c.min ||= "1900-01-01"; c.max ||= "2100-12-31";
    c.khoang = [{ y: Number(c.min.slice(0, 4)) }, { y: Number(c.max.slice(0, 4)) }];
    c.doc = () => ({ d: Number(o[0].value), m: Number(o[1].value), y: coNam ? Number(o[2].value) : 0 });
    const viet = (s) => s.split("-").reverse().join("/");
    const kiem = () => {
      const trong = o.find((i) => !i.value), v = c.doc(), am = c.am();
      if (o.every((i) => !i.value)) return c.can() ? [o[0], "Gõ đủ ngày, tháng, năm."] : null;
      if (trong) return [trong, coNam ? "Gõ đủ ngày, tháng, năm." : "Gõ đủ ngày và tháng."];
      if (coNam && o[2].value.length < 4) return [o[2], "Gõ năm đủ 4 số, ví dụ 1990."];
      if (v.m < 1 || v.m > 12) return [o[1], "Tháng từ 1 đến 12."];
      if (coNam && (v.y < c.khoang[0].y || v.y > c.khoang[1].y)) return [o[2], `Năm từ ${c.khoang[0].y} đến ${c.khoang[1].y}.`];
      const max = am ? 30 : coNam ? soNgay(v.y, v.m) : 31;
      if (v.d < 1 || v.d > max) return [o[0], `Tháng này có ngày 1 đến ${max}.`];
      const s = iso(v.y, v.m, v.d);
      if (coNam && !am && (s < c.min || s > c.max)) return [o[0], `Chọn ngày từ ${viet(c.min)} đến ${viet(c.max)}.`];
      return null;
    };
    c.soat = nhom(dp, o, kiem, (s) => { const v = tachNgay(s); return v && (coNam ? v[2] && v : v.slice(0, 2)); });
    c.dien = (v) => { const g = v ? [p2(v.d), p2(v.m), String(v.y)] : ["", "", ""]; o.forEach((i, k) => { i.value = g[k]; }); };
    const canGhi = c.ghi;
    c.ghi = (v, luc) => { c.dien(v); if (canGhi) canGhi(v, luc); bao(o[o.length - 1]); };
    const b = nut(hinh("i-lich"), "Mở lịch", () => mo(h, "Chọn ngày", lich({ ...c, can: c.can() })));
    b.className = "dp-nut";
    h.append(b);
    c.soat(false);
  }
  function gio(dp, c) {
    const h = $(".dp-h", dp), o = c.o = $$(".dp-o", h);
    o[0].dataset.mot = 2; o[1].dataset.mot = 5;
    c.doc = () => (o[0].value && o[1].value && Number(o[0].value) < 24 && Number(o[1].value) < 60 ? `${p2(o[0].value)}:${p2(o[1].value)}` : "");
    const kiem = () => {
      if (!o[0].value && !o[1].value) return c.can() ? [o[0], c.loi || "Gõ giờ và phút, ví dụ 14:30."] : null;
      if (!o[0].value || Number(o[0].value) > 23) return [o[0], "Giờ từ 0 đến 23."];
      return !o[1].value || Number(o[1].value) > 59 ? [o[1], "Phút từ 0 đến 59."] : null;
    };
    c.soat = nhom(dp, o, kiem, tachGio);
    // Gõ mỗi giờ rồi rời ô: phút là 00, hiện ngay trên ô.
    dp.addEventListener("focusout", (e) => { if (!dp.contains(e.relatedTarget) && o[0].value && !o[1].value) { o[1].value = "00"; bao(o[1]); } });
    c.dien = (v) => { const g = v ? v.split(":") : ["", ""]; o.forEach((i, k) => { i.value = g[k]; }); };
    c.ghi = (v) => { c.dien(v); bao(o[1]); };
    const b = nut(hinh("i-gio"), "Chọn theo canh giờ", () => mo(h, "Chọn canh giờ", canh(c)));
    b.className = "dp-nut";
    h.append(b);
    c.soat(false);
  }

  /* Ô gốc của trình duyệt (date, time, datetime-local) thành ô ẩn, thêm các ô nhìn thấy. */
  function thay(an) {
    const kieu = an.type, coNgay = kieu !== "time", coGio = kieu !== "date";
    const can = an.required || an.dataset.can === "1", ten = an.getAttribute("aria-label");
    const dp = (cac, noi) => {
      const k = el("span", "dp"), h = el("span", "dp-h");
      cac.forEach((i, j) => { if (j) { const d = el("i", "", noi); d.setAttribute("aria-hidden", "true"); h.append(d); } h.append(i); });
      k.append(h);
      return k;
    };
    const boc = el("span", "dp-doi");
    const N = coNgay ? { min: an.min, max: an.max, am: () => false, can: () => can, luc: coGio } : null;
    const G = coGio ? { loi: an.dataset.loi, can: () => can || !!(N && N.o.some((i) => i.value)) } : null;
    if (ten) { boc.setAttribute("role", "group"); boc.setAttribute("aria-label", ten); }
    const kn = coNgay && dp([oSo("Ngày", "Ngày", 2), oSo("Tháng", "Tháng", 2), oSo("Năm", "Năm", 4)], "/");
    const kg = coGio && dp([oSo("Giờ", "Giờ", 2), oSo("Phút", "Phút", 2)], ":");
    if (kg) kg.classList.add("dp-g");
    boc.append(...[kn, kg].filter(Boolean));
    const dau = an.value;
    an.type = "hidden"; an.required = false;
    an.after(boc);
    if (N) { N.ghi = (v, luc) => { if (G) G.dien(v && luc ? v.t : v ? G.doc() : ""); }; ngay(kn, N); }
    if (G) gio(kg, G);
    const doc = () => {
      let v = "";
      if (N) { const x = N.doc(); if (N.soat(false) && x.d) v = iso(x.y, x.m, x.d); }
      if (G) { const t = G.doc(); v = N ? (v && t ? `${v}T${t}` : "") : t; }
      return v;
    };
    const hien = (v) => {
      const k = /^(?:(\d{4})-(\d\d)-(\d\d))?[T ]?(\d\d:\d\d)?/.exec(v || "");
      if (N) { N.dien(k[1] ? { y: k[1], m: k[2], d: k[3] } : null); }
      if (G) G.dien(k[4] || "");
      if (N) N.soat(false);
      if (G) G.soat(false);
    };
    boc.addEventListener("input", () => {
      const v = doc();
      if (G && N) G.soat(false);
      if (v !== goc.get.call(an)) { goc.set.call(an, v); bao(an); }
    });
    Object.defineProperty(an, "value", { configurable: true, get() { return goc.get.call(this); },
      set(v) { goc.set.call(this, N && G ? String(v || "").replace(" ", "T").slice(0, 16) : v); hien(goc.get.call(this)); } });
    const o0 = (N || G).o[0];
    an.focus = (x) => o0.focus(x);
    an.setCustomValidity = (m) => o0.setCustomValidity(m);
    an.reportValidity = () => o0.reportValidity();
    an.value = dau;
  }

  QM.oNgay = (r) => {
    for (const dp of $$(".dp[data-dp]", r)) {
      if (dp.dataset.dp === "js") continue;
      dp.dataset.dp = "js";
      const f = dp.closest("form"), { lich: ten, am } = dp.dataset, can = $(".dp-o", dp).required;
      const c = { can: () => can, am: () => am === "1" || !!(ten && f && f.elements[ten] && f.elements[ten].value === am) };
      // Lời báo tiếng Việt thay lời báo của trình duyệt, nên bỏ `required`, `pattern` của ô.
      for (const i of $$(".dp-o", dp)) { i.required = false; i.removeAttribute("pattern"); i.autocomplete = "off"; }
      ngay(dp, c);
      if (ten && f) f.addEventListener("change", (e) => { if (e.target.name === ten) c.soat(c.o.every((i) => i.value)); });
      // Trang điền lại số đã nhớ ngay sau khi tải: soát lại trước khi gửi.
      if (f) f.addEventListener("click", (e) => { if (e.target.closest("[type=submit]")) c.soat(false); });
    }
    for (const i of $$("input:is([type=date],[type=time],[type=datetime-local])", r)) thay(i);
  };
  if ("popover" in HTMLElement.prototype) QM.oNgay(document);
  else QM.oNgay = () => {};
})();
