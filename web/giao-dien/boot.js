/* Chạy trong <head>, trước khi vẽ trang.
   1. Đặt giao diện và cỡ chữ (không nháy màu). ?theme=dark|light|auto, ?fs=s|m|l để chụp ảnh.
   2. Chuyển trang có hướng (View Transitions giữa hai trang): lúc rời trang (pageswap) ghi thứ tự mục của
      trang cũ; lúc mở trang mới (pagereveal) so với thứ tự của trang này (data-tt trên <html>) rồi đặt
      data-dir="phai" hoặc "trai". CSS trong nen.css trượt nội dung và giọt kính theo hướng đó. */
(function () {
  var r = document.documentElement, q = new URLSearchParams(location.search), t, f;
  try { t = q.get("theme") || localStorage.getItem("qm-theme"); f = q.get("fs") || localStorage.getItem("qm-fs"); } catch (e) {}
  if (t !== "light" && t !== "dark") t = "auto";
  if (f !== "s" && f !== "l") f = "m";
  r.dataset.theme = t;
  r.dataset.mode = t === "auto" ? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light") : t;
  r.dataset.fs = f;

  function xong(vt) { vt.finished.finally(function () { delete r.dataset.vt; delete r.dataset.dir; }); }
  addEventListener("pageswap", function (e) {
    if (!e.viewTransition) return;
    try { sessionStorage.setItem("qm-tt", r.dataset.tt || ""); } catch (x) {}
    r.dataset.vt = "trang";
    xong(e.viewTransition);
  });
  addEventListener("pagereveal", function (e) {
    if (!e.viewTransition) return;
    var cu = null;
    try { cu = sessionStorage.getItem("qm-tt"); } catch (x) {}
    var moi = Number(r.dataset.tt);
    if (cu === null || cu === "" || isNaN(moi)) return;
    r.dataset.vt = "trang";
    r.dataset.dir = moi < Number(cu) ? "trai" : "phai";
    xong(e.viewTransition);
  });
})();
