// Kiểm nhanh giao diện trên trình duyệt thật (audit 15/12/2026). Cần Playwright và Chromium.
//   KHK_TEST_URL=http://127.0.0.1:8787/ node web/tests/browser_smoke.cjs
// Mỗi trang × (điện thoại 390 tối, máy tính 1440 sáng): không lỗi console, không tràn ngang, tiêu đề tab đúng trang,
// vùng chạm của nút ≥ 24px; thêm một lượt "giảm chuyển động": không hiệu ứng nào chạy.
"use strict";

const { chromium } = require("playwright");
const url = process.env.KHK_TEST_URL || "http://127.0.0.1:8787/";
const ROUTES = ["", "la-so", "chon-ngay", "lich-van-nien", "mai-hoa", "van-khan", "phong-thuy", "tu-dien", "cong-cu", "ve-khk"];
const fails = [];
const fail = (m) => { fails.push(m); console.log("FAIL " + m); };

(async () => {
  const launch = process.env.CHROMIUM_EXECUTABLE ? { executablePath: process.env.CHROMIUM_EXECUTABLE } : {};
  const browser = await chromium.launch(launch);
  for (const [w, h, mobile, theme] of [[390, 844, true, "dark"], [1440, 900, false, "light"]]) {
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, isMobile: mobile, hasTouch: mobile, locale: "vi-VN" });
    await ctx.addInitScript((t) => localStorage.setItem("khk.theme", t), theme);
    const page = await ctx.newPage();
    const errs = [];
    page.on("console", (m) => { if (m.type() === "error") errs.push(m.text()); });
    page.on("pageerror", (e) => errs.push(e.message));
    await page.goto(url);
    await page.locator("#home .tile").first().waitFor();
    for (const r of ROUTES) {
      await page.evaluate((x) => { location.hash = x; }, r);
      await page.waitForTimeout(900);
      const m = await page.evaluate((x) => {
        const small = [...document.querySelectorAll("button, [role=button], nav a, .tile")].filter((e) => {
          const b = e.getBoundingClientRect();
          // Chữ bấm được nằm trong câu (display: inline, vd chữ Hán, thuật ngữ) thuộc ngoại lệ "inline" của WCAG 2.5.8.
          return e.offsetParent !== null && b.width > 0 && getComputedStyle(e).display !== "inline" && (b.width < 24 || b.height < 24);
        }).map((e) => e.className || e.tagName);
        return { ovf: document.documentElement.scrollWidth - innerWidth, title: document.title, small, x };
      }, r);
      const tag = `${w}px ${theme} #${r || "trang-chu"}`;
      if (m.ovf > 0) fail(`${tag}: tràn ngang ${m.ovf}px`);
      if (r && !/(^Về QMystic| · QMystic)$/.test(m.title)) fail(`${tag}: tiêu đề tab "${m.title}"`);
      if (m.small.length) fail(`${tag}: nút nhỏ hơn 24px: ${m.small.slice(0, 4).join(", ")}`);
    }
    if (errs.length) fail(`${w}px: lỗi console: ${errs.slice(0, 3).join(" | ")}`);
    await ctx.close();
  }
  const rc = await browser.newContext({ viewport: { width: 390, height: 844 }, reducedMotion: "reduce" });
  const rp = await rc.newPage();
  await rp.goto(url);
  await rp.locator("#home .tile").first().waitFor();
  await rp.waitForTimeout(800);
  const running = await rp.evaluate(() => document.getAnimations().filter((a) => a.playState === "running").length);
  if (running) fail(`giảm chuyển động: còn ${running} hiệu ứng chạy`);
  await browser.close();
  console.log(fails.length ? `browser_smoke: ${fails.length} lỗi` : "browser_smoke: đạt");
  process.exit(fails.length ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(2); });
