/* Trời sao (bản D, từ bản A): Bắc Đẩu, Nam Đẩu, đứng yên, không đáp lại khi bấm (anh Quân, 22/12/2026);
   chạm cung trên lá số thì tam phương tứ chính nối như chòm sao. Chỉ vẽ lại khi đổi cỡ hoặc đổi giao diện. */
"use strict";
(() => {
  const QM = window.QM;
  const cv = document.getElementById("troi"), cx = cv && cv.getContext("2d");
  if (!QM || !cx) return;
  const { $ } = QM;
  let W = 0, H = 0, dpr = 1, stars = [], groups = [];

  const rnd = ((a) => () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; });
  // Hình dáng gần đúng của hai chòm: 7 sao Bắc Đẩu, 6 sao Nam Đẩu.
  const BAC = { p: [[0, .05], [.02, .23], [.22, .27], [.25, .12], [.42, .09], [.57, .04], [.74, .13]], l: [[0, 1], [1, 2], [2, 3], [3, 0], [3, 4], [4, 5], [5, 6]] };
  const NAM = { p: [[0, .16], [.13, .02], [.24, .17], [.4, .14], [.46, .27], [.33, .3]], l: [[1, 0], [0, 2], [2, 3], [3, 4], [4, 5], [5, 2]] };

  function layout() {
    dpr = Math.min(devicePixelRatio || 1, 2);
    W = innerWidth; H = innerHeight;
    cv.width = W * dpr; cv.height = H * dpr;
    cx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const r = rnd(1192), n = Math.min(420, Math.round(W * H / 3800));
    stars = Array.from({ length: n }, () => ({ x: r() * W, y: r() * H, s: r() ** 3 * 1.5 + .35, a: r() * .6 + .25 }));
    const S = Math.min(W, H) * (W > 900 ? .36 : .62);
    const place = (c, ox, oy, k) => ({ l: c.l, p: c.p.map(([x, y]) => [ox + x * S * k, oy + y * S * k]) });
    groups = [place(BAC, W * (W > 900 ? .66 : .37), H * (W > 900 ? .06 : .012), 1), place(NAM, W * (W > 900 ? .3 : .08), H * (W > 900 ? .7 : .58), .85)];
    draw();
  }

  function draw() {
    const darkMode = document.documentElement.dataset.mode === "dark";
    const base = darkMode ? "255,246,222" : "61,58,154";
    cx.clearRect(0, 0, W, H);
    cx.fillStyle = `rgb(${base})`;
    for (const s of stars) {
      cx.globalAlpha = s.a * (darkMode ? 1 : .55);
      cx.beginPath(); cx.arc(s.x, s.y, s.s, 0, 6.283); cx.fill();
    }
    cx.strokeStyle = darkMode ? "rgb(243,207,111)" : "rgb(125,82,0)";
    cx.lineWidth = 1;
    for (const g of groups) {
      cx.globalAlpha = darkMode ? .14 : .12;
      cx.beginPath();
      for (const [a, b] of g.l) { cx.moveTo(...g.p[a]); cx.lineTo(...g.p[b]); }
      cx.stroke();
      cx.globalAlpha = darkMode ? .7 : .55;
      for (const [x, y] of g.p) { cx.beginPath(); cx.arc(x, y, 1.8, 0, 6.283); cx.fill(); }
    }
    cx.globalAlpha = 1;
  }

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
      // điểm nối nằm ngay ngoài mép ô (ô đục, điểm nằm trong ô sẽ bị che)
      return [Math.min(Math.max(cxm, x0 - 5), x0 + r.width + 5), Math.min(Math.max(cym, y0 - 5), y0 + r.height + 5)];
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
