/* Chuyển động duy nhất của giao diện: chạm huy hiệu bát quái thì lõi âm dương xoay nhanh một nhịp.
   Các hiệu ứng cũ (bụi sao, vệt sáng theo con trỏ, nghiêng 3D, vòng sóng) đã bỏ ngày 25/11/2026.
   window.khkFx giữ lại dạng rỗng vì app.js, chon-ngay.js và hom-nay.js còn gọi. */
(function () {
  "use strict";
  const reduce = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
  window.khkFx = { burst() {}, refresh() {} };
  document.addEventListener("click", (e) => {
    const m = e.target.closest && e.target.closest(".emblem");
    if (!m || reduce || m.classList.contains("sm")) return;
    m.classList.remove("boost");
    void m.offsetWidth;
    m.classList.add("boost");
  });
})();
