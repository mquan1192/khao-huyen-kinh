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

async function checkMotion(browser, viewTransitions) {
  const page = await browser.newPage({ reducedMotion: "no-preference", viewport: { width: 1440, height: 900 } });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  try {
    await page.addInitScript(([id, vt]) => {
      window.routeAnimations = [];
      window.viewTransitions = 0;
      const animate = Element.prototype.animate;
      Element.prototype.animate = function (frames, options) {
        const animation = animate.call(this, frames, options);
        if (options?.id === id) window.routeAnimations.push({ animation, frames, options, target: this.id });
        return animation;
      };
      if (!vt) delete Document.prototype.startViewTransition;
      else if (Document.prototype.startViewTransition) {
        const start = Document.prototype.startViewTransition;
        Document.prototype.startViewTransition = function (...args) { window.viewTransitions++; return start.apply(this, args); };
      }
    }, [routeAnimation, viewTransitions]);
    await page.goto(url);
    await page.locator("#home .tile").first().waitFor();
    const supported = await page.evaluate(() => typeof document.startViewTransition === "function");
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
      assert.deepEqual(actual, { id: routeAnimation, duration: 240, target: key ? "panel" : "home",
        frames: [{ opacity: 0 }, { opacity: 1 }] });
    }
    // Có View Transitions thì mỗi lần đổi trang đi qua một lượt chuyển cảnh; không có thì đổi thẳng.
    assert.equal(await page.evaluate(() => window.viewTransitions), supported ? NAV.length + TOOLS.length + 1 : 0, "View Transitions");
    // Dịch chuyển chỉ đặt trên khối con, không đặt transform lên #home hay #panel (giữ hệ tọa độ của ngăn cố định).
    assert.equal(await page.evaluate(() => document.getAnimations().filter(a => ["home", "panel"].includes(a.effect?.target?.id)
      && a.effect.getKeyframes().some(f => f.transform)).length), 0, "transform trên khung trang");
    await page.goBack();
    await page.locator('#panel[data-view="van-menh"]').waitFor();
    await page.goForward();
    await page.locator("#home").waitFor();
    await navigate(page, "la-so");
    await navigate(page, "tu-dien");
    assert.equal(await page.evaluate(() => window.routeAnimations.at(-2).animation.playState), "idle", "Hủy hiệu ứng cũ khi đổi trang");
    // Bấm thẻ ở trang chủ: thẻ bị ẩn theo trang cũ nên tiêu điểm chuyển tới tên trang mới.
    await navigate(page, "");
    await page.locator('#home .tile[href="#la-so"]').press("Enter");
    await page.locator('#panel[data-view="la-so"]').waitFor();
    assert.equal(await page.evaluate(() => document.activeElement.id), "mon-title", "Tiêu điểm sau khi mở trang");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.waitForFunction(() => window.routeAnimations.at(-1).animation.playState === "idle");
    const before = await count();
    const vtBefore = await page.evaluate(() => window.viewTransitions);
    await navigate(page, "tu-dien");
    assert.equal(await count(), before, "Giảm chuyển động");
    assert.equal(await page.evaluate(() => window.viewTransitions), vtBefore, "Giảm chuyển động: không View Transitions");
    assert.deepEqual(errors, [], "lỗi trang");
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

// Màn mở kho: chỉ chạy khi có máy chủ đặt mật mã (KHK_TEST_PIN_URL, KHK_TEST_PIN là mã thử, không phải mã thật).
async function checkUnlock(browser, pinUrl, pin) {
  for (const reducedMotion of ["no-preference", "reduce"]) {
    for (const skip of reducedMotion === "reduce" ? [false] : [false, true]) {
      const page = await browser.newPage({ reducedMotion, viewport: { width: 390, height: 844 } });
      const errors = [];
      page.on("pageerror", error => errors.push(error.message));
      try {
        await page.goto(pinUrl);
        await page.locator("#auth-token").waitFor({ state: "visible" });
        let loads = 0;
        page.on("load", () => loads++);
        await page.locator("#auth-token").fill("000000");
        await page.waitForFunction(() => document.getElementById("auth-msg").textContent === "Sai mật mã.");
        assert.equal(await page.locator(".kho").count(), 0, "Sai mật mã: không mở kho");
        await page.locator("#auth-token").fill(pin);
        if (reducedMotion === "reduce") {
          await page.locator("#home .tile").first().waitFor();
          assert.equal(await page.locator(".kho").count(), 0, "Giảm chuyển động: mở ngay");
        } else {
          await page.locator(".kho").waitFor();
          const started = Date.now();
          if (skip) await page.keyboard.press("Escape");
          await page.locator(".kho").waitFor({ state: "detached", timeout: 2500 });
          if (skip) assert.ok(Date.now() - started < 600, "Esc bỏ qua màn mở kho");
        }
        assert.ok(await page.locator("#home").isVisible() && await page.locator("#nav").isVisible() && await page.locator("#auth").isHidden(), "Trang chủ sau khi mở");
        assert.equal(await page.locator("#nav a").count(), 9, "Menu dựng một lần");
        assert.equal(loads, 0, "Không tải lại trang");
        assert.deepEqual(errors, [], "lỗi trang");
      } finally {
        await page.close();
      }
    }
  }
}

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_EXECUTABLE || undefined });
  try {
    await checkLayout(browser);
    console.log("PASS bố cục ở tám độ rộng, hai cỡ chữ và hai giao diện");
    await checkMotion(browser, true);
    await checkMotion(browser, false);
    console.log("PASS chuyển trang (có và không có View Transitions), Back/Forward, hủy hiệu ứng cũ, tiêu điểm và giảm chuyển động");
    await checkLateResponses(browser);
    console.log("PASS phản hồi về muộn ở Trạch Nhật, Lịch, Văn khấn và Phong thủy");
    if (process.env.KHK_TEST_PIN_URL && process.env.KHK_TEST_PIN) {
      await checkUnlock(browser, process.env.KHK_TEST_PIN_URL, process.env.KHK_TEST_PIN);
      console.log("PASS mở kho sau mật mã đúng, Esc bỏ qua, sai mật mã không mở, giảm chuyển động mở ngay");
    }
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
