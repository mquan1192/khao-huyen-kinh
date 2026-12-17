// Chụp favicon-16/32/48.png và apple-touch-icon.png từ yinyang.svg + am-duong.svg (chạy sau logo_qmystic.py).
// Cần Node + Playwright có Chromium:  node web/tools/logo_png.js
const { chromium } = require("playwright");
const { execFileSync } = require("child_process");
const fs = require("fs"), os = require("os"), path = require("path");
const S = path.resolve(__dirname, "../static");
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "qmystic-"));
execFileSync("python3", [path.join(__dirname, "logo_qmystic.py"), "--nho", path.join(tmp, "nho.svg")]);
const url = (f) => "file://" + f;
const emblem = (ring, size, core = 0.5) =>
  `<div style="position:relative;width:${size}px;height:${size}px"><img src="${url(ring)}" style="position:absolute;inset:0;width:100%;height:100%">` +
  `<img src="${url(path.join(S, "am-duong.svg"))}" style="position:absolute;width:${size * core}px;height:${size * core}px;left:${size * (1 - core) / 2}px;top:${size * (1 - core) / 2}px"></div>`;
// Ô ứng dụng 180 px theo khuôn QHome: nền tối bo tròn, viền vàng mảnh, huy hiệu ở giữa.
const tile = (size) =>
  `<div style="width:${size}px;height:${size}px;border-radius:${size * 0.225}px;display:grid;place-items:center;` +
  `background:radial-gradient(120% 120% at 30% 15%,#2a2160 0%,#120d30 55%,#07051a 100%);box-shadow:inset 0 0 0 ${size / 90}px rgba(246,197,82,.55)">` +
  emblem(path.join(S, "yinyang.svg"), size * 0.8) + "</div>";
const jobs = [
  ["favicon-16.png", 16, emblem(path.join(tmp, "nho.svg"), 16)],
  ["favicon-32.png", 32, emblem(path.join(S, "yinyang.svg"), 32)],
  ["favicon-48.png", 48, emblem(path.join(S, "yinyang.svg"), 48)],
  ["apple-touch-icon.png", 180, tile(180)],
];
(async () => {
  const b = await chromium.launch();
  for (const [name, size, html] of jobs) {
    const p = await b.newPage({ viewport: { width: size, height: size }, deviceScaleFactor: 1 });
    const f = path.join(tmp, name + ".html");
    fs.writeFileSync(f, `<body style="margin:0;background:transparent">${html}</body>`);
    await p.goto(url(f));
    await p.waitForTimeout(200);
    await p.screenshot({ path: path.join(S, name), omitBackground: true, clip: { x: 0, y: 0, width: size, height: size } });
    await p.close();
  }
  await b.close();
  console.log("ok:", jobs.map((j) => j[0]).join(", "));
})();
