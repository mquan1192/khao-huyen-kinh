// Run against an unauthenticated local KHK preview with Playwright available.
"use strict";

const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const url = process.env.KHK_TEST_URL || "http://127.0.0.1:8787/khk/";
const routeAnimation = "khk-route-enter";
const NAV = ["la-so", "chon-ngay", "lich-van-nien", "van-khan", "phong-thuy", "tu-dien", "cong-cu", "ve-khk"];
const TOOLS = ["tu-vi", "bat-tu", "lich", "luc-hao", "mai-hoa", "trach-nhat", "tam-thuc", "van-menh"];

async function navigate(page, key) {
  const link = page.locator('#nav a[href="#' + key + '"]');
  if (await link.count()) {
    await link.press("Enter");
  } else {
    await page.evaluate(route => { location.hash = route; }, key);
  }
  await (key ? page.locator('#panel[data-view="' + key + '"]') : page.locator("#home")).waitFor();
}

async function ready(browser, options) {
  const page = await browser.newPage({ locale: "vi-VN", ...options });
  await page.goto(url);
  await page.locator("#home .tile").first().waitFor();
  await page.evaluate(() => document.fonts.ready);
  return page;
}

async function checkLayout(browser) {
  const page = await ready(browser, { reducedMotion: "reduce" });
  try {
    for (const width of [390, 1024, 1280, 1499, 1500, 1536, 1920, 2560]) {
      await page.setViewportSize({ width, height: 950 });
      for (const size of ["Chữ vừa", "Chữ rất to"]) {
        await page.getByRole("button", { name: size, exact: true }).click();
        const theme = size === "Chữ vừa" ? "tối" : "sáng";
        await page.getByRole("button", { name: "Giao diện " + theme, exact: true }).click();
        for (const key of ["la-so", "chon-ngay", "trach-nhat", "tu-vi", "bat-tu", "tam-thuc"]) {
          await navigate(page, key);
          if (key === "chon-ngay") await page.locator(".person .del").first().waitFor();
          const measured = await page.evaluate(() => {
            const root = document.documentElement;
            const visible = e => e.getClientRects().length > 0;
            const rect = e => e.getBoundingClientRect();
            const form = rect(document.querySelector("#form"));
            const hero = rect(document.querySelector(".hero"));
            const help = rect(document.querySelector("#help"));
            const controls = [...document.querySelectorAll("#form :is(.db-n,.db-y,.db-pick,.db-t,[name=t],.person .del)")].filter(visible);
            const overlaps = controls.flatMap((a, i) => controls.slice(i + 1).filter(b => {
              const x = rect(a), y = rect(b);
              return Math.min(x.right, y.right) - Math.max(x.left, y.left) > 1
                && Math.min(x.bottom, y.bottom) - Math.max(x.top, y.top) > 1;
            }).map(b => [a.getAttribute("aria-label") || a.name, b.getAttribute("aria-label") || b.name]));
            const spills = controls.filter(e => {
              const box = e.closest(".datebox");
              return box && (rect(e).left < rect(box).left - 1 || rect(e).right > rect(box).right + 1);
            }).length;
            return { scroll: root.scrollWidth, width: root.clientWidth, formImbalance: root.clientWidth - form.right - form.left,
              heroImbalance: root.clientWidth - hero.right - hero.left, helpImbalance: help.width ? root.clientWidth - help.right - help.left : 0,
              overlaps, spills };
          });
          const label = [width, size, key].join(" / ");
          assert.equal(measured.scroll, measured.width, label + " / chiều ngang trang");
          for (const section of ["formImbalance", "heroImbalance", "helpImbalance"]) {
            assert.ok(Math.abs(measured[section]) <= 1, label + " / căn giữa " + section);
          }
          assert.deepEqual(measured.overlaps, [], label + " / chồng ô nhập");
          assert.equal(measured.spills, 0, label + " / ô nhập tràn nhóm");
        }
      }
    }
  } finally {
    await page.close();
  }
}

async function checkMotion(browser) {
  const page = await browser.newPage({ reducedMotion: "no-preference", viewport: { width: 1440, height: 900 } });
  try {
    await page.addInitScript(id => {
      window.routeAnimations = [];
      const animate = Element.prototype.animate;
      Element.prototype.animate = function (frames, options) {
        const animation = animate.call(this, frames, options);
        if (options?.id === id) window.routeAnimations.push({ animation, frames, options, target: this.id });
        return animation;
      };
    }, routeAnimation);
    await page.goto(url);
    await page.locator("#home .tile").first().waitFor();
    const count = () => page.evaluate(() => window.routeAnimations.length);
    assert.equal(await count(), 0, "Mở thẳng trang chủ");
    for (const key of [...NAV, ...TOOLS, ""]) {
      const before = await count();
      await navigate(page, key);
      const actual = await page.evaluate(() => {
        const { animation, frames, options, target } = window.routeAnimations.at(-1);
        return { id: animation.id, duration: options.duration, target, frames };
      });
      assert.equal(await count(), before + 1, key);
      assert.deepEqual(actual, { id: routeAnimation, duration: 200, target: key ? "panel" : "home",
        frames: [{ opacity: 0.78 }, { opacity: 1 }] });
    }
    await page.goBack();
    await page.locator('#panel[data-view="van-menh"]').waitFor();
    await page.goForward();
    await page.locator("#home").waitFor();
    await navigate(page, "la-so");
    await navigate(page, "tu-dien");
    assert.equal(await page.evaluate(() => window.routeAnimations.at(-2).animation.playState), "idle", "Hủy hiệu ứng cũ khi đổi trang");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.waitForFunction(() => window.routeAnimations.at(-1).animation.playState === "idle");
    const before = await count();
    await navigate(page, "la-so");
    assert.equal(await count(), before, "Giảm chuyển động");
  } finally {
    await page.close();
  }
}

async function checkLateResponses(browser) {
  for (const [key, endpoint] of [
    ["trach-nhat", "api/trach-nhat/actions"],
    ["lich-van-nien", "api/lich-thang"],
    ["van-khan", "api/van-khan"],
    ["phong-thuy", "api/phong-thuy"]
  ]) {
    const page = await ready(browser, { reducedMotion: "reduce" });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    try {
      const arrivals = [];
      let release;
      const hold = new Promise(resolve => { release = resolve; });
      const pattern = "**/" + endpoint;
      await page.route(pattern, async route => {
        arrivals.push(route.request());
        await hold;
        await route.continue();
      });
      const request = page.waitForRequest(pattern);
      await navigate(page, key);
      await request;
      await navigate(page, "van-menh");
      const results = page.locator("#result");
      const before = await results.innerHTML();
      const responses = arrivals.map(target => page.waitForResponse(response => response.request() === target));
      release();
      await Promise.all(responses.map(async response => (await response).finished()));
      await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
      assert.equal(await results.innerHTML(), before, key + " / phản hồi cũ không đổi trang mới");
      assert.deepEqual(errors, [], key);
    } finally {
      await page.close();
    }
  }
}

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_EXECUTABLE || undefined });
  try {
    await checkLayout(browser);
    console.log("PASS bố cục ở tám độ rộng, hai cỡ chữ và hai giao diện");
    await checkMotion(browser);
    console.log("PASS chuyển trang, Back/Forward, hủy hiệu ứng cũ và giảm chuyển động");
    await checkLateResponses(browser);
    console.log("PASS phản hồi về muộn ở Trạch Nhật, Lịch, Văn khấn và Phong thủy");
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
