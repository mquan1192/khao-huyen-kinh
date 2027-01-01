/* Chạy trong <head>, trước khi vẽ trang.
   1. Đặt giao diện và cỡ chữ (không nháy màu). ?theme=dark|light|auto, ?fs=m|l để chụp ảnh.
      Lựa chọn chung của các trang QHome (cookie qhome_ui, qhome-ui.js) đứng trước lựa chọn cũ nhớ ở trang này.
      "Tự động" theo mặt trời ở TP.HCM: sáng từ lúc mọc tới lúc lặn, tối từ lúc lặn tới sáng hôm sau; không
      theo cài đặt sáng tối của máy. Trình duyệt hay tiện ích ép tối cũng không đổi được. Cùng công thức và tọa độ với web/static/theme-boot.js và qhome.cloud.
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
  var chung = window.qhomeUi.read(), nho = function (k) { try { return localStorage.getItem(k); } catch (e) { return null; } };
  t = q.get("theme") || (chung ? chung.theme : nho("qm-theme"));
  f = q.get("fs") || (chung ? (chung.big ? "l" : "m") : nho("qm-fs"));
  if (t !== "light" && t !== "dark") t = "auto";
  if (f !== "l") f = "m"; // mức Nhỏ của bản cũ cũng về đây
  // Lần trước đã đăng nhập thì giữ chỗ cho chữ cái đầu của tên, không thì cho nút Đăng nhập (nen.css).
  if (nho("qm-qid") === "in") r.dataset.qidCu = "in";
  r.dataset.theme = t;
  r.dataset.js = "1"; // CSS hiện phần cần JavaScript (.can-js) ngay từ lần vẽ đầu, để nội dung không tụt xuống

  // Màu thật sự dùng cho một lựa chọn; core.js dùng chung. Chỉ theo lựa chọn và giờ mặt trời: không dò trình duyệt
  // hay tiện ích có ép tối không (docs/rust/GIAO_DIEN.md § 3.5).
  window.qmMau = function (chon) { return chon === "auto" ? sunPhase().theme : chon; };
  window.qmDatMau = function (mau) {
    r.dataset.mode = mau;
    var m = document.querySelector("meta[name=color-scheme]");
    if (m) m.content = "only " + mau;
  };
  window.qmDatMau(window.qmMau(t));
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
