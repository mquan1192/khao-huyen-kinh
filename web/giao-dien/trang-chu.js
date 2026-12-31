/* Trang chủ: hiệu ứng của bản cũ (web/static/home-fx.js), giữ nguyên.
   (Đi cùng css/trang-chu.css.)
   1. Tên 考玄經: chạm một chữ thì dòng bên dưới đổi sang nghĩa của chữ đó; chạm lần nữa thì về nghĩa cả tên.
   2. Hiệu ứng của thẻ: mỗi thẻ diễn một lượt khi hiện ra trên màn hình, sau đó chỉ diễn lại khi rê chuột, chạm
      hoặc đưa tiêu điểm bàn phím tới. Diễn bằng lớp .play; hết lượt thì gỡ lớp, hình về trạng thái đã vẽ xong.
   Máy bật "giảm chuyển động" thì CSS đã tắt animation, phần này không cần làm gì thêm. */
(function () {
  "use strict";
  const mean = document.getElementById("hk-mean");
  const chars = document.querySelectorAll(".hk-ch");
  if (mean && chars.length) {
    const base = mean.textContent;
    for (const b of chars) {
      b.addEventListener("click", () => {
        const on = b.getAttribute("aria-pressed") === "true";
        for (const x of chars) x.setAttribute("aria-pressed", "false");
        if (on) { mean.textContent = base; return; }
        b.setAttribute("aria-pressed", "true");
        mean.textContent = b.dataset.m;
      });
    }
  }

  const tiles = Array.from(document.querySelectorAll(".trang-chu .tile"));
  if (!tiles.length) return;
  const LUOT = 6500; // dài hơn hiệu ứng dài nhất (kính lúp 5,4 giây)
  const timers = new WeakMap();
  function play(t) {
    if (timers.get(t) || document.hidden) return;
    t.classList.add("play");
    timers.set(t, setTimeout(() => { t.classList.remove("play"); timers.delete(t); }, LUOT));
  }
  for (const t of tiles) {
    t.addEventListener("pointerenter", () => play(t), { passive: true });
    t.addEventListener("touchstart", () => play(t), { passive: true });
    t.addEventListener("focus", () => play(t));
  }
  if ("IntersectionObserver" in window) {
    const io = new IntersectionObserver((entries) => {
      for (const en of entries) {
        if (en.isIntersecting) setTimeout(() => play(en.target), 400 + tiles.indexOf(en.target) * 320);
      }
    }, { threshold: 0.6 });
    for (const t of tiles) io.observe(t);
  }

  // U-09: vòng lặp của huy hiệu và sao lấp lánh ở đầu trang chủ dừng khi cuộn khỏi màn hình, chạy lại khi thấy.
  const hero = document.querySelector(".home-hero");
  if (hero && "IntersectionObserver" in window) {
    new IntersectionObserver((es) => { for (const e of es) hero.classList.toggle("fx-paused", !e.isIntersecting); }).observe(hero);
  }
})();

/* Lối vào Hôm nay của tôi: người đã đăng nhập thì thay dòng chung bằng dòng của họ. Lỗi thì giữ dòng chung. */
(function () {
  "use strict";
  const loi = document.querySelector(".hn-loi");
  if (!loi || !window.qid) return;
  window.qid.then(async (m) => {
    if (!m.signed_in) return;
    try {
      const r = await fetch("/api/hom-nay-cua-toi?gon=1", { cache: "no-store" });
      if (!r.ok) return;
      const a = new DOMParser().parseFromString(await r.text(), "text/html").querySelector(".hn-loi");
      if (a) loi.replaceWith(a);
    } catch (e) { /* giữ dòng chung */ }
  });
})();
