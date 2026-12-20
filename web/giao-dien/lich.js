/* Lịch: chạm một ngày thì hiện ngay bảng chi tiết (mọi ngày của tháng đã có sẵn trong trang) và cập nhật
   địa chỉ (?ngay=) để chia sẻ được. Không có JavaScript thì ô ngày là liên kết thường tải lại trang.
   Phím mũi tên chuyển ngày trong lưới. Không dữ liệu cá nhân. */
"use strict";
(() => {
  const root = document.querySelector(".lv");
  if (!root) return;
  const { $, $$, reduce } = window.QM;
  root.dataset.js = "1";
  const luoi = $(".lv-luoi", root);
  const bang = $(".lv-cts", root);
  if (!luoi || !bang) return;

  function chon(a, cuon) {
    const iso = a.dataset.d;
    const p = $(`#d-${iso}`, bang);
    if (!p) return;
    for (const x of $$(".lv-ct", bang)) x.hidden = x !== p;
    for (const x of $$(".ngay[data-d]", luoi)) {
      const on = x === a;
      x.classList.toggle("is-sel", on);
      if (on) x.setAttribute("aria-current", "true"); else x.removeAttribute("aria-current");
    }
    try { history.replaceState(null, "", a.getAttribute("href")); } catch (e) { /* trang mở từ tệp */ }
    // Màn hẹp: bảng nằm dưới lưới, kéo tới khi đã chạm.
    if (cuon && matchMedia("(max-width: 1023px)").matches) p.scrollIntoView({ block: "nearest", behavior: reduce.matches ? "auto" : "smooth" });
  }
  luoi.addEventListener("click", (e) => {
    const a = e.target.closest("a.ngay[data-d]");
    if (a) { e.preventDefault(); chon(a, true); }
  });
  luoi.addEventListener("keydown", (e) => {
    const buoc = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[e.key];
    if (!buoc) return;
    const o = $$("a.ngay[data-d]", luoi);
    const i = o.indexOf(document.activeElement);
    if (i < 0 || !o[i + buoc]) return;
    e.preventDefault();
    o[i + buoc].focus();
  });
})();
