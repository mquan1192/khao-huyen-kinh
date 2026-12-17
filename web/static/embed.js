/* Nhúng KHK vào trang khác:
 *   <script src="https://<máy-chủ-KHK>/embed.js" data-mon="tu-vi" async></script>
 * Tùy chọn: data-height="900" (chiều cao ban đầu), data-token="..." (nếu máy chủ đặt KHK_TOKEN;
 * lưu ý mã sẽ nằm trong mã nguồn trang nhúng). Máy chủ phải cho phép trang này qua KHK_FRAME_ANCESTORS.
 */
(function () {
  "use strict";
  var me = document.currentScript;
  if (!me) return;
  var base = new URL(me.src, location.href);
  var src = new URL("./", base); // cùng thư mục với embed.js (hỗ trợ KHK_BASE_PATH)
  src.searchParams.set("embed", "1");
  if (me.dataset.mon) src.searchParams.set("mon", me.dataset.mon);
  if (me.dataset.token) src.searchParams.set("token", me.dataset.token);
  var frame = document.createElement("iframe");
  frame.src = src.toString();
  frame.title = "QMystic · Khảo Huyền Kinh";
  frame.loading = "lazy";
  frame.style.cssText = "width:100%;border:0;display:block;height:" + (parseInt(me.dataset.height, 10) || 900) + "px";
  me.parentNode.insertBefore(frame, me.nextSibling);
  window.addEventListener("message", function (e) {
    if (e.origin !== base.origin || e.source !== frame.contentWindow) return;
    var d = e.data || {};
    if (d.type === "khk:height" && typeof d.height === "number") frame.style.height = Math.max(300, d.height + 8) + "px";
  });
})();
