/* Chạy trong <head>, trước khi vẽ trang.
   1. Đặt giao diện và cỡ chữ (không nháy màu). ?theme=dark|light|auto, ?fs=s|m|l để chụp ảnh.
   2. Chuyển trang có hướng (View Transitions giữa hai trang): lúc rời trang (pageswap) ghi thứ tự mục của
      trang cũ; lúc mở trang mới (pagereveal) so với thứ tự của trang này (data-tt trên <html>) rồi đặt
      data-dir="phai" hoặc "trai". CSS trong nen.css trượt nội dung và giọt kính theo hướng đó. Trong cùng một
      mục (tháng trước, tháng sau của Lịch), liên kết rel="prev" trượt sang trái, rel="next" sang phải. */
(function () {
  var r = document.documentElement, q = new URLSearchParams(location.search), t, f;
  try { t = q.get("theme") || localStorage.getItem("qm-theme"); f = q.get("fs") || localStorage.getItem("qm-fs"); } catch (e) {}
  if (t !== "light" && t !== "dark") t = "auto";
  if (f !== "s" && f !== "l") f = "m";
  r.dataset.theme = t;
  r.dataset.mode = t === "auto" ? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light") : t;
  r.dataset.fs = f;

  addEventListener("click", function (e) {
    var a = e.target.closest && e.target.closest("a[rel=prev], a[rel=next]");
    if (a) try { sessionStorage.setItem("qm-huong", (a.rel === "prev" ? "trai:" : "phai:") + Date.now()); } catch (x) {}
  }, true);
  function xong(vt) { vt.finished.finally(function () { delete r.dataset.vt; delete r.dataset.dir; }); }
  addEventListener("pageswap", function (e) {
    if (!e.viewTransition) return;
    try { sessionStorage.setItem("qm-tt", r.dataset.tt || ""); } catch (x) {}
    r.dataset.vt = "trang";
    xong(e.viewTransition);
  });
  addEventListener("pagereveal", function (e) {
    if (!e.viewTransition) return;
    var cu = null, huong = "";
    try {
      cu = sessionStorage.getItem("qm-tt");
      huong = sessionStorage.getItem("qm-huong") || "";
      sessionStorage.removeItem("qm-huong");
    } catch (x) {}
    var moi = Number(r.dataset.tt), h = huong.split(":");
    if (cu === null || cu === "" || isNaN(moi)) return;
    r.dataset.vt = "trang";
    // Hướng của liên kết trước / sau chỉ dùng khi vừa bấm (dưới 10 giây) và vẫn trong cùng mục.
    if (moi === Number(cu) && Date.now() - Number(h[1]) < 10000 && (h[0] === "trai" || h[0] === "phai")) r.dataset.dir = h[0];
    else r.dataset.dir = moi < Number(cu) ? "trai" : "phai";
    xong(e.viewTransition);
  });
})();
