/* Chạy trong <head>, trước khi vẽ trang.
   1. Đặt giao diện và cỡ chữ (không nháy màu). ?theme=dark|light|auto, ?fs=s|m|l để chụp ảnh.
      "Tự động" theo mặt trời ở TP.HCM: sáng từ lúc mọc tới lúc lặn, tối từ lúc lặn tới sáng hôm sau; không
      theo cài đặt sáng tối của máy. Trình duyệt hay tiện ích ép tối thì trang dùng bộ màu tối của mình. Cùng công thức và tọa độ với web/static/theme-boot.js và qhome.cloud.
   2. Chuyển trang có hướng (View Transitions giữa hai trang): lúc rời trang (pageswap) ghi thứ tự mục của
      trang cũ; lúc mở trang mới (pagereveal) so với thứ tự của trang này (data-tt trên <html>) rồi đặt
      data-dir="phai" hoặc "trai". CSS trong nen.css trượt nội dung và giọt kính theo hướng đó. Trong cùng một
      mục (tháng trước, tháng sau của Lịch), liên kết rel="prev" trượt sang trái, rel="next" sang phải. */
(function () {
  var SITE = { lat: 10.7769, lon: 106.7009 }, rad = Math.PI / 180;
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

  sunPhase.ngay = sunDay; // giờ mọc, lặn hiện trong bảng cài đặt
  window.qmTroi = sunPhase; // core.js dùng để đổi đúng lúc mặt trời mọc, lặn

  var r = document.documentElement, q = new URLSearchParams(location.search), t, f;
  try { t = q.get("theme") || localStorage.getItem("qm-theme"); f = q.get("fs") || localStorage.getItem("qm-fs"); } catch (e) {}
  if (t !== "light" && t !== "dark") t = "auto";
  if (f !== "s" && f !== "l") f = "m";
  r.dataset.theme = t;

  // Ép tối từ bên ngoài (docs/rust/GIAO_DIEN.md § 3.5).
  // Chrome, Edge: nền "canvas" của lược đồ sáng khác trắng nghĩa là chế độ ép tối đang bật (cách Chrome hướng dẫn).
  var maEp = (function () {
    var e = document.createElement("div");
    e.style.cssText = "display:none;background-color:canvas;color-scheme:light";
    r.appendChild(e);
    var c = getComputedStyle(e).backgroundColor;
    e.remove();
    return /^rgb\(/.test(c) && c !== "rgb(255, 255, 255)" && !matchMedia("(forced-colors: active)").matches;
  })();
  // Night Eye, Midnight Lizard, Dark Mode không có khóa cho trang web; ba tiện ích này ghi dấu trên <html> khi đang tô màu.
  function tienIchEp() {
    return /^(active|passive)$/.test(r.getAttribute("nighteye")) || r.hasAttribute("ml-is-active") || r.hasAttribute("native-dark-active");
  }
  // Màu thật sự dùng cho một lựa chọn. core.js dùng chung hai hàm này.
  window.qmMau = function (chon) {
    if (tienIchEp()) return "dark";
    if (chon !== "auto") return chon;
    return maEp ? "dark" : sunPhase().theme;
  };
  window.qmDatMau = function (mau) {
    r.dataset.mode = mau;
    var m = document.querySelector("meta[name=color-scheme]");
    if (m) m.content = "only " + mau;
  };
  window.qmDatMau(window.qmMau(t));
  new MutationObserver(function () {
    var mau = window.qmMau(r.dataset.theme);
    if (mau === r.dataset.mode) return;
    window.qmDatMau(mau);
    document.dispatchEvent(new Event("qm-ep-mau"));
  }).observe(r, { attributes: true, attributeFilter: ["nighteye", "ml-is-active", "native-dark-active"] });
  r.dataset.fs = f;

  // Màn 1080p, 2K: thẻ "Hướng dẫn và giải nghĩa" mở sẵn thành cột bên phải (nen.css), trừ khi người xem đã gập lại.
  // Mở ngay lúc trình duyệt đọc tới thẻ, trước lần vẽ đầu, để trang không giật. Lịch cần chỗ cho lưới ngày nên chờ tới 2K.
  window.qmGnRong = function () {
    var man = document.body ? document.body.dataset.man : "";
    if (/^(trang-chu|tu-dien|ve|loi)$/.test(man)) return false;
    return matchMedia(man === "lich" ? "(min-width:2200px)" : "(min-width:1600px)").matches;
  };
  var gn = "";
  try { gn = localStorage.getItem("qm-gn"); } catch (e) {}
  if (gn !== "dong" && matchMedia("(min-width:1600px)").matches) {
    var moGn = function () {
      if (document.body && window.qmGnRong()) document.querySelectorAll("details.gn:not([open])").forEach(function (d) { d.open = true; });
    };
    var xem = new MutationObserver(moGn);
    xem.observe(r, { childList: true, subtree: true });
    document.addEventListener("DOMContentLoaded", function () { moGn(); xem.disconnect(); });
  }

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
