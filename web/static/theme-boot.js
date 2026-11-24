/* Đặt giao diện Sáng/Tối trước khi vẽ trang để không nháy màu. Nạp đồng bộ trong <head>. */
(function () {
  "use strict";
  var mode = "auto";
  try {
    var q = new URLSearchParams(location.search).get("theme");
    mode = q || localStorage.getItem("khk.theme") || "auto";
  } catch (e) { /* chế độ riêng tư */ }
  if (mode !== "light" && mode !== "dark") mode = "auto";
  var dark = mode === "dark" || (mode === "auto" && window.matchMedia && matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
  document.documentElement.dataset.themeMode = mode;
})();
