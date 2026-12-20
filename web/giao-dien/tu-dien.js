/* Từ điển: ô tìm không phân biệt dấu (nhiều từ thì phải khớp hết), lọc theo nhóm, bộ đếm. Trang đã dựng
   sẵn đủ mục ở máy chủ; không có JS vẫn đọc được, chỉ không lọc. */
"use strict";
(() => {
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const q = $("#td-q"), dem = $("#td-dem"), rong = $("#td-rong"), han = $("#td-han");
  if (!q || !dem) return;
  // Bỏ dấu, đ thành d, viết thường: "mệnh" khớp "menh".
  const fold = (s) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
  const muc = $$(".muc").map((el) => ({ el, g: el.dataset.g, s: fold(el.textContent + " " + (el.dataset.a || "")) }));
  const o = $$(".td-o").map((el) => ({ el, s: fold(el.dataset.h + " " + el.dataset.s) }));
  const nhom = $$(".td-nhom");
  const tong = Number(dem.dataset.tong), tongHan = Number(dem.dataset.han);
  const chips = $$(".td-chip .chip");
  let g = "";

  function ap() {
    const toks = fold(q.value.trim()).split(/\s+/).filter(Boolean);
    const khop = (s) => toks.every((t) => s.includes(t));
    let nm = 0, nh = 0;
    for (const m of muc) {
      const v = g !== "*han" && (g === "" || m.g === g) && khop(m.s);
      m.el.hidden = !v;
      if (v) nm++;
    }
    for (const x of o) {
      const v = (g === "" || g === "*han") && khop(x.s);
      x.el.hidden = !v;
      if (v) nh++;
    }
    // Đang tìm và ít kết quả thì mở sẵn từng mục.
    for (const m of muc) if (!m.el.hidden) m.el.open = toks.length > 0 && nm <= 10;
    for (const n of nhom) n.hidden = !n.querySelector(".td-o:not([hidden])");
    if (han) han.hidden = (g !== "" && g !== "*han") || (nh === 0 && (toks.length > 0 || g === "*han"));
    rong.hidden = nm + nh > 0;
    dem.textContent = toks.length || g
      ? `${g === "*han" ? "" : `${nm} / ${tong} thuật ngữ, `}${nh} / ${tongHan} chữ Hán`
      : `${tong} thuật ngữ, ${tongHan} chữ Hán`;
  }
  q.addEventListener("input", ap);
  q.addEventListener("keydown", (e) => { if (e.key === "Enter") e.preventDefault(); });
  chips.forEach((b) => b.addEventListener("click", () => {
    g = b.dataset.g;
    chips.forEach((x) => x.setAttribute("aria-pressed", String(x === b)));
    ap();
  }));
  // /tu-dien#han mở thẳng bảng chữ Hán.
  if (location.hash === "#han") { const b = chips.find((x) => x.dataset.g === "*han"); if (b) b.click(); }
  ap();
})();
