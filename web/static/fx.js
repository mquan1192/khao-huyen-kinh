/* Hiệu ứng huyền bí dùng chung cho trang KHK và thẻ Hôm nay:
   - bụi sao trôi, sao băng, vệt lấp lánh theo con trỏ, nổ sao khi bấm (canvas trong .sky);
   - ánh đèn theo con trỏ trên thẻ kính (--mx, --my) và nghiêng 3D nhẹ (--rx, --ry);
   - vòng sóng khi bấm nút.
   Tắt hết khi người dùng bật "giảm chuyển động"; dừng vẽ khi tab bị ẩn. Không dùng thư viện ngoài. */
(function () {
  "use strict";

  const reduce = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
  const finePointer = window.matchMedia && matchMedia("(hover: hover) and (pointer: fine)").matches;
  const SPOT = ".card, .hn-card, .fx-spot";
  const TILT = ".pillar, .hn-pillar, .hn-gong, .dayun .step";

  /* ---------- Ánh đèn theo con trỏ trên thẻ kính ---------- */
  function markSpots(root) {
    (root || document).querySelectorAll(".tuvi .cung, .qimen .cung, .pillar, .dayun .step, .hn-pillar, .hn-gong, .tile")
      .forEach((el) => el.classList.add("fx-spot"));
    if (finePointer && !reduce) (root || document).querySelectorAll(TILT).forEach((el) => el.classList.add("tilt"));
  }

  let raf = 0;
  let lastEvt = null;
  function onMove(e) {
    lastEvt = e;
    if (raf) return;
    raf = requestAnimationFrame(() => {
      raf = 0;
      const ev = lastEvt;
      const root = document.documentElement;
      root.style.setProperty("--px", ev.clientX + "px");
      root.style.setProperty("--py", ev.clientY + "px");
      const card = ev.target.closest && ev.target.closest(SPOT);
      if (card) {
        const r = card.getBoundingClientRect();
        card.style.setProperty("--mx", (ev.clientX - r.left) + "px");
        card.style.setProperty("--my", (ev.clientY - r.top) + "px");
      }
      // Ô nhỏ có lớp .fx-spot nằm trong thẻ lớn: cập nhật cả ô đó.
      const cell = ev.target.closest && ev.target.closest(".fx-spot");
      if (cell && cell !== card) {
        const r = cell.getBoundingClientRect();
        cell.style.setProperty("--mx", (ev.clientX - r.left) + "px");
        cell.style.setProperty("--my", (ev.clientY - r.top) + "px");
      }
      const t = ev.target.closest && ev.target.closest(".tilt");
      if (t) {
        const r = t.getBoundingClientRect();
        const x = (ev.clientX - r.left) / r.width - 0.5;
        const y = (ev.clientY - r.top) / r.height - 0.5;
        t.style.setProperty("--rx", (-y * 10).toFixed(2) + "deg");
        t.style.setProperty("--ry", (x * 12).toFixed(2) + "deg");
      }
    });
  }
  function onLeave(e) {
    const t = e.target.closest && e.target.closest(".tilt");
    if (t && !t.contains(e.relatedTarget)) { t.style.setProperty("--rx", "0deg"); t.style.setProperty("--ry", "0deg"); }
  }

  /* ---------- Vòng sóng khi bấm nút ---------- */
  function onDown(e) {
    const b = e.target.closest && e.target.closest("button, nav#nav a, .hn-foot a");
    if (!b || reduce) return;
    const r = b.getBoundingClientRect();
    const s = document.createElement("span");
    s.className = "ripple";
    s.style.left = (e.clientX - r.left) + "px";
    s.style.top = (e.clientY - r.top) + "px";
    if (getComputedStyle(b).position === "static") b.style.position = "relative";
    b.style.overflow = "hidden";
    b.append(s);
    setTimeout(() => s.remove(), 750);
  }

  /* ---------- Canvas: bụi sao, sao băng, lấp lánh ---------- */
  const sky = document.querySelector(".sky");
  let ctx = null, cv = null, top = null, tctx = null, W = 0, H = 0, dpr = 1, running = false;
  let motes = [], sparks = [], meteors = [], nextMeteor = 0, palette = null;

  function readPalette() {
    const cs = getComputedStyle(document.documentElement);
    const dark = document.documentElement.dataset.theme !== "light";
    palette = {
      dark,
      cols: [cs.getPropertyValue("--gold").trim() || "#e8c672", cs.getPropertyValue("--violet").trim() || "#a596ff",
        cs.getPropertyValue("--star").trim() || "#fff7e0", cs.getPropertyValue("--jade").trim() || "#72d6b6"],
      alpha: dark ? 1 : 0.7,
    };
  }

  function resize() {
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    W = window.innerWidth; H = window.innerHeight;
    for (const [c, x] of [[cv, ctx], [top, tctx]]) {
      c.width = Math.round(W * dpr); c.height = Math.round(H * dpr);
      x.setTransform(dpr, 0, 0, dpr, 0, 0);
    }
    const n = Math.round(Math.min(130, Math.max(45, (W * H) / 9000)));
    while (motes.length < n) motes.push(newMote(true));
    motes.length = n;
  }

  function rand(a, b) { return a + Math.random() * (b - a); }
  function newMote(anyY) {
    return { x: rand(0, W), y: anyY ? rand(0, H) : H + 10, r: rand(0.7, 2.6), vy: rand(-0.12, -0.35), vx: rand(-0.08, 0.08),
      ph: rand(0, Math.PI * 2), sp: rand(0.008, 0.03), c: Math.floor(rand(0, 4)) };
  }
  function spark(x, y, power) {
    const a = rand(0, Math.PI * 2), v = rand(0.4, 2.2) * power;
    sparks.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v - 0.3, life: 1, decay: rand(0.012, 0.03), r: rand(0.8, 2.4), c: Math.floor(rand(0, 4)) });
    if (sparks.length > 260) sparks.splice(0, sparks.length - 260);
  }

  function star4(x, y, r, col, a, c) {
    // Sao 4 cánh lấp lánh
    c = c || ctx;
    c.globalAlpha = a;
    c.fillStyle = col;
    c.beginPath();
    c.moveTo(x, y - r * 3); c.quadraticCurveTo(x, y, x + r * 3, y); c.quadraticCurveTo(x, y, x, y + r * 3);
    c.quadraticCurveTo(x, y, x - r * 3, y); c.quadraticCurveTo(x, y, x, y - r * 3); c.fill();
  }

  function frame(ts) {
    if (!running) return;
    ctx.clearRect(0, 0, W, H);
    tctx.clearRect(0, 0, W, H);
    ctx.globalCompositeOperation = palette.dark ? "lighter" : "source-over";
    tctx.globalCompositeOperation = ctx.globalCompositeOperation;
    const cols = palette.cols;

    for (const m of motes) {
      m.x += m.vx; m.y += m.vy; m.ph += m.sp;
      if (m.y < -10) Object.assign(m, newMote(false));
      const tw = 0.35 + 0.65 * Math.abs(Math.sin(m.ph));
      const a = tw * 0.85 * palette.alpha;
      if (m.r > 1.5 && tw > 0.7) star4(m.x, m.y, m.r * 0.9, cols[m.c], a);
      else {
        ctx.globalAlpha = a; ctx.fillStyle = cols[m.c];
        ctx.beginPath(); ctx.arc(m.x, m.y, m.r, 0, Math.PI * 2); ctx.fill();
      }
    }

    if (ts > nextMeteor) {
      meteors.push({ x: rand(W * 0.2, W * 1.1), y: rand(-40, H * 0.35), v: rand(7, 12), life: 1 });
      nextMeteor = ts + rand(4500, 11000);
    }
    for (let i = meteors.length - 1; i >= 0; i--) {
      const s = meteors[i];
      s.x -= s.v; s.y += s.v * 0.42; s.life -= 0.014;
      if (s.life <= 0) { meteors.splice(i, 1); continue; }
      const g = ctx.createLinearGradient(s.x, s.y, s.x + 120, s.y - 50);
      g.addColorStop(0, cols[2]); g.addColorStop(1, "transparent");
      ctx.globalAlpha = s.life * palette.alpha; ctx.strokeStyle = g; ctx.lineWidth = 1.6;
      ctx.beginPath(); ctx.moveTo(s.x, s.y); ctx.lineTo(s.x + 120, s.y - 50); ctx.stroke();
      star4(s.x, s.y, 1.2, cols[2], s.life * palette.alpha);
    }

    for (let i = sparks.length - 1; i >= 0; i--) {
      const p = sparks[i];
      p.x += p.vx; p.y += p.vy; p.vy += 0.02; p.vx *= 0.985; p.life -= p.decay;
      if (p.life <= 0) { sparks.splice(i, 1); continue; }
      if (p.r > 1.6) star4(p.x, p.y, p.r * 0.8 * p.life, cols[p.c], p.life * palette.alpha, tctx);
      else { tctx.globalAlpha = p.life * palette.alpha; tctx.fillStyle = cols[p.c]; tctx.beginPath(); tctx.arc(p.x, p.y, p.r, 0, Math.PI * 2); tctx.fill(); }
    }
    ctx.globalAlpha = 1; tctx.globalAlpha = 1;
    requestAnimationFrame(frame);
  }

  function start() { if (!running && ctx) { running = true; requestAnimationFrame(frame); } }
  function stop() { running = false; }

  function setupCanvas() {
    if (!sky || reduce) return;
    cv = document.createElement("canvas");
    cv.className = "fx";
    cv.setAttribute("aria-hidden", "true");
    sky.append(cv);
    ctx = cv.getContext("2d");
    // Lớp trên cùng chỉ cho tia lấp lánh theo tay và nổ sao, không chặn bấm.
    top = document.createElement("canvas");
    top.className = "fx-top";
    top.setAttribute("aria-hidden", "true");
    document.body.append(top);
    tctx = top.getContext("2d");
    if (!ctx || !tctx) { ctx = null; return; }
    readPalette(); resize();
    window.addEventListener("resize", resize);
    document.addEventListener("visibilitychange", () => (document.hidden ? stop() : start()));
    new MutationObserver(readPalette).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    let lastTrail = 0;
    window.addEventListener("pointermove", (e) => {
      const now = performance.now();
      if (now - lastTrail < 28) return;
      lastTrail = now;
      spark(e.clientX, e.clientY, 0.5);
    }, { passive: true });
    window.addEventListener("pointerdown", (e) => { for (let i = 0; i < 22; i++) spark(e.clientX, e.clientY, 1.6); }, { passive: true });
    start();
  }

  /* API nhỏ cho trang: nổ sao tại một phần tử (vd lúc gieo quẻ) */
  window.khkFx = {
    burst(el, n) {
      if (!ctx || !el) return;
      const r = el.getBoundingClientRect();
      for (let i = 0; i < (n || 60); i++) spark(r.left + rand(0, r.width), r.top + rand(0, r.height), 2.2);
    },
    refresh: markSpots,
  };

  /* ---------- Huy hiệu bát quái: chạm thì âm dương xoay nhanh một nhịp và tóe sao ---------- */
  document.addEventListener("click", (e) => {
    const m = e.target.closest && e.target.closest(".emblem");
    if (!m || reduce) return;
    m.classList.remove("boost"); void m.offsetWidth; m.classList.add("boost");
    window.khkFx.burst(m, 36);
  });

  /* ---------- Kết quả mới tính xong: các thẻ hiện dần từng lớp (chỉ lần đầu, không lặp khi đổi tháng, đổi tab) ---------- */
  const res = document.getElementById("result");
  if (res && !reduce) {
    new MutationObserver((list) => {
      const fresh = list.some((m) => [...m.removedNodes].some((n) => n.classList && n.classList.contains("loading")));
      if (!fresh) return;
      res.classList.remove("fresh"); void res.offsetWidth; res.classList.add("fresh");
      clearTimeout(res.fxT); res.fxT = setTimeout(() => res.classList.remove("fresh"), 1400);
    }).observe(res, { childList: true });
  }

  document.addEventListener("pointermove", onMove, { passive: true });
  document.addEventListener("pointerout", onLeave, { passive: true });
  document.addEventListener("pointerdown", onDown, { passive: true });
  // Kết quả được vẽ lại sau mỗi lần tính: tự gắn hiệu ứng cho ô mới.
  new MutationObserver((list) => {
    for (const m of list) for (const n of m.addedNodes) if (n.nodeType === 1) markSpots(n.parentElement || document);
  }).observe(document.body, { childList: true, subtree: true });
  markSpots();
  setupCanvas();
})();
