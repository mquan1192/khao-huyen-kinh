#!/usr/bin/env node
/* Chụp mọi trang của giao diện ở 390, 768, 1080, 1440, 1920 và 2560 px, sáng và tối, ghi lỗi console.

     node rust/tools/chup_giao_dien.js --khk-web rust/target/release/khk-web [--ra thư-mục]
     node rust/tools/chup_giao_dien.js --url http://127.0.0.1:8787/ [--ra thư-mục]

   Với --khk-web: mở máy chủ trên một cổng trống (bản build có test-hooks thì đặt giờ
   thử 19/12/2026 08:30 để ảnh lặp lại được). Mỗi trang còn được chạm thử một thuật ngữ và một chữ Hán
   (popover giải nghĩa tải JSON lần đầu). Thêm: ảnh bảng "Thêm" đang mở, ảnh khung đầu của trang chủ, và một
   lần bấm sang trang khác trên thanh điều hướng (chuyển cảnh giữa hai trang). Mã thoát 1 khi có lỗi console, lỗi trang, yêu cầu hỏng hoặc vi
   phạm CSP. Ảnh không commit; mặc định ghi vào rust/target/chup-giao-dien/. Playwright có sẵn trong máy. */
"use strict";
const { chromium } = require("playwright");
const { spawn } = require("node:child_process");
const net = require("node:net");
const path = require("node:path");
const fs = require("node:fs");

const MAN = [["trang-chu", ""], ["la-so", "la-so"], ["chon-ngay", "chon-ngay"], ["lich", "lich"], ["van-khan", "van-khan"],
  ["phong-thuy", "phong-thuy"], ["tu-dien", "tu-dien"], ["hoi", "hoi"], ["hop-tuoi", "hop-tuoi"], ["nhac-ngay", "nhac-ngay"], ["mong-diem", "mong-diem"], ["khuon-mat", "khuon-mat"], ["khoa-hoc", "khoa-hoc"], ["cong-cu", "cong-cu"], ["ve", "ve"]];
const CO = [[390, 844], [768, 1024], [1080, 810], [1440, 900], [1920, 1080], [2560, 1440]];
const NEN = ["light", "dark"];

function thamSo() {
  const a = process.argv.slice(2), o = { ra: path.resolve(__dirname, "../target/chup-giao-dien") };
  for (let i = 0; i < a.length; i++) {
    if (a[i] === "--khk-web") o.khkWeb = a[++i];
    else if (a[i] === "--url") o.url = a[++i];
    else if (a[i] === "--ra") o.ra = path.resolve(a[++i]);
    else if (a[i] === "--goc") o.goc = a[++i];
    else { console.error("tham số lạ: " + a[i]); process.exit(2); }
  }
  if (!o.khkWeb && !o.url) { console.error("cần --khk-web hoặc --url"); process.exit(2); }
  return o;
}

const congTrong = () => new Promise((ok, loi) => {
  const s = net.createServer();
  s.listen(0, "127.0.0.1", () => { const p = s.address().port; s.close(() => ok(p)); });
  s.on("error", loi);
});

async function moMayChu(bin, goc) {
  const port = await congTrong();
  const env = { ...process.env, KHK_HOST: "127.0.0.1", KHK_PORT: String(port),
    KHK_DEBUG_CLOCK: "1", KHK_TEST_NOW: "2026-12-19 08:30", KHK_RATE_PER_MIN: "10000", KHK_COMPUTE_PER_MIN: "10000" };
  if (goc) env.KHK_BASE_PATH = goc;
  const p = spawn(bin, [], { env, stdio: ["ignore", "ignore", "pipe"] });
  let log = "";
  p.stderr.on("data", (d) => { log += d; });
  const url = `http://127.0.0.1:${port}${goc ? "/" + goc.replace(/^\/|\/$/g, "") : ""}/`;
  for (let i = 0; i < 100; i++) {
    try { const r = await fetch(url + "api/health"); if (r.ok) return { p, url }; } catch (e) { /* chưa mở */ }
    await new Promise((r) => setTimeout(r, 100));
  }
  p.kill();
  throw new Error("máy chủ không mở được:\n" + log);
}

async function main() {
  const o = thamSo();
  fs.mkdirSync(o.ra, { recursive: true });
  const may = o.khkWeb ? await moMayChu(o.khkWeb, o.goc) : null;
  const goc = may ? may.url : o.url.replace(/\/?$/, "/");
  const browser = await chromium.launch();
  const loi = [];
  try {
    for (const [w, h] of CO) {
      for (const nen of NEN) {
        const ctx = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1, colorScheme: nen, locale: "vi-VN" });
        await ctx.addInitScript((t) => { try { localStorage.setItem("qm-theme", t); } catch {} }, nen); // "Tự động" theo giờ mặt trời nên phải đặt thẳng
        for (const [ten, duong] of MAN) {
          const page = await ctx.newPage();
          const ghi = (kieu, s) => loi.push(`${ten} ${w} ${nen} ${kieu}: ${s}`);
          page.on("console", (m) => { if (m.type() === "error" || m.type() === "warning" && /Content.Security.Policy|CSP/i.test(m.text())) ghi("console", m.text()); });
          page.on("pageerror", (e) => ghi("pageerror", e.message));
          page.on("requestfailed", (r) => ghi("requestfailed", `${r.url()} ${r.failure() && r.failure().errorText}`));
          page.on("response", (r) => { if (r.status() >= 400) ghi("http", `${r.status()} ${r.url()}`); });
          await page.goto(goc + duong, { waitUntil: "networkidle" });
          // trang chủ: chờ huy hiệu mở xong (1,6 giây) và các ô hiện ra
          await page.waitForTimeout(ten === "trang-chu" ? 2000 : 300);
          await page.screenshot({ path: path.join(o.ra, `${ten}-${w}-${nen}.png`), fullPage: true });
          // Chạm thử giải nghĩa: thuật ngữ rồi chữ Hán (nếu màn có).
          for (const sel of [".term", "[data-h]:not(svg *)"]) {
            let el = null;
            for (const c of await page.$$(`main ${sel}`)) if (await c.isVisible()) { el = c; break; }
            if (!el) continue;
            await el.click();
            const mo = await page.waitForFunction(() => {
              const p = document.getElementById("giai");
              return p && p.matches(":popover-open") && p.textContent.trim().length > 0;
            }, null, { timeout: 3000 }).then(() => true, () => false);
            if (!mo) ghi("popover", `chạm ${sel} không mở giải nghĩa`);
            await page.keyboard.press("Escape");
          }
          if (ten === "trang-chu") {
            await page.mouse.move(1, 1);
            await page.evaluate(() => window.scrollTo(0, 0));
            await page.waitForTimeout(200);
            await page.screenshot({ path: path.join(o.ra, `${ten}-${w}-${nen}-dau.png`) });
            // bảng "Thêm": nút của thanh đang hiện (thanh dưới dưới 1024 px, thanh trên từ 1024 px); từ 1440 px thanh trên hiện đủ mục nên không có nút
            const them = await page.$(w < 1024 ? ".dock [popovertarget=them]" : ".nav-tren [popovertarget=them]");
            const thay = !!them && (await them.isVisible());
            if (w >= 1440) { if (thay) ghi("them", "còn nút Thêm dù thanh trên đủ chỗ"); }
            else if (!thay) ghi("them", "không thấy nút Thêm");
            else {
              await them.click();
              await page.waitForTimeout(450);
              const mo = await page.evaluate(() => document.getElementById("them").matches(":popover-open"));
              if (!mo) ghi("them", "bảng Thêm không mở");
              await page.screenshot({ path: path.join(o.ra, `${ten}-${w}-${nen}-them.png`) });
              await page.keyboard.press("Escape");
            }
            // chuyển trang bằng thanh điều hướng: sang Lịch
            const lich = await page.$(w < 1024 ? ".dock a[href$='/lich']" : ".nav-tren a[href$='/lich']");
            if (!lich) ghi("nav", "không thấy mục Lịch");
            else {
              await Promise.all([page.waitForURL(/\/lich$/), lich.click()]);
              await page.waitForTimeout(600);
              const cur = await page.evaluate(() => (document.querySelector("[aria-current=page]") || {}).textContent || "");
              if (!/Lịch/.test(cur)) ghi("nav", "mục đang mở sau khi bấm Lịch: " + cur);
            }
          }
          await page.close();
        }
        await ctx.close();
      }
    }
  } finally {
    await browser.close();
    if (may) may.p.kill();
  }
  console.log(`Ảnh: ${o.ra} (${MAN.length * CO.length * NEN.length} ảnh trang, ${CO.length * NEN.length * 2} ảnh trang chủ thêm)`);
  if (loi.length) {
    console.error(loi.join("\n"));
    console.error(`${loi.length} lỗi`);
    process.exit(1);
  }
  console.log("Không có lỗi console.");
}

main().catch((e) => { console.error(e); process.exit(1); });
