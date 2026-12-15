/* Nạp cuối cùng: báo chiều cao cho trang nhúng và khởi động trang.
   Tách từ app.js (audit 15/12/2026). Các tệp app-*.js là script thường (defer), chạy theo thứ tự trong index.html
   và dùng chung biến toàn cục; app.js nạp cuối cùng và gọi boot(). */
"use strict";

// ---------- nhúng: báo chiều cao cho trang mẹ (embed.js) ----------
function postHeight() {
  if (window.parent === window) return;
  window.parent.postMessage({ type: "khk:height", height: document.documentElement.scrollHeight }, "*");
}

boot().catch((e) => showError($("result"), { error: { code: "BOOT", message: String(e) } }));
