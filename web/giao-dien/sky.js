/* Trời sao (bản D, từ bản A): Bắc Đẩu, Nam Đẩu; chạm vào trời thì chòm gần nhất sáng lên rồi tắt;
   chạm cung trên lá số thì tam phương tứ chính nối như chòm sao.
   Chỉ chạy khung hình khi đang có hiệu ứng, xong là dừng (không vòng lặp vô hạn). */
"use strict";
(() => {
  const QM = window.QM;
  const cv = document.getElementById("troi"), cx = cv && cv.getContext("2d");
  if (!QM || !cx) return;
  const { $ } = QM;
  let W = 0, H = 0, dpr = 1, stars = [], groups = [], fx = [], raf = 0;

  const rnd = ((a) => () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; });
  // Hình dáng gần đúng của hai chòm: 7 sao Bắc Đẩu, 6 sao Nam Đẩu.
  const BAC = { ten: "Bắc Đẩu", p: [[0, .05], [.02, .23], [.22, .27], [.25, .12], [.42, .09], [.57, .04], [.74, .13]], l: [[0, 1], [1, 2], [2, 3], [3, 0], [3, 4], [4, 5], [5, 6]] };
  const NAM = { ten: "Nam Đẩu", p: [[0, .16], [.13, .02], [.24, .17], [.4, .14], [.46, .27], [.33, .3]], l: [[1, 0], [0, 2], [2, 3], [3, 4], [4, 5], [5, 2]] };

  function layout() {
    dpr = Math.min(devicePixelRatio || 1, 2);
    W = innerWidth; H = innerHeight;
    cv.width = W * dpr; cv.height = H * dpr;
    cx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const r = rnd(1192), n = Math.min(420, Math.round(W * H / 3800));
    stars = Array.from({ length: n }, () => ({ x: r() * W, y: r() * H, s: r() ** 3 * 1.5 + .35, a: r() * .6 + .25, t: r() }));
    const S = Math.min(W, H) * (W > 900 ? .36 : .62);
    const place = (c, ox, oy, k) => ({ ten: c.ten, l: c.l, p: c.p.map(([x, y]) => [ox + x * S * k, oy + y * S * k]), lit: 0 });
    groups = [place(BAC, W * (W > 900 ? .66 : .37), H * (W > 900 ? .06 : .012), 1), place(NAM, W * (W > 900 ? .3 : .08), H * (W > 900 ? .7 : .58), .85)];
    draw();
  }

  function draw() {
    const darkMode = document.documentElement.dataset.mode === "dark";
    const base = darkMode ? "255,246,222" : "61,58,154";
    cx.clearRect(0, 0, W, H);
    for (const s of stars) {
      cx.globalAlpha = s.a * (darkMode ? 1 : .55) + (s.glow || 0);
      cx.fillStyle = `rgb(${base})`;
      cx.beginPath(); cx.arc(s.x, s.y, s.s + (s.glow || 0) * 2, 0, 6.283); cx.fill();
    }
    for (const g of groups) {
      const k = g.lit;
      cx.globalAlpha = (darkMode ? .14 : .12) + k * .75;
      cx.strokeStyle = darkMode ? "rgb(243,207,111)" : "rgb(125,82,0)";
      cx.lineWidth = 1 + k * .6;
      cx.beginPath();
      const prog = g.prog == null ? 1 : g.prog;
      g.l.forEach(([a, b], i) => {
        const f = Math.max(0, Math.min(1, prog * g.l.length - i));
        if (!f) return;
        const [x1, y1] = g.p[a], [x2, y2] = g.p[b];
        cx.moveTo(x1, y1); cx.lineTo(x1 + (x2 - x1) * f, y1 + (y2 - y1) * f);
      });
      cx.stroke();
      for (const [x, y] of g.p) {
        cx.globalAlpha = (darkMode ? .7 : .55) + k * .3;
        cx.fillStyle = `rgb(${base})`;
        cx.beginPath(); cx.arc(x, y, 1.8 + k * 1.6, 0, 6.283); cx.fill();
        if (k > .05) { cx.globalAlpha = k * .35; cx.beginPath(); cx.arc(x, y, 6 + k * 5, 0, 6.283); cx.fill(); }
      }
      if (k > .05) {
        cx.globalAlpha = k * .9;
        cx.font = "500 13px system-ui, sans-serif";
        cx.fillStyle = darkMode ? "rgb(243,207,111)" : "rgb(125,82,0)";
        const [lx, ly] = g.p[g.p.length - 1];
        // sát mép phải (điện thoại) thì ghi tên dưới sao cuối, canh phải, khỏi lấn nút cài đặt
        const tw = cx.measureText(g.ten).width;
        if (lx + 10 + tw > W - 64) cx.fillText(g.ten, lx - tw, ly + 22);
        else cx.fillText(g.ten, lx + 10, ly + 4);
      }
    }
    for (const r of fx) {
      if (r.kind !== "ring") continue;
      cx.globalAlpha = (1 - r.t) * .6;
      cx.strokeStyle = darkMode ? "rgb(243,207,111)" : "rgb(91,63,176)";
      cx.lineWidth = 1.2;
      cx.beginPath(); cx.arc(r.x, r.y, 8 + r.t * 70, 0, 6.283); cx.stroke();
    }
    cx.globalAlpha = 1;
  }

  function tick(now) {
    let busy = false;
    for (const f of fx) {
      f.t = Math.min(1, (now - f.t0) / f.dur);
      if (f.kind === "lit") {
        const t = f.t, g = f.g;
        g.prog = Math.min(1, t / .45);
        g.lit = t < .55 ? Math.min(1, t / .2) : Math.max(0, 1 - (t - .55) / .45);
      }
      if (f.t < 1) busy = true;
    }
    for (const s of stars) if (s.glow) { s.glow *= .9; if (s.glow < .01) s.glow = 0; else busy = true; }
    fx = fx.filter((f) => f.t < 1);
    for (const g of groups) if (!fx.some((f) => f.g === g)) { g.lit = 0; g.prog = null; }
    draw();
    raf = busy ? requestAnimationFrame(tick) : 0;
  }
  const kick = () => { if (!raf) raf = requestAnimationFrame(tick); };

  document.addEventListener("pointerdown", (e) => {
    if (QM.reduce.matches || e.target.closest("input,textarea,[popover]")) return;
    const now = performance.now();
    fx.push({ kind: "ring", x: e.clientX, y: e.clientY, t0: now, dur: 700, t: 0 });
    for (const s of stars) { const d = Math.hypot(s.x - e.clientX, s.y - e.clientY); if (d < 130) s.glow = .6 * (1 - d / 130); }
    // chạm vào nền trời (không phải vào thẻ, nút) thì chòm sao gần nhất sáng lên
    if (!e.target.closest("button,a,input,select,details,label,.laso,.dock,.lg,.wg,.ngay,.chip,.dial,[role=group]")) {
      const g = groups.map((g) => [g, Math.min(...g.p.map(([x, y]) => Math.hypot(x - e.clientX, y - e.clientY)))]).sort((a, b) => a[1] - b[1])[0][0];
      fx = fx.filter((f) => f.g !== g);
      fx.push({ kind: "lit", g, t0: now, dur: 2600, t: 0 });
    }
    kick();
  }, { passive: true });

  // Lá số: vẽ tam phương tứ chính như nối sao, đi qua thiên bàn ở giữa
  const NS = "http://www.w3.org/2000/svg";
  let lastCung = null;
  function lines(d) {
    lastCung = d;
    const svg = $(".ls-lines", d.grid);
    if (!svg || d.grid.offsetParent === null) return;
    const gr = d.grid.getBoundingClientRect(), cxm = gr.width / 2, cym = gr.height / 2;
    const pt = (b) => {
      const r = $(`.cung[data-b="${b}"]`, d.grid).getBoundingClientRect();
      const x0 = r.left - gr.left, y0 = r.top - gr.top;
      return [Math.min(Math.max(cxm, x0 + 10), x0 + r.width - 10), Math.min(Math.max(cym, y0 + 10), y0 + r.height - 10)];
    };
    const [doi, h1, h2] = d.partners;
    const P = { s: pt(d.b), d: pt(doi), a: pt(h1), c: pt(h2) };
    svg.replaceChildren();
    svg.setAttribute("viewBox", `0 0 ${gr.width} ${gr.height}`);
    const L = (p, q, cls, delay) => {
      const l = document.createElementNS(NS, "line");
      l.setAttribute("x1", p[0]); l.setAttribute("y1", p[1]); l.setAttribute("x2", q[0]); l.setAttribute("y2", q[1]);
      if (cls) l.setAttribute("class", cls);
      l.style.setProperty("--len", Math.hypot(q[0] - p[0], q[1] - p[1]).toFixed(1));
      l.style.animationDelay = delay + "ms";
      svg.append(l);
    };
    L(P.s, P.a, "", 0); L(P.a, P.c, "", 160); L(P.c, P.s, "", 320); L(P.s, P.d, "doi", 80);
    for (const [k, p] of Object.entries(P)) {
      const c = document.createElementNS(NS, "circle");
      c.setAttribute("cx", p[0]); c.setAttribute("cy", p[1]); c.setAttribute("r", k === "s" ? 4.5 : 3.2);
      c.style.animationDelay = ({ s: 0, a: 200, c: 380, d: 120 })[k] + "ms";
      svg.append(c);
    }
  }
  document.addEventListener("qm:cung", (e) => lines(e.detail));
  document.addEventListener("qm:screen", (e) => { if (e.detail === "la-so" && lastCung) requestAnimationFrame(() => lines(lastCung)); });
  document.addEventListener("qm:fs", () => lastCung && requestAnimationFrame(() => lines(lastCung)));

  document.addEventListener("qm:theme", draw);
  let rt;
  addEventListener("resize", () => { clearTimeout(rt); rt = setTimeout(() => { layout(); if (lastCung) lines(lastCung); }, 120); });
  layout();
  const sel = $(".laso .cung.is-sel");
  // Lá số dựng sẵn ở máy chủ: cung đang chọn ghi cung đối và hai cung hợp trong data-doi, data-hop ("a,b").
  if (sel && sel.dataset.doi) lines({ b: sel.dataset.b, partners: [sel.dataset.doi, ...String(sel.dataset.hop || "").split(",")], grid: $(".laso") });
})();
