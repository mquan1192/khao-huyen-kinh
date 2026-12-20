/* Về QMystic: nút lọc thư tịch (tất cả, đang trích, đã đọc, theo môn). Trang đã dựng đủ ở máy chủ. */
"use strict";
(() => {
  const nut = [...document.querySelectorAll(".ve-loc .chip")];
  const hang = [...document.querySelectorAll(".ve-hang[data-mon]")];
  const muc = [...document.querySelectorAll(".ve-mon")];
  if (!nut.length) return;
  const khop = (h, k) => !k || (k === "trich" ? h.dataset.lop === "trich" : k === "doc" ? h.dataset.doc === "1" : h.dataset.mon === k);
  nut.forEach((b) => b.addEventListener("click", () => {
    const k = b.dataset.loc;
    nut.forEach((x) => x.setAttribute("aria-pressed", String(x === b)));
    for (const h of hang) h.hidden = !khop(h, k);
    for (const m of muc) {
      const con = m.querySelectorAll(".ve-hang:not([hidden])").length;
      m.hidden = con === 0;
      const so = m.querySelector("h3 small");
      if (so) so.textContent = String(con);
    }
  }));
})();
