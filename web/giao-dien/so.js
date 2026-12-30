/* QMystic, trang Sổ của tôi (đi cùng css/so.css): lấy sổ của người đang đăng nhập rồi dựng danh sách từ mẫu
   #so-mau. Mọi chữ người dùng gõ đều ghi bằng textContent. Sổ không giữ lại ở trình duyệt. */
"use strict";
(() => {
  const { $, $$, store } = window.QM;
  const trang = $(".so-trang");
  if (!trang || !window.qid) return;
  const xemDs = $("#so-xem"), ghi = $("#so-ghi"), HIEN = 10;
  const ds = $("#so-ds"), msg = $("#so-msg"), mau = $("#so-mau"), may = $("#so-may"), chac = $("#so-chac");
  const noi = (t) => { msg.textContent = t; };

  // "Nam · 21/04/1990 âm · 14:00"
  function ta(n) {
    const hai = (x) => String(x).padStart(2, "0");
    const am = n.cal !== "lunar" ? "" : n.leap ? " âm, nhuận" : " âm";
    return [n.g === "nữ" ? "Nữ" : "Nam", `${hai(n.d)}/${hai(n.m)}/${n.y}${am}`, n.kg ? "không rõ giờ" : n.t].join(" · ");
  }

  function ve(so) {
    ds.replaceChildren(...so.la_so.map((l) => {
      const li = mau.content.firstElementChild.cloneNode(true);
      $("b", li).textContent = l.ten;
      $("small", li).textContent = ta(l.nhap);
      $("a", li).href = `/la-so?so=${l.id}`;
      const f = $("form", li), xoa = $("[data-xoa]", li);
      $("[data-doi]", li).addEventListener("click", () => {
        f.hidden = !f.hidden;
        if (!f.hidden) { f.elements.ten.value = l.ten; f.elements.ten.select(); }
      });
      f.addEventListener("submit", (e) => { e.preventDefault(); lam({ viec: "doi-ten", id: l.id, ten: f.elements.ten.value }, "Đã đổi tên."); });
      // Bấm Xóa lần đầu thì hỏi lại ngay trên nút.
      xoa.addEventListener("click", () => {
        if (xoa.dataset.xoa) { lam({ viec: "xoa", id: l.id }, "Đã xóa."); return; }
        xoa.dataset.xoa = "1";
        xoa.textContent = "Bấm lần nữa để xóa";
      });
      return li;
    }));
    veXem(so);
    const n = so.nhac;
    $("#so-nhac").hidden = !n;
    if (n) for (const [k, ma] of [["gten", "gio"], ["nngay", "ngay"]]) $(`[data-so=${ma}]`, trang).textContent = n.o.filter(([t, v]) => t === k && v).length;
    const trong = !so.la_so.length;
    $("#so-trong").hidden = !trong;
    $("#so-quan").hidden = trong && !so.lich_su.length && !n;
    chac.hidden = true;
  }

  // "30/12/2026 21:05" theo giờ của máy
  function gio(ms) {
    const d = new Date(ms), hai = (x) => String(x).padStart(2, "0");
    return `${hai(d.getDate())}/${hai(d.getMonth() + 1)}/${d.getFullYear()} ${hai(d.getHours())}:${hai(d.getMinutes())}`;
  }

  function veXem(so) {
    $("#so-lich-su").hidden = false;
    ghi.checked = so.ghi_lich_su;
    const co = so.lich_su.length > 0;
    $("#so-xem-trong").hidden = co;
    $("[data-xoa-xem]", trang).hidden = !co;
    $("[data-xem-het]", trang).hidden = so.lich_su.length <= HIEN;
    xemDs.replaceChildren(...so.lich_su.flatMap((x, i) => {
      const muc = $(`[data-muc="${x.muc}"]`, $("#so-muc").content);
      if (!muc) return [];
      const li = document.createElement("li"), a = muc.cloneNode(true), t = document.createElement("time");
      const l = so.la_so.find((s) => s.id === x.la_so);
      if (l) {
        const ten = document.createElement("span");
        ten.translate = false;
        ten.textContent = " · " + l.ten;
        a.append(ten);
        a.href = `/la-so?so=${l.id}`;
      }
      t.dateTime = new Date(x.luc).toISOString();
      t.textContent = gio(x.luc);
      li.hidden = i >= HIEN;
      li.append(a, t);
      return [li];
    }));
  }

  async function lam(viec, xong) {
    trang.setAttribute("aria-busy", "true");
    const r = await window.QM.so(viec);
    trang.removeAttribute("aria-busy");
    if (r.ok) ve(r.so);
    noi(r.ok ? xong : r.loi);
    return r.ok;
  }

  // Lá số còn nhớ trên máy từ lúc chưa đăng nhập: hỏi một lần, không tự đưa lên.
  function hoi(so) {
    let cu = null;
    try { cu = JSON.parse(store.get("khk.laso")); } catch (e) { cu = null; }
    if (!cu || !cu.y || window.QM.cuaTk("khk.laso") || store.get("qm-so-hoi")) return;
    if (so.la_so.some((l) => ta(l.nhap) === ta({ ...cu, leap: cu.cal === "lunar" && cu.leap }))) return;
    const nhap = {};
    for (const k of ["cal", "d", "m", "y", "t", "g", "late"]) if (cu[k]) nhap[k] = String(cu[k]);
    if (cu.leap) nhap.leap = "1";
    if (cu.kg) nhap.kg = "1";
    $(".so-cu", may).textContent = ta(cu);
    may.hidden = false;
    const thoi = () => { store.set("qm-so-hoi", "1"); may.hidden = true; };
    $("[data-thoi]", may).addEventListener("click", thoi);
    $("form", may).addEventListener("submit", async (e) => {
      e.preventDefault();
      if (await lam({ viec: "luu", ten: e.target.elements.ten.value, nhap }, "Đã lưu vào sổ.")) thoi();
    });
  }

  ghi.addEventListener("change", async () => {
    const bat = ghi.checked;
    if (!(await lam({ viec: "ghi-lich-su", bat }, bat ? "Đã bật lịch sử xem." : "Đã tắt lịch sử xem."))) ghi.checked = !bat;
  });
  $("[data-xoa-xem]", trang).addEventListener("click", () => lam({ viec: "xoa-lich-su" }, "Đã xóa lịch sử xem."));
  $("[data-xem-het]", trang).addEventListener("click", (e) => { $$("li", xemDs).forEach((li) => { li.hidden = false; }); e.currentTarget.hidden = true; });
  $("[data-het]", trang).addEventListener("click", () => { chac.hidden = false; $("[data-chac]", chac).focus(); });
  $("[data-thoi]", chac).addEventListener("click", () => { chac.hidden = true; });
  $("[data-chac]", chac).addEventListener("click", () => lam({ viec: "xoa-het" }, "Đã xóa hết sổ."));

  window.qid.then(async (m) => {
    if (!m.signed_in) return;
    const r = await window.QM.so();
    if (!r.ok) { noi(r.loi); return; }
    ve(r.so);
    hoi(r.so);
  });
})();
