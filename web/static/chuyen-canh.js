/* Chuyển cảnh (đi cùng chuyen-canh.css). Không thư viện ngoài, chỉ chạy transform và opacity.
   1. moKho: nhập đúng mật mã thì mở kho. Huy hiệu bát quái của ô mật mã thành ấn khóa giữa hai cánh cửa,
      vòng bát quái xoay một quái, khe cửa sáng lên, hai cánh mở sang hai bên, ánh vàng tràn ra rồi tắt,
      trang chủ hiện lên phía sau. Khoảng 1,55 giây; chạm, bấm chuột hoặc phím Esc, Enter, cách thì bỏ qua.
   2. trang: đổi trang (menu, thẻ trang chủ, nút Back). Trình duyệt có View Transitions thì trang cũ mờ dần
      trên trang mới; trang mới hiện dần và trượt nhẹ vào (sang ngang khi đổi giữa các mục menu, lên khi
      mở từ trang chủ hoặc về trang chủ). Trình duyệt chưa có thì chỉ có phần hiện dần của trang mới.
   3. the: đổi thẻ trong một trang (Tử Vi / Bát Tự…, Phong thủy, Văn khấn): tấm mới hiện dần, trượt theo hướng thẻ.
   Máy bật "giảm chuyển động": không có hiệu ứng nào, mở và đổi trang ngay.
   Mọi bước bắt buộc (mở trang, đổi trang) chạy bằng bộ hẹn giờ hoặc gọi thẳng, không chờ animationend. */
(function () {
  "use strict";
  const mq = window.matchMedia ? matchMedia("(prefers-reduced-motion: reduce)") : null;
  const reduced = () => !!(mq && mq.matches);
  const root = document.documentElement;
  const EASE = "cubic-bezier(.2, .8, .2, 1)";

  // ---------- 1. Mở kho ----------
  const MO = 620;    // lúc hai cánh bắt đầu mở: trang chủ được dựng phía sau cửa
  const XONG = 1550; // lúc gỡ lớp cửa
  function moKho(emblem, open) {
    let opened = false;
    const doOpen = () => { if (!opened) { opened = true; open(); } };
    if (reduced()) { doOpen(); return; }

    const vw = root.clientWidth || innerWidth, vh = innerHeight;
    const size = Math.round(Math.max(150, Math.min(Math.min(vw, vh) * .56, 280)));
    const r = emblem && emblem.getBoundingClientRect();
    const kho = document.createElement("div");
    kho.className = "kho";
    kho.setAttribute("aria-hidden", "true");
    // CSP style-src 'self': đặt biến qua CSSOM, không dùng thuộc tính style.
    kho.style.setProperty("--kho-size", size + "px");
    if (r && r.width) {
      kho.style.setProperty("--kho-dx", (r.left + r.width / 2 - vw / 2).toFixed(1) + "px");
      kho.style.setProperty("--kho-dy", (r.top + r.height / 2 - vh / 2).toFixed(1) + "px");
      kho.style.setProperty("--kho-s0", (r.width / size).toFixed(3));
    }
    const seal = () => {
      const s = document.createElement("span");
      s.className = "kho-seal";
      for (const [cls, src] of [["em-ring", "yinyang.svg"], ["em-core", "am-duong.svg"]]) {
        const img = document.createElement("img");
        img.className = cls; img.src = src; img.alt = ""; img.decoding = "sync";
        s.append(img);
      }
      return s;
    };
    const light = document.createElement("div");
    light.className = "kho-light";
    const sparks = document.createElement("span");
    sparks.className = "kho-sparks";
    for (let i = 0; i < 8; i++) sparks.append(document.createElement("i"));
    const doors = ["l", "r"].map((side) => {
      const d = document.createElement("div");
      d.className = "kho-door " + side;
      d.append(seal());
      return d;
    });
    const seam = document.createElement("i");
    seam.className = "kho-seam";
    kho.append(light, ...doors, seam, sparks);

    const form = emblem && emblem.closest("form");
    if (form) form.classList.add("kho-dang-mo");
    document.body.append(kho);

    const timers = [setTimeout(doOpen, MO), setTimeout(finish, XONG)];
    function finish() {
      timers.forEach(clearTimeout);
      kho.removeEventListener("pointerdown", finish);
      document.removeEventListener("keydown", onKey, true);
      doOpen();
      kho.remove();
      if (form) form.classList.remove("kho-dang-mo");
    }
    function onKey(e) {
      if (e.key === "Escape" || e.key === "Enter" || e.key === " ") { e.preventDefault(); finish(); }
    }
    kho.addEventListener("pointerdown", finish);
    document.addEventListener("keydown", onKey, true);
  }

  // ---------- 2. Đổi trang ----------
  // Thứ tự mục trên menu, để biết trượt sang trái hay phải. Các môn trong "Công cụ khác" đứng ngay sau mục đó.
  const MENU = ["", "la-so", "chon-ngay", "lich-van-nien", "van-khan", "phong-thuy", "tu-dien", "cong-cu", "ve-khk"];
  const viTri = (k) => { const i = MENU.indexOf(k); return i >= 0 ? i : MENU.indexOf("cong-cu") + .5; };
  let luot = 0, dangChay = [];
  const huy = () => { dangChay.forEach((a) => a.cancel()); dangChay = []; };
  if (mq && mq.addEventListener) mq.addEventListener("change", () => { if (mq.matches) huy(); });

  function hienVao(from, to) {
    const home = document.getElementById("home"), panel = document.getElementById("panel");
    const view = home && !home.hidden ? home : panel;
    if (!view || !view.animate) return;
    // Giữa hai mục menu: trượt ngang theo chiều đi. Có trang chủ ở một đầu: nhô lên.
    const ngang = from !== "" && to !== "" && from !== undefined;
    const d = viTri(to) - viTri(from);
    const x = ngang && d ? (d > 0 ? 18 : -18) : 0, y = x ? 0 : 12;
    // Độ mờ trên cả trang (giữ id cũ "khk-route-enter"); dịch chuyển trên từng khối con, không đặt transform
    // lên #home hay #panel.
    dangChay.push(view.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 240, easing: "ease-out", id: "khk-route-enter" }));
    const kids = [...view.children].filter((el) => !el.hidden && el.getClientRects().length).slice(0, 5);
    kids.forEach((el, i) => dangChay.push(el.animate(
      [{ transform: `translate(${x}px, ${y}px)` }, { transform: "none" }],
      { duration: 300, delay: i * 25, easing: EASE, fill: "backwards", id: "khk-route-rise" })));
  }

  // Phần tử đang có tiêu điểm bị ẩn theo trang cũ (vd thẻ ở trang chủ): chuyển tiêu điểm tới tên trang mới.
  function giuTieuDiem() {
    const a = document.activeElement;
    if (a && a !== document.body && a.getClientRects().length) return;
    const panel = document.getElementById("panel"), title = document.getElementById("mon-title");
    if (!panel || panel.hidden || !title) return;
    if (!title.hasAttribute("tabindex")) title.setAttribute("tabindex", "-1");
    title.focus({ preventScroll: true });
  }

  function trang(update, from, to) {
    const my = ++luot;
    huy();
    const run = () => {
      if (my !== luot) return; // đã có lượt đổi trang mới hơn
      update();
      giuTieuDiem();
      if (!reduced()) hienVao(from, to);
    };
    if (reduced() || document.hidden || typeof document.startViewTransition !== "function") { run(); return; }
    root.classList.add("vt-trang");
    let t;
    try { t = document.startViewTransition(run); } catch (e) { root.classList.remove("vt-trang"); run(); return; }
    // Đổi trang liên tiếp thì lượt cũ bị bỏ qua: nuốt lỗi "skipped" để console sạch.
    t.ready.catch(() => {});
    t.updateCallbackDone.catch(() => {});
    t.finished.catch(() => {}).then(() => { if (my === luot) root.classList.remove("vt-trang"); });
  }

  // ---------- 3. Đổi thẻ trong trang ----------
  const theCu = new WeakMap();
  function the(el, dir) {
    if (!el || !el.animate || reduced()) return;
    const prev = theCu.get(el);
    if (prev) prev.forEach((a) => a.cancel());
    const x = dir > 0 ? 14 : dir < 0 ? -14 : 0;
    const list = [el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 220, easing: "ease-out", id: "khk-tab-enter" })];
    // composite "add": cộng thêm lên hiệu ứng CSS sẵn có của tấm (vd "lift" ở #result > *), không đè mất nó.
    if (x) list.push(el.animate([{ transform: `translateX(${x}px)` }, { transform: "translateX(0)" }], { duration: 280, easing: EASE, composite: "add", id: "khk-tab-enter" }));
    theCu.set(el, list);
  }

  window.khkChuyen = { moKho, trang, the };
})();
