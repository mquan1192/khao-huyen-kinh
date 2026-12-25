/* Hợp tuổi và Nhắc ngày: nhớ biểu mẫu ở máy này (khóa "khk.hoptuoi", "khk.nhacngay"), thêm bớt dòng giỗ và
   ngày tốt, nút tải tệp lịch gửi thẳng biểu mẫu. Tên và ngày chỉ nằm trong thân POST, không trong địa chỉ trang.
   Không có JavaScript thì hai biểu mẫu vẫn gửi được. */
"use strict";
(() => {
  const root = document.querySelector(".hn");
  const form = root && root.querySelector(".hn-form");
  if (!form) return;
  const QM = window.QM, { $, $$, store, reduce } = QM;
  root.dataset.js = "1";
  const doc = (k) => { try { return JSON.parse(store.get(k) || "null"); } catch (e) { return null; } };
  const hop = root.classList.contains("ht");
  const KEY = hop ? "khk.hoptuoi" : "khk.nhacngay";
  const luu = () => store.set(KEY, JSON.stringify([...new FormData(form)].filter(([k]) => k !== "ma")));

  // Điền lại các ô đơn (radio, checkbox, chữ, danh sách) từ các cặp (tên, giá trị) đã nhớ.
  const dien = (cap) => {
    const m = new Map(cap);
    for (const i of form.elements) {
      if (!i.name || i.closest(".nn-dong")) continue;
      if (i.type === "checkbox" || i.type === "radio") i.checked = m.get(i.name) === i.value;
      else if (m.has(i.name)) i.value = m.get(i.name);
    }
  };

  // Có kết quả thì trên màn hẹp cuộn tới kết quả.
  document.addEventListener("qm:phan", (e) => {
    if (e.detail.form !== form) return;
    if (e.detail.status === 200) luu();
    if (innerWidth < 1024) e.detail.dest.scrollIntoView({ behavior: reduce.matches ? "auto" : "smooth", block: "start" });
  });

  if (hop) {
    const cu = doc(KEY);
    if (Array.isArray(cu)) dien(cu);
    else {
      // Lần đầu: lấy ngày sinh đã nhập ở Lá số cho người thứ nhất.
      const l = doc("khk.laso");
      if (l && l.d && l.m && l.y) {
        dien([["muc", "cuoi"], ["lich1", l.cal === "lunar" ? "am" : "duong"], ["d1", l.d], ["m1", l.m], ["y1", l.y],
          ...(l.leap ? [["nhuan1", "1"]] : []), ["g1", l.g === "nữ" ? "nữ" : "nam"], ["lich2", "duong"], ["g2", l.g === "nữ" ? "nam" : "nữ"]]);
      }
    }
    return;
  }

  // ---- Nhắc ngày ----
  const TOI_DA = 20;
  const O = { gio: ["gten", "gd", "gm"], ngay: ["nten", "nngay"] };
  const ds = (ma) => $(`[data-nhom=${ma}] .nn-ds`, form);
  const dongBo = (ma) => { $(`[data-them=${ma}]`, form).hidden = ds(ma).children.length >= TOI_DA; };
  const themDong = (ma, gt = []) => {
    if (ds(ma).children.length >= TOI_DA) return null;
    const d = $(`#mau-${ma}`).content.firstElementChild.cloneNode(true);
    O[ma].forEach((ten, i) => { $(`[name=${ten}]`, d).value = gt[i] || ""; });
    QM.oNgay(d);
    ds(ma).append(d);
    dongBo(ma);
    return d;
  };
  const cu = doc(KEY);
  if (Array.isArray(cu)) {
    dien(cu);
    for (const ma of Object.keys(O)) {
      const cot = O[ma].map((ten) => cu.filter(([k]) => k === ten).map(([, v]) => v));
      const dong = cot[0].map((_, i) => cot.map((c) => c[i])).filter((d) => d.some(Boolean));
      if (dong.length) { ds(ma).replaceChildren(); dong.forEach((d) => themDong(ma, d)); }
    }
  }
  // Mở từ trang Chọn ngày: ?ngay=2027-01-15&viec=Cưới thêm sẵn một dòng ngày tốt.
  const q = new URLSearchParams(location.search);
  const ngay = q.get("ngay");
  if (/^\d{4}-\d\d-\d\d$/.test(ngay || "") && !$$("[name=nngay]", form).some((i) => i.value === ngay)) {
    const trong = [...ds("ngay").children].find((d) => $$("input", d).every((i) => !i.value));
    if (trong) trong.remove();
    themDong("ngay", [(q.get("viec") || "").slice(0, 60), ngay]);
  }

  form.addEventListener("click", (e) => {
    const them = e.target.closest("[data-them]");
    if (them) { const d = themDong(them.dataset.them); if (d) $("input", d).focus(); return; }
    const bo = e.target.closest("[data-bo]");
    if (!bo) return;
    const nhom = bo.closest("[data-nhom]"), ma = nhom.dataset.nhom;
    bo.closest(".nn-dong").remove();
    if (!ds(ma).children.length) themDong(ma);
    dongBo(ma);
    $(`[data-them=${ma}]`, form).focus();
    luu();
  });
  form.addEventListener("change", luu);
  // Nút tải: để trình duyệt gửi thẳng biểu mẫu và nhận tệp, không qua fetch của core.js.
  form.addEventListener("submit", (e) => {
    luu();
    if (!e.submitter || !e.submitter.hasAttribute("data-tep")) return;
    e.stopPropagation();
    const ma = window.QM.ma();
    let o = $("[name=ma]", form);
    if (ma && !o) { o = document.createElement("input"); o.type = "hidden"; o.name = "ma"; form.append(o); }
    if (o) o.value = ma;
  });
})();
