/* Hiệu ứng của giao diện kính (đi cùng fx.css). Không thư viện ngoài, không sửa nội dung trang.
   1. Nền trời: cực quang (CSS) và sao lấp lánh trên canvas, có chòm Bắc Đẩu và Nam Đẩu, thỉnh thoảng một vệt sao băng.
   2. Lớp trên cùng: gợn nước và bụi vàng ở chỗ vừa chạm.
   3. Ánh sáng đi theo con trỏ hoặc ngón tay trên mặt kính; ô mục lục nghiêng theo chỗ chạm.
   4. Lá số: chạm một cung thì sáng tam phương tứ chính.
   Máy bật "giảm chuyển động": chỉ vẽ trời sao đứng yên, bỏ hết phần còn lại. */
(function () {
  "use strict";
  const mq = window.matchMedia ? matchMedia("(prefers-reduced-motion: reduce)") : null;
  let reduce = !!(mq && mq.matches);
  const root = document.documentElement;
  const DPR = Math.min(window.devicePixelRatio || 1, 2);
  const TAU = Math.PI * 2;
  const isLight = () => root.dataset.theme === "light";

  // ---------- Dựng hai lớp nền (HTML không được mang style nội tuyến nên tạo ở đây) ----------
  const sky = document.createElement("div");
  sky.className = "fx-sky";
  sky.setAttribute("aria-hidden", "true");
  for (let i = 0; i < 4; i++) sky.append(document.createElement("i"));
  const cv = document.createElement("canvas");
  sky.append(cv);
  const top = document.createElement("canvas");
  top.className = "fx-top";
  top.setAttribute("aria-hidden", "true");
  document.body.prepend(sky);
  document.body.append(top);
  const g = cv.getContext("2d");
  const tg = top.getContext("2d");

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

  let W = 0, H = 0, stars = [], shoot = null, nextShoot = 0;
  let px = 0, py = 0, tx = 0, ty = 0; // lệch theo con trỏ
  let pal = null;

  function palette() {
    pal = isLight()
      ? { star: ["122,87,18", "150,104,16", "165,60,40"], amp: .5, line: "rgba(122,87,18,.20)", node: "122,87,18", shoot: "168,122,16",
          spark: ["168,122,16", "165,40,31", "122,87,18"], ring: "140,100,20", blend: "source-over" }
      : { star: ["255,255,255", "255,232,186", "196,206,255"], amp: 1, line: "rgba(214,212,250,.20)", node: "255,236,190", shoot: "255,244,214",
          spark: ["255,236,180", "217,189,120", "196,180,255"], ring: "232,208,150", blend: "lighter" };
  }

  function resize() {
    W = sky.clientWidth || window.innerWidth;
    H = sky.clientHeight || window.innerHeight;
    for (const c of [cv, top]) { c.width = Math.round(W * DPR); c.height = Math.round(H * DPR); }
    g.setTransform(DPR, 0, 0, DPR, 0, 0);
    tg.setTransform(DPR, 0, 0, DPR, 0, 0);
    const n = Math.max(50, Math.min(200, Math.round((W * H) / 5200)));
    const r = rng(20261125);
    stars = [];
    for (let i = 0; i < n; i++) {
      const big = r() > .9;
      stars.push({ x: r(), y: r(), r: big ? 1.1 + r() * .7 : .35 + r() * .65, a: big ? .8 + r() * .2 : .25 + r() * .5,
        tw: .5 + r() * 1.7, ph: r() * TAU, d: .25 + r() * .75, c: r() > .82 ? 1 : r() > .7 ? 2 : 0, big });
    }
  }

  function constellation(def, ox, oy, size, t, depth) {
    const sy = (window.scrollY || 0) * .03 * depth;
    const P = def.pts.map(([x, y]) => [ox + x * size + px * depth, oy + y * size + py * depth - sy]);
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
  }

  function drawSky(ms) {
    const t = ms / 1000;
    px += (tx - px) * .06; py += (ty - py) * .06;
    const sy = window.scrollY || 0;
    g.clearRect(0, 0, W, H);
    for (const s of stars) {
      const a = s.a * (reduce ? .8 : .55 + .45 * Math.sin(t * s.tw + s.ph)) * pal.amp;
      const x = s.x * W + px * s.d;
      let y = (s.y * H + py * s.d - sy * .05 * s.d) % H;
      if (y < 0) y += H;
      g.fillStyle = `rgba(${pal.star[s.c]},${a.toFixed(3)})`;
      if (s.big) {
        g.beginPath(); g.arc(x, y, s.r, 0, TAU); g.fill();
        g.fillRect(x - s.r * 3.2, y - .3, s.r * 6.4, .6);
        g.fillRect(x - .3, y - s.r * 3.2, .6, s.r * 6.4);
      } else g.fillRect(x - s.r, y - s.r, s.r * 2, s.r * 2);
    }
    const big = Math.min(W * .5, 330);
    constellation(BAC_DAU, W - big - Math.max(18, W * .06), Math.max(70, H * .1), big, t, .45);
    const small = Math.min(W * .34, 210);
    constellation(NAM_DAU, Math.max(14, W * .05), H - small - Math.max(40, H * .08), small, t + 2, .3);
    if (reduce) return;
    if (!shoot && ms > nextShoot) {
      const r = Math.random;
      shoot = { x: W * (.15 + r() * .7), y: H * r() * .35, vx: (r() > .5 ? 1 : -1) * (260 + r() * 220), vy: 150 + r() * 120, t0: ms, life: 900 + r() * 400 };
      nextShoot = ms + 7000 + r() * 9000;
    }
    if (shoot) {
      const k = (ms - shoot.t0) / shoot.life;
      if (k >= 1) shoot = null;
      else {
        const hx = shoot.x + shoot.vx * k, hy = shoot.y + shoot.vy * k;
        const len = 90 * Math.sin(Math.PI * k) + 20;
        const m = Math.hypot(shoot.vx, shoot.vy), ux = shoot.vx / m, uy = shoot.vy / m;
        const gr = g.createLinearGradient(hx, hy, hx - ux * len, hy - uy * len);
        gr.addColorStop(0, `rgba(${pal.shoot},${(.95 * Math.sin(Math.PI * k)).toFixed(3)})`);
        gr.addColorStop(1, `rgba(${pal.shoot},0)`);
        g.strokeStyle = gr; g.lineWidth = 1.6; g.lineCap = "round";
        g.beginPath(); g.moveTo(hx, hy); g.lineTo(hx - ux * len, hy - uy * len); g.stroke();
      }
    }
  }

  // ---------- Lớp trên: gợn nước và bụi vàng ----------
  let parts = [], rings = [], topOn = false, lastTop = 0;
  function sparks(x, y, n, power) {
    if (reduce) return;
    n = Math.min(n, 140);
    for (let i = 0; i < n; i++) {
      const ang = Math.random() * TAU, sp = (30 + Math.random() * 150) * power;
      parts.push({ x, y, vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp - 20 * power, life: 0, max: .6 + Math.random() * .9,
        r: .8 + Math.random() * 1.8, c: (Math.random() * 3) | 0, star: Math.random() > .6 });
    }
    if (parts.length > 420) parts.splice(0, parts.length - 420);
    kickTop();
  }
  function ring(x, y, size) {
    if (reduce) return;
    rings.push({ x, y, life: 0, max: .7, size });
    kickTop();
  }
  function kickTop() { if (!topOn) { topOn = true; lastTop = performance.now(); requestAnimationFrame(drawTop); } }
  function drawTop(ms) {
    const dt = Math.min(.05, (ms - lastTop) / 1000); lastTop = ms;
    tg.clearRect(0, 0, W, H);
    tg.globalCompositeOperation = pal.blend;
    rings = rings.filter((r) => (r.life += dt) < r.max);
    for (const r of rings) {
      const k = r.life / r.max, e = 1 - Math.pow(1 - k, 3);
      tg.strokeStyle = `rgba(${pal.ring},${(.55 * (1 - k)).toFixed(3)})`;
      tg.lineWidth = 1.4;
      tg.beginPath(); tg.arc(r.x, r.y, 6 + r.size * e, 0, TAU); tg.stroke();
      tg.strokeStyle = `rgba(${pal.ring},${(.25 * (1 - k)).toFixed(3)})`;
      tg.beginPath(); tg.arc(r.x, r.y, 3 + r.size * .55 * e, 0, TAU); tg.stroke();
    }
    parts = parts.filter((p) => (p.life += dt) < p.max);
    for (const p of parts) {
      p.vx *= .955; p.vy = p.vy * .955 + 26 * dt;
      p.x += p.vx * dt; p.y += p.vy * dt;
      const k = p.life / p.max, a = (1 - k) * (.6 + .4 * Math.sin(p.life * 22 + p.r));
      tg.fillStyle = `rgba(${pal.spark[p.c]},${Math.max(0, a).toFixed(3)})`;
      const r = p.r * (1 - k * .5);
      if (p.star) { tg.fillRect(p.x - r * 2.6, p.y - .45, r * 5.2, .9); tg.fillRect(p.x - .45, p.y - r * 2.6, .9, r * 5.2); }
      tg.beginPath(); tg.arc(p.x, p.y, r, 0, TAU); tg.fill();
    }
    tg.globalCompositeOperation = "source-over";
    if (parts.length || rings.length) requestAnimationFrame(drawTop);
    else { topOn = false; tg.clearRect(0, 0, W, H); }
  }

  let flareT = 0;
  function flare() {
    document.body.classList.add("fx-flare");
    clearTimeout(flareT);
    flareT = setTimeout(() => document.body.classList.remove("fx-flare"), 1300);
  }
  // Các trang gọi: burst(phần tử, số hạt) khi mở khoá hoặc gieo quẻ; refresh() sau khi vẽ lại nội dung.
  window.khkFx = {
    burst(el, n) {
      if (reduce || !el || !el.getBoundingClientRect) return;
      const r = el.getBoundingClientRect();
      const x = r.left + r.width / 2, y = r.top + r.height / 2;
      sparks(x, y, n || 60, 1.5); ring(x, y, 120); ring(x, y, 70); flare();
    },
    refresh() {},
  };

  // ---------- Chạm: gợn nước ở mọi chỗ, thêm bụi vàng trên thứ bấm được ----------
  const HOT = "button, a, label, summary, .gl-t, .emblem, .cung[data-chi]";
  document.addEventListener("click", (e) => {
    const t = e.target instanceof Element ? e.target : null;
    const m = t && t.closest(".emblem");
    if (m && !m.classList.contains("sm") && !reduce) {
      m.classList.remove("boost"); void m.offsetWidth; m.classList.add("boost");
    }
    if (reduce || !t) return;
    let x = e.clientX, y = e.clientY;
    const hot = t.closest(HOT);
    if (!e.detail && hot) { const r = hot.getBoundingClientRect(); x = r.left + r.width / 2; y = r.top + r.height / 2; } // bấm bằng bàn phím
    if (m && !m.classList.contains("sm")) { sparks(x, y, 46, 1.25); ring(x, y, 110); return; }
    ring(x, y, hot ? 44 : 26);
    if (hot) sparks(x, y, 7, .5);
  }, true);

  // ---------- Ánh sáng theo con trỏ, nghiêng ô ----------
  const SPOT = ".tile, .tuvi .cung, .qimen .cung, .card, .pillars, .hn-card";
  let spotEl = null, tiltEl = null, raf = 0, last = null;
  function clearSpot() { if (spotEl) { spotEl.style.removeProperty("--mx"); spotEl.style.removeProperty("--my"); spotEl = null; } }
  function clearTilt() { if (tiltEl) { for (const k of ["--rx", "--ry", "--sc"]) tiltEl.style.removeProperty(k); tiltEl = null; } }
  function track() {
    raf = 0;
    const e = last; if (!e) return;
    const t = e.target instanceof Element ? e.target : null;
    tx = (e.clientX - W / 2) * -.018; ty = (e.clientY - H / 2) * -.018;
    const s = t && t.closest(SPOT);
    if (s !== spotEl) clearSpot();
    if (s) {
      const r = s.getBoundingClientRect();
      s.style.setProperty("--mx", `${(e.clientX - r.left).toFixed(0)}px`);
      s.style.setProperty("--my", `${(e.clientY - r.top).toFixed(0)}px`);
      spotEl = s;
    }
    const tile = t && t.closest(".tile");
    if (tile !== tiltEl) clearTilt();
    if (tile) {
      const r = tile.getBoundingClientRect();
      const dx = (e.clientX - r.left) / r.width - .5, dy = (e.clientY - r.top) / r.height - .5;
      tile.style.setProperty("--ry", `${(dx * 7).toFixed(2)}deg`);
      tile.style.setProperty("--rx", `${(-dy * 9).toFixed(2)}deg`);
      if (e.type === "pointerdown") tile.style.setProperty("--sc", ".985");
      tiltEl = tile;
    }
    if (e.pointerType === "mouse") {
      for (const em of document.querySelectorAll(".emblem:not(.sm)")) {
        const r = em.getBoundingClientRect();
        if (!r.width) continue;
        const dx = Math.max(-1, Math.min(1, (e.clientX - r.left - r.width / 2) / 320));
        const dy = Math.max(-1, Math.min(1, (e.clientY - r.top - r.height / 2) / 320));
        em.style.setProperty("--ry", `${(dx * 16).toFixed(1)}deg`);
        em.style.setProperty("--rx", `${(-dy * 16).toFixed(1)}deg`);
      }
    }
  }
  function onPointer(e) { if (reduce) return; last = e; if (!raf) raf = requestAnimationFrame(track); }
  document.addEventListener("pointermove", onPointer, { passive: true });
  document.addEventListener("pointerdown", onPointer, { passive: true });
  const release = (e) => { clearTilt(); if (e.pointerType === "mouse" && e.type !== "pointerup") clearSpot(); };
  document.addEventListener("pointerup", release, { passive: true });
  document.addEventListener("pointercancel", release, { passive: true });
  root.addEventListener("pointerleave", release, { passive: true });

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
    if (!cell) { if (picked && t && !t.closest(".gl-pop, .tuvi-mode")) clearPick(); return; }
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

  let themeT = 0;
  new MutationObserver(() => {
    palette();
    root.classList.add("fx-theming");
    clearTimeout(themeT);
    themeT = setTimeout(() => root.classList.remove("fx-theming"), 650);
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
  let rsT = 0;
  window.addEventListener("resize", () => { clearTimeout(rsT); rsT = setTimeout(() => { resize(); start(); }, 120); });
  if (mq && mq.addEventListener) mq.addEventListener("change", () => { reduce = mq.matches; clearSpot(); clearTilt(); start(); });

  palette();
  resize();
  nextShoot = performance.now() + 2600;
  start();
})();
