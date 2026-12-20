/* Kính lỏng: khúc xạ ở mép kính cho thanh điều hướng và tấm kính chính của màn (lg.js, chỉ Chromium; trình
   duyệt khác giữ kính mờ), vặn vòng 12 giờ bằng ngón tay. Giọt kính trượt giữa các mục nhờ chuyển cảnh giữa
   hai trang (CSS @view-transition, hướng do boot.js đặt). Không có vòng lặp. */
"use strict";
(() => {
  const QM = window.QM;
  if (!QM) return;
  const { $ } = QM;
  const CHI = "子丑寅卯辰巳午未申酉戌亥";

  // kính lỏng: thanh dưới hoặc thanh trên (mỗi lúc chỉ hiện một) + tấm kính chính trong <main> (tối đa 3 tấm)
  if (window.LiquidGlass) requestAnimationFrame(() => window.LiquidGlass.start({ selector: ".dock, .nav-tren, main .lg", scale: 60, blur: 4 }));

  // vòng 12 giờ: chạm hoặc vặn (Tý ở đỉnh, theo chiều kim đồng hồ)
  const dial = $(".dial");
  if (dial) {
    let drag = false, lastB = null;
    const pick = (e) => {
      const r = dial.getBoundingClientRect();
      const a = Math.atan2(e.clientX - (r.left + r.width / 2), -(e.clientY - (r.top + r.height / 2)));
      const i = ((Math.round(a / (Math.PI / 6)) % 12) + 12) % 12;
      if (CHI[i] !== lastB) { lastB = CHI[i]; QM.selGio(CHI[i]); }
    };
    dial.addEventListener("pointerdown", (e) => { if (e.target.closest(".dial-mid .term")) return; drag = true; dial.setPointerCapture(e.pointerId); pick(e); });
    dial.addEventListener("pointermove", (e) => { if (drag) pick(e); });
    dial.addEventListener("pointerup", () => { drag = false; });
    dial.addEventListener("pointercancel", () => { drag = false; });
    document.addEventListener("qm:gio", (e) => {
      const i = CHI.indexOf(e.detail.b);
      const cur = parseFloat(dial.style.getPropertyValue("--rot")) || Number(dial.dataset.now || 0) * 30;
      let next = i * 30;
      while (next - cur > 180) next -= 360;
      while (cur - next > 180) next += 360;
      dial.style.setProperty("--rot", next + "deg");
    });
  }
})();
