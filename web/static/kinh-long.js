/* Kính lỏng (16/12/2026): dựng thanh đáy điện thoại từ menu #nav, gắn lớp lens cho nút 典, rồi bật mép khúc xạ
   (liquid-glass.js) cho tối đa ba lớp nổi: đầu trang, thanh đáy, nút 典. Không đổi dữ liệu hay đường dẫn của trang. */
"use strict";
(function () {
  const DOCK = [["", "宅", "Trang chủ"], ["la-so", "命", "Lá số"], ["chon-ngay", "擇", "Chọn ngày"], ["lich-van-nien", "曆", "Lịch"]];
  const phone = matchMedia("(max-width: 720px)");
  const lens = () => { const s = document.createElement("span"); s.className = "lg__lens"; s.setAttribute("aria-hidden", "true"); return s; };
  const addLens = (el) => { if (el && !el.querySelector(":scope > .lg__lens")) { el.classList.add("lg"); el.prepend(lens()); } };
  let dock = null, more = null, moreBtn = null, timer = 0;

  function glassOn() {
    if (!window.LiquidGlass || document.body.classList.contains("embed")) return;
    clearTimeout(timer);
    timer = setTimeout(() => {
      const sel = phone.matches ? "header#top.lg, .lg-dock, #gloss-fab.lg" : "header#top.lg, #gloss-fab.lg";
      window.LiquidGlass.start({ selector: sel, scale: 60, blur: 2 });
    }, 60);
  }

  function setMore(open) {
    if (!more) return;
    more.hidden = !open;
    moreBtn.setAttribute("aria-expanded", String(open));
  }

  function mark() {
    if (!dock) return;
    const nav = document.getElementById("nav");
    const key = (location.hash || "#").slice(1).split(/[?&]/)[0];
    const onKey = nav && nav.querySelector("a.on") ? nav.querySelector("a.on").dataset.key : key;
    let inDock = false;
    for (const a of dock.querySelectorAll("a")) {
      const on = a.dataset.key === onKey;
      if (on) { a.setAttribute("aria-current", "page"); inDock = true; } else a.removeAttribute("aria-current");
    }
    for (const a of more.querySelectorAll("a")) a.classList.toggle("on", a.dataset.key === onKey);
    moreBtn.classList.toggle("on", !inDock && !!more.querySelector("a.on"));
    dock.hidden = !!(nav && nav.hidden);
  }

  function build(nav) {
    if (dock || !nav.children.length) return;
    dock = document.createElement("nav");
    dock.className = "lg-dock lg"; dock.setAttribute("aria-label", "Mục chính");
    dock.append(lens());
    const keys = new Set(DOCK.map((x) => x[0]));
    for (const [key, g, t] of DOCK) {
      const a = document.createElement("a");
      a.href = key ? `#${key}` : "#"; a.dataset.key = key;
      a.innerHTML = `<span class="lg-g" aria-hidden="true">${g}</span><span>${t}</span>`;
      dock.append(a);
    }
    more = document.createElement("div");
    more.className = "lg-more"; more.id = "lg-more"; more.hidden = true;
    more.setAttribute("role", "group"); more.setAttribute("aria-label", "Các mục khác");
    for (const a of nav.querySelectorAll("a")) {
      if (keys.has(a.dataset.key)) continue;
      const b = document.createElement("a");
      b.href = a.getAttribute("href"); b.dataset.key = a.dataset.key; b.textContent = a.textContent;
      more.append(b);
    }
    moreBtn = document.createElement("button");
    moreBtn.type = "button"; moreBtn.setAttribute("aria-expanded", "false"); moreBtn.setAttribute("aria-controls", "lg-more");
    moreBtn.innerHTML = '<span class="lg-g" aria-hidden="true">⋯</span><span>Thêm</span>';
    moreBtn.addEventListener("click", (e) => { e.stopPropagation(); setMore(more.hidden); });
    dock.append(moreBtn);
    // Bấm lại mục đang mở thì về đầu trang, giống menu trên.
    dock.addEventListener("click", (e) => {
      const a = e.target.closest("a");
      if (a && a.getAttribute("href") === (location.hash || "#")) { e.preventDefault(); window.scrollTo(0, 0); }
    });
    more.addEventListener("click", (e) => { if (e.target.closest("a")) setMore(false); });
    document.addEventListener("click", (e) => { if (!more.hidden && !more.contains(e.target)) setMore(false); });
    document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !more.hidden) { setMore(false); moreBtn.focus(); } });
    document.body.append(more, dock);
    new MutationObserver(mark).observe(nav, { attributes: true, subtree: true, attributeFilter: ["class", "hidden"] });
    window.addEventListener("hashchange", () => { setMore(false); mark(); });
    mark();
    glassOn();
  }

  function init() {
    if (document.body.classList.contains("embed")) return;
    addLens(document.getElementById("top"));
    const nav = document.getElementById("nav");
    if (nav) { build(nav); if (!dock) new MutationObserver((_, o) => { build(nav); if (dock) o.disconnect(); }).observe(nav, { childList: true }); }
    // Nút 典 do glossary.js tạo lúc trang có từ cần tra.
    const fabWatch = () => {
      const fab = document.getElementById("gloss-fab");
      if (fab && !fab.classList.contains("lg")) { addLens(fab); glassOn(); return true; }
      return !!fab;
    };
    if (!fabWatch()) new MutationObserver((_, o) => { if (fabWatch()) o.disconnect(); }).observe(document.body, { childList: true });
    phone.addEventListener("change", () => { setMore(false); glassOn(); });
    glassOn();
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
