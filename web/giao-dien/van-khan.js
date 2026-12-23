/* Văn khấn: danh sách (lọc theo nhóm) và trang một lễ: chia ba phần (bài khấn, sắm lễ, trình tự), điền tên
   và nơi ở ngay trên trang, đọc khi khấn toàn màn hình, tải file .md, in. Tên người khấn, nơi ở, họ, người
   được cúng chỉ lưu ở trình duyệt (khóa "khk.vk.<trường>" như bản cũ) và không gửi lên máy chủ. */
"use strict";
(() => {
  const root = document.querySelector(".vk");
  if (!root) return;
  const { $, $$, el, store, reduce } = window.QM;
  root.dataset.js = "1";
  const KEY = "khk.vk.";
  const lay = (k) => store.get(KEY + k) || "";
  const phat = () => store.get(KEY + "phat") !== "0";

  // ---- danh sách: nút nhóm ----
  const nhom = $(".vk-nhom", root);
  if (nhom) {
    const ap = (k) => {
      for (const b of $$("button", nhom)) b.setAttribute("aria-pressed", String(b.dataset.nhom === k));
      for (const s of $$(".vk-nhom-muc", root)) { if (s.dataset.nhom === k) s.removeAttribute("data-an"); else s.setAttribute("data-an", "1"); }
    };
    nhom.addEventListener("click", (e) => { const b = e.target.closest("button[data-nhom]"); if (b) ap(b.dataset.nhom); });
    // Đã chọn không có câu Nam mô thì các liên kết mở lễ mang theo lựa chọn đó.
    if (!phat()) for (const a of $$("a.vk-le", root)) a.href += "&phat=0";
    return;
  }

  // ---- một lễ ----
  const bai = root.dataset.bai;
  if (!bai) return;
  // Chưa có tham số phat trên địa chỉ mà máy đã chọn "Không": mở lại với lựa chọn đó.
  const q = new URLSearchParams(location.search);
  if (!q.has("phat") && !phat() && root.dataset.phat === "1") { q.set("phat", "0"); location.replace(location.pathname + "?" + q); return; }
  for (const a of $$(".vk-phat a[data-phat]", root)) a.addEventListener("click", () => store.set(KEY + "phat", a.dataset.phat));

  const chuyen = $(".vk-tab", root);
  const phan = $$(".vk-phan", root);
  const hienPhan = (k) => {
    for (const p of phan) p.hidden = p.dataset.p !== k;
    for (const b of $$("button", chuyen)) { const la = b.dataset.phan === k; b.setAttribute("aria-selected", String(la)); b.tabIndex = la ? 0 : -1; }
  };
  chuyen.addEventListener("click", (e) => { const b = e.target.closest("button[data-phan]"); if (b) hienPhan(b.dataset.phan); });
  // Phím mũi tên, Home, End chuyển phần như mọi hàng thẻ.
  chuyen.addEventListener("keydown", (e) => {
    const ds = $$("button", chuyen), i = ds.indexOf(document.activeElement);
    const j = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: ds.length - 1 }[e.key];
    if (i < 0 || j === undefined) return;
    e.preventDefault();
    const b = ds[(j + ds.length) % ds.length];
    hienPhan(b.dataset.phan);
    b.focus();
  });
  hienPhan("bai");

  // Chỗ trống {tin_chu}... trong bài khấn: điền từ máy này, gõ tới đâu điền tới đó.
  const dien = () => {
    for (const s of $$(".vk-cho", root)) {
      const v = lay(s.dataset.k).trim();
      s.textContent = v || "……";
      s.classList.toggle("co", !!v);
    }
  };
  for (const i of $$(".vk-truong input[data-k]", root)) {
    i.value = lay(i.dataset.k);
    i.addEventListener("input", () => { store.set(KEY + i.dataset.k, i.value); dien(); });
  }
  dien();

  // Đọc khi khấn: toàn màn hình, chữ rất to, giữ màn hình sáng nếu trình duyệt cho.
  const hop = $("#vk-doc");
  let khoa = null;
  const dongDoc = () => { if (hop.open) hop.close(); };
  hop.addEventListener("close", () => { if (khoa) { khoa.release().catch(() => {}); khoa = null; } });
  hop.addEventListener("click", (e) => { if (e.target.closest("[data-dong]")) dongDoc(); });
  root.addEventListener("click", async (e) => {
    const nut = e.target.closest("[data-doc]");
    if (nut) {
      const bv = nut.closest(".vk-bai");
      $("#vk-doc-ten").textContent = $(".vk-h2", bv).textContent;
      const chu = $("#vk-doc-chu");
      chu.replaceChildren(...$$(".vk-loi p", bv).map((p) => p.cloneNode(true)));
      hop.showModal();
      try { if ("wakeLock" in navigator) khoa = await navigator.wakeLock.request("screen"); } catch (x) { khoa = null; }
      return;
    }
    if (e.target.closest("[data-md]")) taiMd();
    if (e.target.closest("[data-in]")) { for (const p of phan) p.hidden = false; addEventListener("afterprint", () => hienPhan(($("button[aria-selected=true]", chuyen) || {}).dataset?.phan || "bai"), { once: true }); print(); }
  });

  // Markdown từ chính nội dung đang hiện (đã điền tên).
  const text = (n) => n.textContent.replace(/\s+/g, " ").trim();
  function md() {
    const L = [`# ${text($(".vk-ten", root))}`, "", `Ngày cúng: ${root.dataset.ngay.split("-").reverse().join("/")} dương lịch. ${text($(".vk-am", root))}.`, "", text($(".vk-khi", root)), ""];
    for (const b of $$(".vk-bai", root)) {
      L.push(`## ${text($(".vk-h2", b))}`, "");
      const nk = $(".vk-bai-dau small", b);
      if (nk) L.push(`*${text(nk)}*`, "");
      for (const p of $$(".vk-loi p", b)) L.push(text(p), "");
    }
    const sam = $(".vk-phan[data-p=sam]", root);
    L.push("## Sắm lễ", "");
    for (const li of $$(".vk-the > .vk-ul > li", sam)) L.push(`- ${text(li)}`);
    for (const m of $$(".vk-mien", sam)) {
      const t = $("h3, summary", m);
      L.push("", `**${text(t)}**`, "", ...$$("li", m).map((li) => `- ${text(li)}`));
    }
    L.push("", "## Trình tự", "", ...$$(".vk-phan[data-p=trinh] li", root).map((li, i) => `${i + 1}. ${text(li)}`), "");
    L.push("## Nguồn", "", ...$$(".vk-nguon li", root).map((li) => { const a = $("a", li); return `- ${text(li).replace(/ ↗$/, "")}${a ? ` (${a.href})` : ""}`; }), "",
      "Bản phổ thông QMystic soạn lại theo khung chung của các bản đã so. Nhà có lệ riêng thì theo lệ nhà.", "");
    return L.join("\n");
  }
  function taiMd() {
    const url = URL.createObjectURL(new Blob([md()], { type: "text/markdown;charset=utf-8" }));
    const a = el("a");
    a.href = url; a.download = `van-khan-${bai}-${root.dataset.ngay}.md`; a.hidden = true;
    document.body.append(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 4000);
  }
})();
