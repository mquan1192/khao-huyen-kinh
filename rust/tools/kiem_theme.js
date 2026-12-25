#!/usr/bin/env node
/* Kiểm quy tắc sáng tối trên Chromium thật (docs/rust/GIAO_DIEN.md § 3.5): Tự động chỉ theo giờ mặt trời của
   trang, chọn tay thì giữ đúng; chế độ ép tối của trình duyệt và tiện ích không đổi được theme.

     node rust/tools/kiem_theme.js --khk-web rust/target/debug/khk-web

   Mỗi ca mở trang, tải lại, rồi mở thẻ mới. Máy luôn để nền tối. Khi Chromium ép tối, ảnh chụp còn được so
   với ảnh của trình duyệt thường để chắc trang không bị tô lại màu. Mã thoát 1 khi có ca hỏng.
   Playwright có sẵn trong máy; CI không chạy tệp này. */
"use strict";
const { chromium } = require("playwright");
const { spawn } = require("node:child_process");
const net = require("node:net");

const i = process.argv.indexOf("--khk-web");
if (i < 0 || !process.argv[i + 1]) { console.error("cần --khk-web <tệp chạy>"); process.exit(2); }
const SANG = "2026-12-25T02:20:00Z", TOI = "2026-12-25T14:00:00Z"; // 9:20 và 21:00 giờ Việt Nam
const DAU = { nighteye: "active", "ml-is-active": "", "native-dark-active": "" }; // Night Eye, Midnight Lizard, Dark Mode

// Nền tạm Dark Reader chèn trước khi script trong <head> chạy, gỡ sau khi trang tải xong.
function nenTam() {
  const s = document.createElement("style");
  s.textContent = "html, body, body > :not(iframe) { background-color: #181a1b !important }";
  const gan = () => { if (!document.documentElement) return false; document.documentElement.appendChild(s); return true; };
  if (!gan()) new MutationObserver((_, o) => { if (gan()) o.disconnect(); }).observe(document, { childList: true });
  let v;
  Object.defineProperty(window, "qmTroi", {
    configurable: true, get: () => v,
    set: (x) => { v = x; window.nenLucBoot = getComputedStyle(document.documentElement).backgroundColor; },
  });
  addEventListener("load", () => setTimeout(() => s.remove(), 100));
}
// Dấu của tiện ích trên <html>: một bản có sẵn trước boot.js, một bản gắn sau khi trang tải xong.
function ganDau([ten, giaTri, muon]) {
  const gan = () => { if (!document.documentElement) return false; document.documentElement.setAttribute(ten, giaTri); return true; };
  if (muon) addEventListener("load", gan);
  else if (!gan()) new MutationObserver((_, o) => { if (gan()) o.disconnect(); }).observe(document, { childList: true });
}

async function moNguCanh(b, { gio = SANG, chon, nen, phien, dau }) {
  // bypassCSP: tiện ích thật không bị CSP của trang chặn; thiếu dòng này thì nền tạm không có hiệu lực.
  const c = await b.newContext({ bypassCSP: true, colorScheme: "dark", timezoneId: "Asia/Ho_Chi_Minh", reducedMotion: "reduce" });
  await c.clock.setFixedTime(new Date(gio));
  if (nen) await c.addInitScript(nenTam);
  if (phien) await c.addInitScript(() => sessionStorage.setItem("__darkreader__wasEnabledForHost", "true"));
  if (dau) await c.addInitScript(ganDau, dau);
  if (chon) await c.addInitScript((x) => localStorage.setItem("qm-theme", x), chon);
  return c;
}

(async () => {
  const cong = await new Promise((ok) => { const s = net.createServer(); s.listen(0, "127.0.0.1", () => { const p = s.address().port; s.close(() => ok(p)); }); });
  const url = `http://127.0.0.1:${cong}/`;
  const mc = spawn(process.argv[i + 1], { env: { ...process.env, KHK_PORT: String(cong), KHK_RATE_PER_MIN: "10000", KHK_COMPUTE_PER_MIN: "10000", KHK_COMPUTE_GLOBAL_PER_MIN: "10000" }, stdio: "ignore" });
  const thuong = await chromium.launch(), ep = await chromium.launch({ args: ["--blink-settings=forceDarkModeEnabled=true"] });
  let hong = 0, tong = 0;
  const ghi = (ok, ten, them) => { tong++; if (!ok) hong++; console.log(`${ok ? "đạt " : "HỎNG"} ${ten}${them ? ": " + them : ""}`); };
  try {
    for (let k = 0; k < 50; k++) { try { await fetch(url); break; } catch (e) { await new Promise((r) => setTimeout(r, 100)); } }

    // Chắc rằng cờ ép tối có tác dụng: trang trắng không khai báo gì phải bị tô tối.
    const doi = await ep.newPage();
    await doi.setContent("<body style='background:#fff'>x");
    const mauAnh = async (anh) => { // độ sáng trung bình từng ô 8×8 điểm, đọc bằng trình duyệt thường
      const p = await thuong.newPage();
      const kq = await p.evaluate(async (d) => {
        const im = new Image(); im.src = "data:image/png;base64," + d; await im.decode();
        const c = document.createElement("canvas"); c.width = im.width >> 3; c.height = im.height >> 3;
        const x = c.getContext("2d"); x.drawImage(im, 0, 0, c.width, c.height);
        return Array.from(x.getImageData(0, 0, c.width, c.height).data).filter((_, j) => j % 4 !== 3);
      }, anh.toString("base64"));
      await p.close(); return kq;
    };
    const tb = (a) => a.reduce((x, y) => x + y, 0) / a.length;
    const nenDoi = tb(await mauAnh(await doi.screenshot()));
    ghi(nenDoi < 60, "cờ ép tối của Chromium có tác dụng", `trang trắng thành ${nenDoi.toFixed(0)}/255`);

    const ca = [];
    for (const [tb_, b] of [["trình duyệt thường", thuong], ["Chromium ép tối", ep]]) {
      for (const chon of [undefined, "light", "dark"]) for (const gio of [SANG, TOI]) {
        const mong = chon || (gio === SANG ? "light" : "dark"), ten = `${tb_}, ${chon || "tự động"}, ${gio === SANG ? "9:20" : "21:00"}`;
        ca.push([b, ten, { chon, gio }, mong], [b, ten + ", nền tạm và dấu Dark Reader", { chon, gio, nen: true, phien: true }, mong]);
      }
    }
    for (const [ten, gt] of Object.entries(DAU)) for (const muon of [false, true]) for (const chon of [undefined, "light", "dark"])
      ca.push([thuong, `dấu ${ten}${muon ? " gắn muộn" : ""}, ${chon || "tự động"}, 9:20`, { chon, dau: [ten, gt, muon] }, chon || "light"]);

    const chay = async ([b, ten, o, mong]) => {
      const c = await moNguCanh(b, o), ra = [];
      const xem = async (p) => {
        await p.waitForTimeout(250);
        ra.push(await p.evaluate(() => ({ mode: document.documentElement.dataset.mode, meta: document.querySelector("meta[name=color-scheme]").content, nen: window.nenLucBoot })));
      };
      const p = await c.newPage();
      await p.goto(url); await xem(p); await p.reload(); await xem(p);
      const p2 = await c.newPage(); await p2.goto(url); await xem(p2);
      await c.close();
      const ok = ra.every((x) => x.mode === mong && x.meta === "only " + mong && (!o.nen || x.nen === "rgb(24, 26, 27)"));
      ghi(ok, ten, `cần ${mong}, ra ${ra.map((x) => x.mode).join(", ")}`);
    };
    const hang = ca.slice();
    await Promise.all([1, 2, 3, 4].map(async () => { while (hang.length) await chay(hang.shift()); }));

    for (const trang of ["", "la-so", "lich", "phong-thuy", "khong-co-trang"]) for (const gio of [SANG, TOI]) {
      const [a, b] = await Promise.all([thuong, ep].map(async (tr) => {
        const c = await moNguCanh(tr, { gio }), p = await c.newPage();
        await p.goto(url + trang); await p.waitForTimeout(600);
        const m = await mauAnh(await p.screenshot()); await c.close(); return m;
      }));
      const lech = tb(a.map((x, j) => Math.abs(x - b[j])));
      ghi(lech < 2 && (tb(b) > 128) === (gio === SANG), `màu nhìn thấy /${trang} ${gio === SANG ? "9:20" : "21:00"} khi ép tối`, `sáng ${tb(b).toFixed(0)}/255, lệch ${lech.toFixed(2)} so với trình duyệt thường`);
    }
  } finally { await thuong.close(); await ep.close(); mc.kill(); }
  console.log(`${tong - hong}/${tong} đạt`);
  process.exit(hong ? 1 : 0);
})();
