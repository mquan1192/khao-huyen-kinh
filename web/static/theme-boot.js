/* Đặt giao diện Sáng/Tối trước khi vẽ trang để không nháy màu. Nạp đồng bộ trong <head>.
   "Tự động" theo mặt trời ở TP.HCM giống qhome.cloud: sáng từ lúc mặt trời mọc tới lúc lặn,
   tối từ lúc lặn tới sáng hôm sau. Giờ mọc, lặn tính bằng công thức vị trí mặt trời (sai
   khoảng một phút), cùng công thức và cùng tọa độ với frontend/custom-js/00-preload.js của qhome. */
(function () {
  "use strict";
  var SITE = { lat: 10.7769, lon: 106.7009 };
  var MAX_WAIT = 6 * 60 * 60 * 1000;
  var rad = Math.PI / 180;

  function sunDay(date) {
    var d = date.getTime() / 86400000 - 0.5 + 2440588 - 2451545;
    var lw = rad * -SITE.lon, phi = rad * SITE.lat;
    var cycle = Math.round(d - 0.0009 - lw / (2 * Math.PI));
    var transit = 0.0009 + lw / (2 * Math.PI) + cycle;
    var m = rad * (357.5291 + 0.98560028 * transit);
    var l = m + rad * (1.9148 * Math.sin(m) + 0.02 * Math.sin(2 * m) + 0.0003 * Math.sin(3 * m)) + rad * 102.9372 + Math.PI;
    var dec = Math.asin(Math.sin(l) * Math.sin(rad * 23.4397));
    var jt = function (x) { return 2451545 + x + 0.0053 * Math.sin(m) - 0.0069 * Math.sin(2 * l); };
    var noon = jt(transit);
    var w = Math.acos((Math.sin(rad * -0.833) - Math.sin(phi) * Math.sin(dec)) / (Math.cos(phi) * Math.cos(dec)));
    var set = jt(0.0009 + (w + lw) / (2 * Math.PI) + cycle);
    var day = function (j) { return new Date((j + 0.5 - 2440588) * 86400000); };
    return { rise: day(noon - (set - noon)), set: day(set) };
  }

  // Ngày: giữa lúc mọc và lúc lặn của cùng một ngày. Đêm: từ lần lặn trước tới lần mọc kế.
  function sunPhase(now) {
    now = now || new Date();
    var days = [-1, 0, 1].map(function (k) { return sunDay(new Date(now.getTime() + k * 86400000)); });
    for (var i = 0; i < days.length; i++) {
      if (now >= days[i].rise && now < days[i].set) return { theme: "light", until: days[i].set };
    }
    var next = days.map(function (x) { return x.rise; }).filter(function (t) { return t > now; }).sort(function (a, b) { return a - b; })[0];
    return { theme: "dark", until: next || new Date(now.getTime() + 60000) };
  }

  function resolve(mode) { return mode === "light" || mode === "dark" ? mode : sunPhase().theme; }

  // Gọi lại onChange đúng lúc mặt trời mọc hoặc lặn, và khi quay lại tab (tab nền bị hoãn bộ hẹn giờ).
  var timer = 0;
  function follow(onChange) {
    function arm() {
      clearTimeout(timer);
      var wait = Math.min(Math.max(sunPhase().until.getTime() - Date.now() + 1000, 5000), MAX_WAIT);
      timer = setTimeout(function () { onChange(); arm(); }, wait);
    }
    function recheck() { if (!document.hidden) { onChange(); arm(); } }
    document.addEventListener("visibilitychange", recheck);
    window.addEventListener("focus", recheck);
    arm();
  }

  var KEY = "khk.theme";
  var root = document.documentElement;

  // Báo cho trình duyệt biết trang đang tự vẽ nền sáng hay tối. "only" chặn Chrome, Edge,
  // Samsung Internet tự đảo màu (auto dark) lên giao diện của KHK.
  function declare(theme) {
    var m = document.querySelector('meta[name="color-scheme"]');
    if (m) m.setAttribute("content", theme === "light" ? "only light" : "only dark");
  }
  function apply(mode) {
    if (mode !== "light" && mode !== "dark") mode = "auto";
    var theme = resolve(mode);
    root.dataset.theme = theme;
    root.dataset.themeMode = mode;
    declare(theme);
    return mode;
  }
  // Một chạm: đổi ngay sang màu còn lại và nhớ lựa chọn. Nếu màu mới trùng với màu theo
  // mặt trời lúc này thì trả về "auto", để hôm sau trang lại tự đổi theo giờ.
  function toggle() {
    var next = root.dataset.theme === "light" ? "dark" : "light";
    var mode = next === sunPhase().theme ? "auto" : next;
    try { localStorage.setItem(KEY, mode); } catch (e) { /* chế độ riêng tư */ }
    return apply(mode);
  }

  window.khkTheme = { sunPhase: sunPhase, resolve: resolve, follow: follow, apply: apply, toggle: toggle };

  var mode = "auto";
  try {
    var q = new URLSearchParams(location.search).get("theme");
    mode = q || localStorage.getItem(KEY) || "auto";
  } catch (e) { /* chế độ riêng tư */ }
  apply(mode);
  // Cỡ chữ đã chọn bằng nút "Aa" (Vừa, To, Rất to), đặt trước khi vẽ để chữ không nhảy cỡ.
  // Chỉ trang có lớp text-scale (index.html); thẻ Hôm nay nhúng trong khung cố định thì giữ cỡ gốc.
  try {
    var t = localStorage.getItem("khk.text");
    if ((t === "to" || t === "rat-to") && document.documentElement.classList.contains("text-scale")) document.documentElement.dataset.text = t;
  } catch (e) { /* chế độ riêng tư */ }
})();
