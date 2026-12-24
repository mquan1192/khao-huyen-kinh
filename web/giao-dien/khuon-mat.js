/* Bản đồ khuôn mặt: chạm hình thì lấy điểm gần ngón tay nhất, chép dòng tương ứng của danh sách vào thẻ;
   thanh tuổi đi cùng điểm đang chọn. Tuổi và giới tính không gửi đi, không lưu. */
"use strict";
(() => {
  const root = document.querySelector(".km");
  if (!root) return;
  const { $, $$, reduce } = window.QM;
  root.dataset.js = "1";
  const the = $("#km-the"), hinh = $(".km-hinh", root), thanh = $("#km-tuoi"), so = $(".km-tuoi output", root);
  const GAN = 34; // chạm lệch tối đa (px) vẫn tính là chạm điểm
  const CA_MAT = "cung-tuong_mao"; // cung không có hình riêng: chạm chỗ trống trên mặt
  const ds = $(".km-ds", root);
  ds.open = false;
  // Bàn phím đi bằng thanh tuổi và danh sách, không phải qua tám mươi điểm tuổi.
  $$(".km-lop-tuoi a", hinh).forEach((a) => { a.tabIndex = -1; });
  const loi = the.innerHTML;
  const sinh = $("#km-sinh");
  const nhac = (chu) => { const p = document.createElement("p"); p.className = "km-nhac"; p.textContent = chu; the.prepend(p); };
  const dong = $$("li[data-tu]", root);

  function chon(ma) {
    const li = document.getElementById(ma);
    if (!li || !root.contains(li)) return;
    const lop = $(`[name=lop][value=${ma.startsWith("cung-") ? "cung" : "tuoi"}]`, root);
    lop.checked = true;
    $$("a[aria-current]", hinh).forEach((a) => a.removeAttribute("aria-current"));
    const a = $(`a[href="#${ma}"]`, hinh);
    hinh.toggleAttribute("data-ca", ma === CA_MAT);
    if (a) {
      a.setAttribute("aria-current", "true");
      a.parentNode.append(a); // vẽ sau cùng để không bị điểm bên cạnh che
    }
    the.replaceChildren(...[...li.childNodes].map((n) => n.cloneNode(true)));
    if (li.dataset.tu) {
      const t = +thanh.value;
      if (t < +li.dataset.tu || t > +li.dataset.den) thanh.value = li.dataset.tu;
      so.value = thanh.value;
    }
  }
  const theoTuoi = () => {
    const t = +thanh.value;
    const li = dong.find((d) => +d.dataset.tu <= t && t <= +d.dataset.den);
    if (li) chon(li.id);
  };

  // Năm sinh đổi ra tuổi mụ của năm nay; chỉ tính khi đủ bốn chữ số và trong khoảng 1 đến 99 tuổi.
  sinh.addEventListener("input", () => {
    const nam = /^\d{4}$/.test(sinh.value.trim()) ? +sinh.value : 0;
    const sai = sinh.value.trim().length >= 4 && (nam < +sinh.dataset.tu || nam > +sinh.dataset.nay);
    sinh.setAttribute("aria-invalid", String(sai));
    if (sai) { the.replaceChildren(); nhac(`Nhập năm từ ${sinh.dataset.tu} đến ${sinh.dataset.nay}.`); return; }
    if (!nam) return;
    thanh.value = +sinh.dataset.nay - nam + 1;
    theoTuoi();
    nhac("Vùng của năm nay");
    cuonToi();
  });

  hinh.addEventListener("click", (e) => {
    e.preventDefault();
    let a = e.target.closest("a");
    if (!$("[value=cung]", root).checked && e.detail) {
      let gan = GAN;
      a = null;
      for (const d of $$(".km-lop-tuoi a", hinh)) {
        const r = d.firstElementChild.getBoundingClientRect();
        const cach = Math.hypot(r.x + r.width / 2 - e.clientX, r.y + r.height / 2 - e.clientY);
        if (cach < gan) { gan = cach; a = d; }
      }
    }
    if (a) chon(a.getAttribute("href").slice(1));
    else if ($("[value=cung]", root).checked) chon(CA_MAT);
  });
  root.addEventListener("click", (e) => {
    const a = e.target.closest("p a[href^='#']");
    if (a) { e.preventDefault(); chon(a.getAttribute("href").slice(1)); return; }
    const b = e.target.closest("[data-buoc]");
    if (b) { thanh.value = +thanh.value + +b.dataset.buoc; theoTuoi(); }
  });
  thanh.addEventListener("input", theoTuoi);
  // Trên điện thoại thẻ dính ở đáy: thả thanh tuổi mà điểm bị thẻ che thì cuộn cho thấy.
  const cuonToi = () => {
    const a = $("a[aria-current]", hinh);
    const che = a ? a.getBoundingClientRect().bottom + 12 - the.getBoundingClientRect().top : 0;
    if (che > 0 && innerWidth < 900) scrollBy({ top: che, behavior: reduce.matches ? "auto" : "smooth" });
  };
  thanh.addEventListener("change", cuonToi);
  $$("[name=lop]", root).forEach((o) => o.addEventListener("change", () => {
    $$("a[aria-current]", hinh).forEach((a) => a.removeAttribute("aria-current"));
    hinh.removeAttribute("data-ca");
    the.innerHTML = loi;
  }));
  // Mở bằng địa chỉ có #km-28: chọn trên hình, gấp lại danh sách mà trình duyệt vừa mở để cuộn tới.
  if (location.hash.length > 1) {
    chon(location.hash.slice(1));
    addEventListener("load", () => requestAnimationFrame(() => { ds.open = false; scrollTo(0, 0); }), { once: true });
  }
  // Chưa chọn gì: hiện sẵn một ví dụ để thấy trang trả lời điều gì.
  if (!$("a[aria-current]", hinh)) { theoTuoi(); nhac("Ví dụ"); }
})();
