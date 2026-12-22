/* Kinh luân (anh Quân chọn 22/12/2026): hai cột trống nét vàng mờ có câu oṃ ma ṇi pa dme hūṃ chữ Tất Đàn, sau nội
   dung, chỉ ở Trang chủ (anh đổi 23/12/2026). Quay thuận chiều kim đồng hồ nhìn từ trên, 96 đến 124 giây một vòng, 20 hình mỗi giây; góc quay lấy
   theo giờ máy nên chuyển trang không giật. Dừng khi trang ẩn; đứng yên khi người dùng chọn giảm chuyển động. */
"use strict";
(() => {
  // Đường nét rút từ phông Noto Sans Siddham (OFL 1.1, xem NOTICE): [khung bao, đường vẽ], trục y hướng xuống.
  const CHU = [
    [[10,-995,771,-6], "M526 -6Q423 -6 329 -72Q235 -139 173 -281Q153 -328 132 -360Q111 -393 82 -418Q54 -443 10 -468L23 -499Q79 -473 120 -448Q161 -424 192 -396Q222 -367 246 -328Q271 -288 294 -232Q314 -182 332 -152Q350 -123 370 -108Q389 -93 414 -88Q438 -84 472 -84Q542 -84 584 -121Q626 -158 626 -216Q626 -263 601 -288Q576 -312 541 -312Q513 -312 493 -301Q473 -290 453 -269L363 -332L573 -553Q534 -554 504 -564Q473 -574 447 -584Q421 -594 399 -594Q350 -594 350 -549Q350 -533 360 -518Q370 -504 384 -493L371 -472Q305 -492 278 -522Q250 -553 250 -594Q250 -635 272 -658Q295 -680 336 -680Q366 -680 393 -670Q420 -661 452 -651Q485 -641 530 -641Q565 -641 607 -652Q649 -664 681 -683L771 -620L536 -372Q582 -358 624 -328Q667 -297 694 -257Q722 -217 722 -173Q722 -124 698 -86Q673 -49 629 -28Q585 -6 526 -6ZM469 -859 378 -921 472 -995 562 -932ZM500 -746Q445 -746 396 -773Q346 -800 296 -852L322 -875Q360 -842 389 -828Q418 -814 448 -814Q487 -814 526 -836Q565 -858 602 -895L692 -832Q649 -793 601 -770Q553 -746 500 -746Z"], // oṃ
    [[33,-683,631,65], "M608 65Q559 31 530 0Q502 -30 490 -64Q479 -99 479 -145V-171Q432 -203 379 -227Q326 -251 273 -263Q249 -247 220 -238Q191 -228 160 -228Q131 -228 102 -246Q72 -263 52 -286Q33 -310 33 -329Q33 -346 53 -354Q73 -361 117 -361Q160 -361 206 -351Q236 -368 252 -390Q267 -412 267 -434Q267 -456 250 -474Q234 -492 210 -508Q186 -525 162 -542Q137 -558 120 -578Q104 -597 104 -621Q104 -643 118 -657Q132 -671 156 -671Q181 -671 202 -663Q224 -655 254 -655Q301 -655 337 -683L427 -620Q418 -605 398 -590Q379 -574 358 -558Q337 -542 322 -526Q307 -511 307 -496Q307 -481 320 -464Q332 -446 344 -426Q357 -406 357 -382Q357 -348 327 -310Q368 -292 406 -268Q445 -244 479 -217V-586Q479 -622 486 -642Q494 -663 510 -680L600 -617Q582 -597 576 -578Q569 -558 569 -526V-137Q569 -85 575 -53Q581 -21 594 0Q608 20 631 39Z"], // ma
    [[40,-778,1056,120], "M311 120Q221 33 160 -55Q100 -143 70 -243Q40 -343 40 -466Q40 -563 66 -632Q92 -702 136 -740Q179 -778 232 -778Q270 -778 308 -750Q346 -721 389 -653Q396 -643 396 -636Q396 -630 391 -626Q386 -622 379 -622Q371 -622 363 -630Q338 -654 318 -662Q297 -671 279 -671Q209 -671 170 -596Q130 -522 130 -397Q130 -267 180 -148Q229 -28 337 97ZM930 -171Q930 -119 958 -62Q987 -6 1056 62L1033 88Q937 7 888 -66Q840 -138 840 -221V-549Q840 -584 822 -603Q804 -622 775 -622Q720 -622 686 -572Q652 -521 652 -432V5L637 11L562 -42V-499Q562 -534 544 -553Q526 -572 497 -572Q442 -572 408 -522Q374 -471 374 -382V-45L359 -39L284 -92V-416Q284 -524 326 -584Q368 -645 447 -645Q478 -645 507 -632Q536 -619 570 -590Q575 -586 579 -583Q597 -637 634 -666Q671 -695 725 -695Q756 -695 785 -682Q814 -669 848 -640Q892 -603 911 -568Q930 -532 930 -496Z"], // ṇi
    [[10,-683,655,107], "M632 107Q583 73 554 43Q526 13 514 -27Q503 -67 503 -130V-193Q463 -183 425 -183Q348 -183 285 -216Q222 -248 184 -303Q147 -358 147 -425V-514Q90 -552 60 -576Q31 -600 20 -616Q10 -631 10 -643Q10 -657 22 -664Q43 -651 67 -642Q85 -671 120 -671Q141 -671 160 -663Q178 -655 203 -655Q241 -655 271 -683L361 -620Q346 -596 325 -579Q304 -562 284 -547Q264 -532 250 -516Q237 -501 237 -481V-362Q237 -306 264 -280Q291 -254 343 -254Q382 -254 423 -268Q464 -282 503 -312V-586Q503 -622 510 -642Q518 -663 534 -680L624 -617Q606 -597 600 -578Q593 -558 593 -526V-122Q593 -56 599 -18Q605 19 618 41Q632 63 655 81Z"], // pa
    [[20,-737,703,348], "M108 -737Q154 -737 186 -712Q217 -688 256 -644Q262 -638 262 -633Q262 -617 247 -617Q244 -617 239 -620Q214 -646 194 -658Q175 -669 157 -669Q136 -669 126 -656Q115 -643 115 -621Q115 -602 125 -583Q135 -564 154 -550L141 -529Q83 -549 52 -580Q20 -611 20 -655Q20 -693 42 -715Q65 -737 108 -737ZM479 -187Q468 -187 448 -195Q429 -203 414 -214Q399 -225 399 -234V-256Q399 -258 399 -259Q354 -287 306 -313Q257 -339 212 -359Q166 -379 130 -391V-417Q190 -441 244 -466Q299 -492 351 -521Q299 -555 272 -576Q246 -598 236 -612Q227 -627 227 -638Q227 -652 239 -659Q260 -646 284 -637Q302 -666 337 -666Q367 -666 393 -656Q419 -645 455 -645Q488 -645 520 -654Q553 -664 578 -683L668 -620Q638 -592 594 -560Q549 -528 497 -496Q445 -463 390 -433Q334 -403 283 -380Q317 -360 350 -339Q382 -318 407 -298Q425 -344 479 -383Q533 -422 613 -462L703 -400Q597 -346 543 -302Q489 -259 489 -203V-200Q489 -187 479 -187ZM679 348Q630 314 602 284Q573 255 562 223Q550 191 550 152V122Q507 93 458 70Q410 47 362 34Q307 65 242 65Q218 65 194 54Q170 43 150 26Q129 8 116 -11Q104 -30 104 -46Q104 -63 124 -70Q144 -78 188 -78Q223 -78 259 -72Q295 -65 330 -52Q368 -74 384 -118Q399 -161 399 -227V-234Q399 -247 409 -247Q421 -247 440 -239Q459 -231 474 -220Q489 -209 489 -200Q489 -142 470 -94Q452 -47 421 -13Q455 6 488 28Q521 50 550 75V-133Q550 -169 558 -190Q565 -210 581 -227L671 -164Q653 -144 646 -124Q640 -105 640 -73V160Q640 205 646 234Q652 263 666 283Q679 303 702 322Z"], // dme
    [[-72,-895,682,197], "M666 -86Q625 -111 593 -132Q561 -152 544 -176Q526 -200 526 -233Q526 -259 538 -275Q549 -291 549 -307Q549 -327 532 -341Q514 -355 482 -355Q427 -355 398 -309Q370 -263 370 -178V-129Q370 -116 360 -116Q349 -116 330 -124Q310 -132 295 -143Q280 -154 280 -163V-241Q214 -285 143 -322Q72 -359 20 -377V-403Q82 -428 138 -455Q193 -482 246 -514Q192 -550 164 -573Q137 -596 127 -611Q117 -626 117 -638Q117 -652 129 -659Q150 -646 174 -637Q192 -666 227 -666Q257 -666 283 -656Q309 -645 345 -645Q378 -645 410 -654Q443 -664 468 -683L558 -620Q527 -590 482 -555Q437 -520 384 -485Q331 -450 276 -418Q220 -387 168 -363Q199 -345 228 -326Q258 -306 283 -287Q292 -349 328 -386Q365 -422 422 -422Q457 -422 494 -408Q531 -395 563 -372Q595 -348 615 -318Q635 -288 635 -256Q635 -231 625 -215Q615 -199 615 -180Q615 -163 630 -148Q645 -134 682 -112ZM370 -129V-115Q408 -98 444 -70Q481 -41 499 -5Q554 -1 594 26Q635 52 658 96Q681 141 681 197L572 155Q572 109 556 80Q540 50 514 40Q514 45 514 50Q514 98 474 132Q434 166 358 166Q287 166 220 134Q152 102 81 42Q10 -19 -72 -104L-50 -127Q36 -52 100 -6Q164 39 216 60Q267 80 315 80Q369 80 396 58Q422 37 422 2Q422 -30 404 -46Q386 -62 362 -62Q338 -62 322 -47Q307 -32 307 -12Q307 -1 313 10L300 26Q260 10 238 -11Q217 -32 217 -62Q217 -88 234 -108Q250 -127 280 -132V-163Q280 -176 290 -176Q302 -176 321 -168Q340 -160 355 -149Q370 -138 370 -129ZM344 -759 253 -821 347 -895 437 -832Z"], // hūṃ
  ];
  const T = Math.PI * 2, N = 12; // hai lượt sáu chữ quanh trống
  const giam = matchMedia("(prefers-reduced-motion:reduce)");
  const cot = Array.from(document.querySelectorAll("canvas.kinh-luan"), (c, i) => ({ c, x: c.getContext("2d"), lech: i * .4, W: 0, H: 0 })).filter((o) => o.x);
  if (!cot.length) return;
  const P = CHU.map(([b, p]) => [b, new Path2D(p)]);
  let mau = "", dau = [], co = 0, dpr = 1;
  const pha = (a) => mau.replace("rgb(", "rgba(").replace(")", `,${a})`);

  // Chữ vẽ sẵn ra ảnh, mỗi khung hình chỉ co ngang theo góc quay.
  function nap() {
    dpr = Math.min(2, devicePixelRatio || 1);
    mau = getComputedStyle(cot[0].c).color;
    for (const o of cot) { o.W = o.c.clientWidth; o.H = o.c.clientHeight; o.c.width = o.W * dpr; o.c.height = o.H * dpr; }
    co = Math.max(...cot.map((o) => o.W)) * .215;
    dau = P.map(([b, p]) => {
      const c = document.createElement("canvas"), k = co / 1000 * 1.18, m = 3;
      c.width = Math.ceil(((b[2] - b[0]) * k + 2 * m) * dpr); c.height = Math.ceil(((b[3] - b[1]) * k + 2 * m) * dpr);
      const x = c.getContext("2d"); x.scale(dpr, dpr); x.translate(m, m); x.scale(k, k); x.translate(-b[0], -b[1]); x.fillStyle = mau; x.fill(p);
      return c;
    });
  }
  // vành: cung elip, mép mờ dần về hai bên
  function vanh(x, R, y, k, a, day) { x.globalAlpha = a; x.lineWidth = day; x.beginPath(); for (let i = 0; i <= 28; i++) { const t = -Math.PI / 2 + Math.PI * i / 28; x.lineTo(R * Math.sin(t), y + k * Math.cos(t)); } x.stroke(); }
  function sen(x, R, y, k, cao, n, goc, a, R2) { // một vòng cánh sen: cánh ngoài và gân giữa
    for (let i = 0; i < n; i++) {
      const t = ((i / n * T + goc) % T + T + Math.PI) % T - Math.PI; if (Math.abs(t) > 1.5) continue;
      const h = Math.PI / n, q = (u, v) => { const g = t + u * h, Rv = R + (R2 - R) * v; return [Rv * Math.sin(g), y + k * Math.cos(g) + cao * v]; };
      x.globalAlpha = a * Math.pow(Math.cos(t), .7); x.beginPath(); x.moveTo(...q(-1, 0)); x.bezierCurveTo(...q(-1.12, .55), ...q(-.5, .8), ...q(0, 1)); x.bezierCurveTo(...q(.5, .8), ...q(1.12, .55), ...q(1, 0)); x.lineWidth = 1.1; x.stroke();
      x.globalAlpha *= .5; x.beginPath(); x.moveTo(...q(-.5, .08)); x.bezierCurveTo(...q(-.55, .45), ...q(-.22, .6), ...q(0, .74)); x.bezierCurveTo(...q(.22, .6), ...q(.55, .45), ...q(.5, .08)); x.lineWidth = .8; x.stroke();
    }
  }
  function hat(x, R, y, k, n, goc, a, s) { for (let i = 0; i < n; i++) { const t = ((i / n * T + goc) % T + T + Math.PI) % T - Math.PI, c = Math.cos(t); if (c < .06) continue; x.globalAlpha = a * c; x.beginPath(); x.ellipse(R * Math.sin(t), y + k * c, Math.max(.4, s * c), s, 0, 0, T); x.fill(); } }
  function trong(x, R, y0, h, goc, le) {
    const cong = (v) => (v - .5) * R * .26, Y = (v) => y0 + h * v; // nhìn ngang tầm giữa trống
    const g = x.createLinearGradient(-R, 0, R, 0); for (const [o, a] of [[0, 0], [.16, .05], [.42, .17], [.7, .07], [1, 0]]) g.addColorStop(o, pha(a));
    x.globalAlpha = 1; x.fillStyle = g; x.beginPath(); for (let i = 0; i <= 28; i++) { const t = -Math.PI / 2 + Math.PI * i / 28; x.lineTo(R * Math.sin(t), Y(0) + cong(0) * Math.cos(t)); } for (let i = 28; i >= 0; i--) { const t = -Math.PI / 2 + Math.PI * i / 28; x.lineTo(R * Math.sin(t), Y(1) + cong(1) * Math.cos(t)); } x.fill();
    const m = x.createLinearGradient(-R, 0, R, 0); m.addColorStop(0, pha(0)); m.addColorStop(.2, mau); m.addColorStop(.8, mau); m.addColorStop(1, pha(0)); x.strokeStyle = m; x.fillStyle = mau;
    const u = R * .3 / h;
    for (const [a, s] of [[0, 1], [1, -1]]) {
      vanh(x, R, Y(a), cong(a), .95, 1.3); vanh(x, R, Y(a + s * u * .14), cong(a + s * u * .14), .5, .8);
      sen(x, R, Y(a + s * u * .14), cong(a), s * R * .3, 16, goc, .85, R);
      hat(x, R, Y(a + s * u * 1.55), cong(a + s * u * 1.55), 40, goc, .8, 1.25);
      vanh(x, R, Y(a + s * u * 1.8), cong(a + s * u * 1.8), .5, .8);
    }
    const a0 = u * 2.05, cao = (1 - 2 * a0) * h, hang = Math.max(2, Math.floor(cao / (co * 1.42)));
    for (let j = 0; j < hang; j++) { const v = a0 + (1 - 2 * a0) * (j + .5) / hang;
      for (let i = 0; i < N; i++) { const t = ((i / N * T + goc + j * T / N * .5) % T + T + Math.PI) % T - Math.PI, c = Math.cos(t); if (c < .1) continue; const b = dau[(i + j * 2 + le) % 6], w = b.width / dpr * c, H = b.height / dpr; x.globalAlpha = Math.pow(c, 1.15); x.drawImage(b, R * Math.sin(t) - w / 2, Y(v) + cong(v) * c - H / 2, w, H); } }
  }
  function ve(t) { for (const o of cot) { if (!o.W || !o.H) continue; const x = o.x; x.setTransform(dpr, 0, 0, dpr, 0, 0); x.clearRect(0, 0, o.W, o.H); x.translate(o.W / 2, 0);
    const R = o.W / 2 - 3, n = Math.max(2, Math.round(o.H / (R * 4.9))), b = o.H / n, ho = R * .5;
    for (let i = -1; i <= n; i++) { const y = b * (i + .5) - b / 2 + ho / 2;
      trong(x, R, y, b - ho, -t * T / [96, 124, 108][(i + 3) % 3] + o.lech + i * .7, i + 6);
      const yc = y - ho / 2, g = x.createLinearGradient(-R * .8, 0, R * .8, 0); g.addColorStop(0, pha(0)); g.addColorStop(.3, mau); g.addColorStop(.7, mau); g.addColorStop(1, pha(0)); x.strokeStyle = g; x.fillStyle = mau;
      for (const s of [-1, 1]) { const d = ho / 2; // nắp khum từ vành trống vào cổ trục
        x.globalAlpha = .6; x.lineWidth = 1; x.beginPath(); x.moveTo(-R * .8, yc + s * (d - 1)); x.bezierCurveTo(-R * .5, yc + s * d * .42, -R * .2, yc + s * d * .6, -R * .15, yc + s * 4); x.moveTo(R * .8, yc + s * (d - 1)); x.bezierCurveTo(R * .5, yc + s * d * .42, R * .2, yc + s * d * .6, R * .15, yc + s * 4); x.stroke(); }
      x.globalAlpha = .85; x.beginPath(); x.ellipse(0, yc, R * .2, 2.6, 0, 0, T); x.stroke(); x.beginPath(); x.arc(0, yc, 1.5, 0, T); x.fill(); } } }

  let truoc = 0, id = 0, hen = 0;
  const gio = () => Date.now() / 1000 % 1071360; // bội chung của ba chu kỳ, giữ số nhỏ
  const hien = () => cot.some((o) => o.W && o.H);
  function lap(n) { id = 0; if (n - truoc >= 48) { truoc = n; ve(gio()); } chay(); }
  function chay() { if (!id && !document.hidden && !giam.matches && hien()) id = requestAnimationFrame(lap); }
  function lai() { nap(); if (hien()) ve(gio()); chay(); }
  addEventListener("resize", () => { clearTimeout(hen); hen = setTimeout(lai, 120); });
  document.addEventListener("visibilitychange", chay);
  giam.addEventListener("change", chay);
  document.addEventListener("qm:theme", lai);
  lai();
})();
