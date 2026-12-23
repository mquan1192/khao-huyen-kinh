/* Khoa học: thẻ chọn phần, chạm cánh hoa để đổi hướng, mặt trời đi quanh nhà theo giờ, số của từng cột khi
   chỉ vào, phiếu xem nhà (chỉ lưu ở máy này), bài thử mù đi từng câu và gộp các lần đã làm. Hoạt cảnh chỉ
   chạy một lượt khi bấm nút. */
"use strict";
(() => {
  const root = document.querySelector(".kh");
  if (!root) return;
  const { $, $$, reduce, el, store } = window.QM;
  root.dataset.js = "1";
  const chonO = (ten) => $(`[name=${ten}]:checked`, root);
  const doc = (k, macDinh) => { try { return JSON.parse(store.get(k)) || macDinh; } catch (e) { return macDinh; } };

  // ---- Thẻ chọn phần ----
  const nut = $$("[data-tab]", root);
  function mo(ma, ghi) {
    nut.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.tab === ma)));
    $$("[data-bang]", root).forEach((p) => { p.hidden = p.dataset.bang !== ma; });
    if (ghi) history.replaceState(null, "", "#" + ma);
  }
  const neo = () => { const m = location.hash.slice(1); return nut.some((b) => b.dataset.tab === m) ? m : ""; };
  nut.forEach((b) => b.addEventListener("click", () => mo(b.dataset.tab, true)));
  addEventListener("hashchange", () => { if (neo()) mo(neo()); });
  mo(neo() || nut.find((b) => b.getAttribute("aria-pressed") === "true").dataset.tab);

  // ---- Mặt trời đi quanh nhà ----
  const canh = $("#kh-nha"), khung = canh.closest(".kh-nha"), thanh = $("#kh-gio");
  const mt = $$(".mt,.mt-quang", canh), tia = $(".tia", canh), chay = $("[data-chay]", root);
  const troi = Object.fromEntries($$("[data-mt]", root).map((p) => [p.dataset.noi, JSON.parse(p.dataset.mt)]));
  const RAD = Math.PI / 180;
  const vong = (r, g) => [r * Math.sin(g * RAD), -r * Math.cos(g * RAD)];
  const trungBinh = (a, b, t) => a + (b - a) * t;
  function nang() {
    const o = $(`[data-k="${chonO("noi").value}-${chonO("huong").value}"] .kh-cot.nang`, root);
    return o.dataset.tri.split("|").map((x) => parseFloat(x.replace(",", ".")));
  }
  function ve(gio) {
    const ds = troi[chonO("noi").value], tri = nang(), i = Math.min(Math.floor(gio), 12), t = gio - i;
    const [g1, c1] = ds[i], [g2, c2] = ds[i + 1];
    // Trộn theo tọa độ để mặt trời đi qua đỉnh đầu, không chạy vòng theo phương vị.
    const p1 = vong(118 * (1 - c1 / 90), g1), p2 = vong(118 * (1 - c2 / 90), g2);
    const x = trungBinh(p1[0], p2[0], t), y = trungBinh(p1[1], p2[1], t), cao = trungBinh(c1, c2, t);
    mt.forEach((c) => { c.setAttribute("cx", x.toFixed(1)); c.setAttribute("cy", y.toFixed(1)); });
    khung.toggleAttribute("data-toi", cao <= 0);
    const n = Math.round(gio), w = tri[n];
    khung.style.setProperty("--sang", cao > 0 ? Math.min(trungBinh(tri[i], tri[i + 1], t) / 304, 1).toFixed(2) : "0");
    const h = chonO("huong").value * 45, a = Math.hypot(34, 47), d = Math.atan2(34, 47) / RAD;
    const m1 = vong(a, h - d), m2 = vong(a, h + d);
    tia.setAttribute("d", `M${x.toFixed(1)} ${y.toFixed(1)}L${m1.map((v) => v.toFixed(1)).join(" ")}L${m2.map((v) => v.toFixed(1)).join(" ")}Z`);
    $("[data-doc=gio]", khung).textContent = `${n + 5}–${n + 6} giờ`;
    $("[data-doc=nang]", khung).textContent = ds[n][1] <= 0 ? "Mặt trời ở dưới chân trời" : w < 1 ? "Mặt nhà không có nắng" : `Mặt nhà nhận ${w} W/m²`;
    thanh.setAttribute("aria-valuetext", `${n + 5}–${n + 6} giờ`);
  }
  let luot = 0;
  const veLai = () => ve(+thanh.value);
  thanh.addEventListener("input", () => { cancelAnimationFrame(luot); veLai(); });
  chay.addEventListener("click", () => {
    cancelAnimationFrame(luot);
    if (reduce.matches) { thanh.value = (+thanh.value + 1) % 14; veLai(); return; }
    const dau = performance.now();
    const buoc = (nay) => {
      const g = Math.min((nay - dau) / 520, 13);
      thanh.value = Math.round(g);
      ve(g);
      if (g < 13) luot = requestAnimationFrame(buoc);
    };
    luot = requestAnimationFrame(buoc);
  });
  $$("[name=noi],[name=huong]", root).forEach((o) => o.addEventListener("change", veLai));
  root.addEventListener("click", (e) => {
    const c = e.target.closest(".kh-hai-hoa [data-h]");
    if (c) { $(`[name=huong][value="${c.dataset.h}"]`, root).checked = true; veLai(); }
  });
  veLai();

  // ---- Số của từng cột khi chỉ vào hoặc chạm ----
  const tip = el("div", "kh-tip");
  tip.hidden = true;
  tip.setAttribute("aria-hidden", "true");
  document.body.append(tip);
  let hinh = null;
  function tat() {
    if (hinh) { delete hinh.dataset.dang; $$(".tro", hinh).forEach((r) => r.classList.remove("tro")); }
    hinh = null;
    tip.hidden = true;
  }
  function chi(e) {
    const s = e.target.closest && e.target.closest(".kh-cot");
    if (!s) return tat();
    if (hinh !== s) tat();
    hinh = s;
    const k = s.getBoundingClientRect(), d = s.dataset, ten = d.ten.split("|");
    const i = Math.max(0, Math.min(ten.length - 1, Math.floor((e.clientX - k.left) / k.width * ten.length)));
    const rong = s.viewBox.baseVal.width / ten.length;
    $$("rect", s).forEach((r) => r.classList.toggle("tro", Math.floor((+r.getAttribute("x") + 1) / rong) === i));
    d.dang = "";
    const so = (x) => { const v = document.documentElement.lang === "vi" ? x : x.replace(",", "."); return d.dv === "%" ? `${v}%` : `${v} ${d.dv}`; };
    const chu = d.tri2 ? [`${ten[i]} câu đúng`, `Nhà chiêm tinh ${so(d.tri.split("|")[i])}`, `Đoán mò ${so(d.tri2.split("|")[i])}`]
      : [s.matches(".nang") ? `${+ten[i]}–${+ten[i] + 1} giờ` : s.matches(".gio") ? `Tháng ${ten[i]}` : `${ten[i]} câu đúng`, so(d.tri.split("|")[i])];
    tip.replaceChildren(...chu.map((c, j) => el(j ? "span" : "b", "", c)).flatMap((n, j) => j > 1 ? [el("br"), n] : [n]));
    tip.hidden = false;
    const r = tip.offsetWidth;
    tip.style.left = `${Math.max(8, Math.min(innerWidth - r - 8, e.clientX - r / 2)) + scrollX}px`;
    tip.style.top = `${Math.max(8, k.top - tip.offsetHeight - 4) + scrollY}px`;
  }
  document.addEventListener("pointermove", chi);
  document.addEventListener("pointerdown", chi);
  document.addEventListener("scroll", tat, { passive: true });

  // Chấm xong đoạn mô tả mới mở kết quả của Forer.
  $$("[name=barnum]", root).forEach((o) => o.addEventListener("change", () => { $(".kh-barnum details", root).open = true; }));

  // ---- Phiếu xem nhà: ba căn, mỗi căn {ten, m: {mã mục: 0|1|2}} ----
  const KHOA = "qm-phieu-nha", ds = $("#px-ds"), tb = $("#px-tb"), oTen = $("#px-ten");
  const muc = $$("li[data-ma]", ds), can = doc(KHOA, []);
  while (can.length < 3) can.push({ ten: "", m: {} });
  const dang = () => +chonO("can").value;
  const tenCan = (i) => can[i].ten || `Căn ${i + 1}`;
  function soSanh() {
    $("#px-so-sanh").replaceChildren(...can.map((c, i) => {
      const dem = [0, 1, 2].map((v) => muc.filter((l) => c.m[l.dataset.ma] === v).length);
      const con = muc.length - dem[0] - dem[1] - dem[2];
      if (con === muc.length && i !== dang()) return null;
      const o = el("div"), p = el("p"), t = el("div", "kh-thanh");
      p.append(el("b", "", tenCan(i)), el("span", "", `${dem[0]} ổn, ${dem[1]} cần hỏi, ${dem[2]} không ổn`));
      [...dem, con].forEach((n, m) => { if (n) { const x = el("i"); x.dataset.m = m; x.style.flexGrow = n; t.append(x); } });
      o.append(p, t);
      return o;
    }).filter(Boolean));
  }
  function hien() {
    const c = can[dang()];
    oTen.value = c.ten;
    muc.forEach((l) => $$("input[type=radio]", l).forEach((r) => { r.checked = c.m[l.dataset.ma] === +r.value; }));
    soSanh();
  }
  const luu = () => { store.set(KHOA, JSON.stringify(can)); soSanh(); };
  ds.addEventListener("change", (e) => { can[dang()].m[e.target.closest("li").dataset.ma] = +e.target.value; luu(); });
  oTen.addEventListener("input", () => { can[dang()].ten = oTen.value.trim(); luu(); });
  $$("[name=can]", root).forEach((r) => r.addEventListener("change", hien));
  function chep() {
    const nhom = (v) => muc.filter((l) => can[dang()].m[l.dataset.ma] === v).map((l) => `- ${$("h3", l).textContent}`);
    const dong = [tenCan(dang())];
    [["Không ổn", 2], ["Cần hỏi", 1], ["Ổn", 0]].forEach(([t, v]) => { const n = nhom(v); if (n.length) dong.push("", `${t}:`, ...n); });
    return dong.join("\n");
  }
  root.addEventListener("click", async (e) => {
    const b = e.target.closest("[data-px]");
    if (!b) return;
    if (b.dataset.px === "in") return print();
    if (b.dataset.px === "xoa") { can[dang()] = { ten: "", m: {} }; luu(); hien(); tb.textContent = "Đã xóa."; return; }
    try { await navigator.clipboard.writeText(chep()); tb.textContent = "Đã chép kết quả."; } catch (x) { tb.textContent = "Máy không cho chép."; }
  });
  hien();

  // ---- Thử mù ----
  const form = $(".kh-form", root), KHOA_THU = "qm-thu-mu";
  const oGio = form.elements.t, oTy = $(".o-ty", form);
  const muon = () => { const on = oGio.value.startsWith("23"); oTy.classList.toggle("is-on", on); form.elements.late.required = on; if (!on) form.elements.late.value = ""; };
  oGio.addEventListener("input", muon);
  muon();
  // Mỗi lần ra đề một số mới; đặt ở pha bắt để có trước khi core.js đọc biểu mẫu.
  document.addEventListener("submit", (e) => {
    if (e.target === form) form.elements.hat.value = crypto.getRandomValues(new Uint32Array(1))[0];
  }, true);
  const congDon = () => {
    const lan = doc(KHOA_THU, []), o = $("#tm-gop");
    o.hidden = !lan.length;
    if (!lan.length) return;
    const d = lan.reduce((t, x) => t + x.d, 0), n = lan.reduce((t, x) => t + x.n, 0);
    $("[data-gop=chu]", o).textContent = `${lan.length} lần, trúng ${d}/${n} câu. Đoán mò trung bình trúng ${String(+(n / 5).toFixed(1)).replace(".", ",")} câu.`;
  };
  $("[data-gop-xoa]", root).addEventListener("click", () => { store.set(KHOA_THU, "[]"); congDon(); });
  function tungCau(de) {
    const cau = $$(".kh-cau", de), lui = $("[data-lui]", de), gui = $("[type=submit]", de);
    let i = 0;
    const den = (j, cham) => {
      i = Math.max(0, Math.min(cau.length - 1, j));
      cau.forEach((c, k) => { c.hidden = k !== i; });
      lui.disabled = i === 0;
      gui.hidden = !cau.every((c) => $(":checked", c));
      if (cham) ($(":checked", cau[i]) || $("input", cau[i])).focus({ preventScroll: true });
    };
    lui.addEventListener("click", () => den(i - 1));
    // Chọn bằng chuột hoặc chạm thì sang câu sau; phím mũi tên chỉ đổi lựa chọn, Enter mới sang câu.
    de.addEventListener("click", (e) => { if (e.target.matches("input[type=radio]") && e.detail) setTimeout(() => den(i + 1, true), reduce.matches ? 0 : 220); });
    de.addEventListener("change", () => { gui.hidden = !cau.every((c) => $(":checked", c)); });
    de.addEventListener("keydown", (e) => {
      if (e.key !== "Enter" || !e.target.matches("input[type=radio]") || i === cau.length - 1) return;
      e.preventDefault();
      if ($(":checked", cau[i])) den(i + 1, true);
    });
    den(0);
  }
  const dungDe = () => { const de = $(".kh-de", root); if (de) tungCau(de); };
  document.addEventListener("qm:phan", (e) => {
    const { dest, form: f, status } = e.detail;
    if (!root.contains(dest)) return;
    if (dest.id === "ket-qua") dungDe();
    const kq = $("[data-dung]", dest);
    if (dest.id === "tm-kq" && status === 200 && kq) {
      const lan = doc(KHOA_THU, []);
      lan.push({ d: +kq.dataset.dung, n: +kq.dataset.tong });
      store.set(KHOA_THU, JSON.stringify(lan));
      f.hidden = true; // đã chấm: làm lại thì bấm Ra đề, tránh chấm một đề nhiều lần
      congDon();
    }
    dest.scrollIntoView({ block: "nearest", behavior: reduce.matches ? "auto" : "smooth" });
  });
  dungDe();
  congDon();
})();
