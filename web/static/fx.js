/* Hiệu ứng của giao diện kính (đi cùng fx.css). Không thư viện ngoài, không sửa nội dung trang.
   1. Nền trời: cực quang (CSS) và sao lấp lánh trên canvas, có chòm Bắc Đẩu và Nam Đẩu.
   2. Lá số: chạm một cung thì sáng tam phương tứ chính.
   Từ 25/11/2026 bỏ sao băng và mọi hiệu ứng theo chuột (gợn nước, bụi vàng khi bấm; ánh sáng theo con trỏ,
   ô nghiêng, nền lệch theo chuột) theo yêu cầu của anh Quân.
   Máy bật "giảm chuyển động": chỉ vẽ trời sao đứng yên. */
(function () {
  "use strict";
  const mq = window.matchMedia ? matchMedia("(prefers-reduced-motion: reduce)") : null;
  let reduce = !!(mq && mq.matches);
  const root = document.documentElement;
  const DPR = Math.min(window.devicePixelRatio || 1, 2);
  const TAU = Math.PI * 2;
  const isLight = () => root.dataset.theme === "light";

  // ---------- Dựng lớp nền (HTML không được mang style nội tuyến nên tạo ở đây) ----------
  const sky = document.createElement("div");
  sky.className = "fx-sky";
  sky.setAttribute("aria-hidden", "true");
  for (let i = 0; i < 4; i++) sky.append(document.createElement("i"));
  const cv = document.createElement("canvas");
  sky.append(cv);
  document.body.prepend(sky);
  const g = cv.getContext("2d");

  // Số ngẫu nhiên có hạt giống: trời sao giống nhau mỗi lần mở, không nhảy khi đổi cỡ màn hình.
  function rng(seed) {
    return function () {
      seed |= 0; seed = (seed + 0x6d2b79f5) | 0;
      let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  // Toạ độ chuẩn hoá (0..1) của hai chòm sao làm nên tên "Đẩu Số".
  const BAC_DAU = { pts: [[0, .16], [.05, .44], [.31, .5], [.34, .27], [.56, .17], [.74, .06], [1, .15]], seg: [[0, 1], [1, 2], [2, 3], [3, 0], [3, 4], [4, 5], [5, 6]] };
  const NAM_DAU = { pts: [[0, 0], [.24, .26], [.46, .36], [.68, .22], [.9, .5], [.66, .68]], seg: [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 2]] };

  let W = 0, H = 0, stars = [];
  let pal = null;

  function palette() {
    pal = isLight()
      ? { star: ["122,87,18", "150,104,16", "165,60,40"], amp: .5, line: "rgba(122,87,18,.20)", node: "122,87,18" }
      : { star: ["255,255,255", "255,232,186", "196,206,255"], amp: 1, line: "rgba(214,212,250,.20)", node: "255,236,190" };
  }

  function resize() {
    W = sky.clientWidth || window.innerWidth;
    H = sky.clientHeight || window.innerHeight;
    cv.width = Math.round(W * DPR); cv.height = Math.round(H * DPR);
    g.setTransform(DPR, 0, 0, DPR, 0, 0);
    const n = Math.max(50, Math.min(200, Math.round((W * H) / 5200)));
    const r = rng(20261125);
    stars = [];
    for (let i = 0; i < n; i++) {
      const big = r() > .9;
      stars.push({ x: r(), y: r(), r: big ? 1.1 + r() * .7 : .35 + r() * .65, a: big ? .8 + r() * .2 : .25 + r() * .5,
        tw: .5 + r() * 1.7, ph: r() * TAU, d: .25 + r() * .75, c: r() > .82 ? 1 : r() > .7 ? 2 : 0, big });
    }
  }

  function constellation(def, ox, oy, size, t, depth, dim) {
    const sy = (window.scrollY || 0) * .03 * depth;
    const P = def.pts.map(([x, y]) => [ox + x * size, oy + y * size - sy]);
    g.globalAlpha = dim;
    g.strokeStyle = pal.line;
    g.lineWidth = 1;
    g.beginPath();
    for (const [a, b] of def.seg) { g.moveTo(P[a][0], P[a][1]); g.lineTo(P[b][0], P[b][1]); }
    g.stroke();
    P.forEach(([x, y], i) => {
      const a = (.72 + .28 * Math.sin(t * .9 + i * 1.7)) * (pal.amp < 1 ? .7 : 1);
      g.fillStyle = `rgba(${pal.node},${(a * .22).toFixed(3)})`;
      g.beginPath(); g.arc(x, y, 5.5, 0, TAU); g.fill();
      g.fillStyle = `rgba(${pal.node},${a.toFixed(3)})`;
      g.beginPath(); g.arc(x, y, 1.7, 0, TAU); g.fill();
    });
    g.globalAlpha = 1;
  }

  function drawSky(ms) {
    const t = ms / 1000;
    const sy = window.scrollY || 0;
    g.clearRect(0, 0, W, H);
    for (const s of stars) {
      const a = s.a * (reduce ? .8 : .55 + .45 * Math.sin(t * s.tw + s.ph)) * pal.amp;
      const x = s.x * W;
      let y = (s.y * H - sy * .05 * s.d) % H;
      if (y < 0) y += H;
      g.fillStyle = `rgba(${pal.star[s.c]},${a.toFixed(3)})`;
      if (s.big) {
        g.beginPath(); g.arc(x, y, s.r, 0, TAU); g.fill();
        g.fillRect(x - s.r * 3.2, y - .3, s.r * 6.4, .6);
        g.fillRect(x - .3, y - s.r * 3.2, .6, s.r * 6.4);
      } else g.fillRect(x - s.r, y - s.r, s.r * 2, s.r * 2);
    }
    // Hai chòm sao không được nằm đè lên chữ. Màn rộng: thu vừa hai lề ngoài cột nội dung (1040px).
    // Màn hẹp không có lề: vẽ mờ hẳn, lùi xuống dưới phần đầu trang.
    const margin = (W - 1040) / 2;
    if (margin >= 150) {
      const big = Math.min(margin - 36, 330), small = Math.min(margin - 48, 210);
      constellation(BAC_DAU, W - margin + (margin - big) / 2, Math.max(150, H * .2), big, t, .45, 1);
      constellation(NAM_DAU, (margin - small) / 2, H - small - Math.max(40, H * .1), small, t + 2, .3, 1);
    } else {
      const big = Math.min(W * .5, 330), small = Math.min(W * .34, 210);
      constellation(BAC_DAU, W - big - Math.max(18, W * .06), Math.max(190, H * .34), big, t, .45, .3);
      constellation(NAM_DAU, Math.max(14, W * .05), H - small - Math.max(40, H * .08), small, t + 2, .3, .3);
    }
  }

  // Các trang vẫn gọi burst() khi mở khoá hoặc gieo quẻ và refresh() sau khi vẽ lại nội dung;
  // giữ hai hàm cho các trang đó, nhưng không còn vẽ gì.
  window.khkFx = {
    burst() {},
    refresh() {},
  };

  // ---------- Lá số: tam phương tứ chính ----------
  const SVG = "http://www.w3.org/2000/svg";
  let picked = null, pickRo = null;
  function clearPick() {
    if (!picked) return;
    picked.grid.classList.remove("fx-pick");
    picked.grid.querySelectorAll(".fx-sel, .fx-tamhop, .fx-xung").forEach((c) => c.classList.remove("fx-sel", "fx-tamhop", "fx-xung"));
    picked.grid.querySelectorAll("svg.fx-tam").forEach((s) => s.remove());
    if (pickRo) { pickRo.disconnect(); pickRo = null; }
    picked = null;
  }
  function lines() {
    if (!picked) return;
    const { grid, cell, tam, xung } = picked;
    grid.querySelectorAll("svg.fx-tam").forEach((s) => s.remove());
    if (getComputedStyle(grid).gridTemplateColumns.split(" ").length !== 4) return; // màn hẹp xếp 2 cột, đường nối không còn nghĩa
    const gr = grid.getBoundingClientRect();
    // Đường nối bắt đầu ở mép trong của mỗi cung (phía tâm lá số) để không gạch qua tên sao.
    const mid = (c) => {
      const r = c.getBoundingClientRect();
      const cx = r.left - gr.left + r.width / 2, cy = r.top - gr.top + r.height / 2;
      const dx = gr.width / 2 - cx, dy = gr.height / 2 - cy;
      const k = Math.min(1, dx ? r.width / 2 / Math.abs(dx) : 1, dy ? r.height / 2 / Math.abs(dy) : 1);
      return [cx + dx * k, cy + dy * k];
    };
    const svg = document.createElementNS(SVG, "svg");
    svg.setAttribute("class", "fx-tam");
    svg.setAttribute("viewBox", `0 0 ${gr.width} ${gr.height}`);
    svg.setAttribute("aria-hidden", "true");
    const path = (cls, pts, close) => {
      const p = document.createElementNS(SVG, "path");
      p.setAttribute("class", cls);
      p.setAttribute("pathLength", "1");
      p.setAttribute("d", "M" + pts.map((q) => q.map((v) => v.toFixed(1)).join(" ")).join(" L") + (close ? " Z" : ""));
      svg.append(p);
    };
    if (tam.length === 2) path("t", [mid(cell), mid(tam[0]), mid(tam[1])], true);
    if (xung) path("x", [mid(cell), mid(xung)], false);
    grid.append(svg);
  }
  document.addEventListener("click", (e) => {
    const t = e.target instanceof Element ? e.target : null;
    const cell = t && t.closest(".tuvi .cung[data-chi]");
    if (!cell) { if (picked && t && !t.closest(".gl-pop, .tuvi-mode, .pc-sheet, .tour")) clearPick(); return; }
    if (t.closest(".gl-t, button, a")) return; // chạm tên sao là mở chú giải
    const grid = cell.closest(".tuvi");
    const again = picked && picked.cell === cell;
    clearPick();
    if (again) return;
    const by = {};
    grid.querySelectorAll(".cung[data-chi]").forEach((c) => { by[c.dataset.chi] = c; });
    const i = Number(cell.dataset.chi);
    const tam = [by[(i + 4) % 12], by[(i + 8) % 12]].filter(Boolean), xung = by[(i + 6) % 12] || null;
    cell.classList.add("fx-sel");
    tam.forEach((c) => c.classList.add("fx-tamhop"));
    if (xung) xung.classList.add("fx-xung");
    grid.classList.add("fx-pick");
    picked = { grid, cell, tam, xung };
    lines();
    if (window.ResizeObserver) { pickRo = new ResizeObserver(lines); pickRo.observe(grid); }
  });

  // ---------- Cuộn, đổi giao diện, vòng vẽ ----------
  const head = document.querySelector("header#top");
  const onScroll = () => { if (head) head.classList.toggle("fx-scrolled", (window.scrollY || 0) > 6); };
  window.addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  // Đổi Sáng/Tối: app.js hòa màu cả trang bằng View Transition; ở đây chỉ đổi bảng màu bầu trời.
  new MutationObserver(() => {
    palette();
    if (reduce) drawSky(0);
  }).observe(root, { attributes: true, attributeFilter: ["data-theme"] });

  let lastSky = 0, running = false;
  function loop(ms) {
    if (reduce || document.hidden) { running = false; return; }
    if (ms - lastSky > 40) { lastSky = ms; drawSky(ms); } // khoảng 24 hình mỗi giây là đủ cho sao nhấp nháy
    requestAnimationFrame(loop);
  }
  function start() {
    if (reduce) { drawSky(0); return; }
    if (!running) { running = true; requestAnimationFrame(loop); }
  }
  document.addEventListener("visibilitychange", start);
  // Tab ẩn: dừng mọi hiệu ứng CSS lặp vô hạn (cực quang, huy hiệu, sao), quay lại thì chạy tiếp.
  const pauseHidden = () => root.classList.toggle("fx-hidden", document.hidden);
  document.addEventListener("visibilitychange", pauseHidden);
  let rsT = 0;
  window.addEventListener("resize", () => { clearTimeout(rsT); rsT = setTimeout(() => { resize(); start(); }, 120); });
  if (mq && mq.addEventListener) mq.addEventListener("change", () => { reduce = mq.matches; start(); });

  palette();
  resize();
  start();
})();
