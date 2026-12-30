/* Hợp tuổi và Nhắc ngày: nhớ biểu mẫu ở máy này (khóa "khk.hoptuoi", "khk.nhacngay"), thêm bớt dòng giỗ và
   ngày tốt, nút tải tệp lịch gửi thẳng biểu mẫu. Tên và ngày chỉ nằm trong thân POST, không trong địa chỉ trang.
   Không có JavaScript thì hai biểu mẫu vẫn gửi được.
   Người đã đăng nhập: Hợp tuổi lấy ngày sinh từ sổ; Nhắc ngày đồng bộ qua tài khoản khi người dùng bật. */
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
  const cap = () => [...new FormData(form)].filter(([k]) => k !== "ma");
  let doi = () => {};
  const luu = () => { store.set(KEY, JSON.stringify(cap())); doi(); };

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
        if (QM.cuaTk("khk.laso")) QM.giuTk(KEY);
      }
    }
    // Lấy ngày sinh của từng người từ sổ của tài khoản.
    if (window.qid) window.qid.then(async (m) => {
      const r = m.signed_in && await QM.so();
      if (!r || !r.ok || !r.so.la_so.length) return;
      $$(".hn-nguoi", form).forEach((nhom, i) => {
        const o = (ma) => form.elements[ma + (i + 1)];
        const nhan = QM.el("label", "nn-lc"), chon = QM.el("select");
        chon.append(new Option("(chọn)", ""), ...r.so.la_so.map((l) => new Option(l.ten, l.id)));
        nhan.append(QM.el("span", "", "Lấy từ sổ"), chon);
        $("legend", nhom).after(nhan);
        chon.addEventListener("change", () => {
          const l = r.so.la_so.find((x) => String(x.id) === chon.value);
          if (!l) return;
          const n = l.nhap;
          QM.giuTk(KEY);
          o("ten").value = l.ten;
          o("lich").value = n.cal === "lunar" ? "am" : "duong";
          o("g").value = n.g;
          for (const k of ["d", "m", "y"]) o(k).value = n[k];
          o("nhuan").checked = !!n.leap;
          o("d").dispatchEvent(new Event("input", { bubbles: true }));
        });
      });
    });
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
  const dienHet = (cu) => {
    dien(cu);
    for (const ma of Object.keys(O)) {
      const cot = O[ma].map((ten) => cu.filter(([k]) => k === ten).map(([, v]) => v));
      const dong = cot[0].map((_, i) => cot.map((c) => c[i])).filter((d) => d.some(Boolean));
      ds(ma).replaceChildren();
      (dong.length ? dong : [[]]).forEach((d) => themDong(ma, d));
    }
  };
  const cu = doc(KEY);
  if (Array.isArray(cu)) dienHet(cu);
  // Mở từ trang Chọn ngày: ?ngay=2027-01-15&viec=Cưới thêm sẵn một dòng ngày tốt.
  const q = new URLSearchParams(location.search);
  const ngay = q.get("ngay");
  const themTuDiaChi = () => {
    if (!/^\d{4}-\d\d-\d\d$/.test(ngay || "") || $$("[name=nngay]", form).some((i) => i.value === ngay)) return;
    const trong = [...ds("ngay").children].find((d) => $$("input", d).every((i) => !i.value));
    if (trong) trong.remove();
    themDong("ngay", [(q.get("viec") || "").slice(0, 60), ngay]);
  };
  themTuDiaChi();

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

  // ---- Nhắc ngày: đồng bộ qua tài khoản ----
  // Khóa KEY + ".cho" có khi máy này còn thay đổi chưa gửi được.
  const tk = $(".nn-tk", form);
  if (!tk || !window.qid) return;
  const CHO = KEY + ".cho", DA_TAT = "Đồng bộ đã tắt. Danh sách trên máy này còn đến khi đăng xuất.";
  let ban = 0, bat = false, hen = 0, dangGui = false, xaSo = null, daGui = "";
  const noi = (chu, nut) => {
    tk.hidden = false;
    $(".nn-tk-msg", tk).textContent = chu;
    $$("[data-tk]", tk).forEach((b) => { b.hidden = !nut.includes(b.dataset.tk); });
  };
  const bong = (o) => JSON.stringify(o);
  const coDong = (o) => o.some(([k, v]) => v && ["gten", "gd", "gm", "nten", "nngay"].includes(k));
  const hoi = (nhac, chu) => { bat = false; xaSo = nhac; noi(chu, ["lay", "day"]); };
  const dangBat = () => { bat = true; noi("Đang đồng bộ. Mọi thay đổi tự lưu vào tài khoản.", ["tat"]); };
  // Dùng danh sách của tài khoản cho máy này.
  const lay = (nhac) => {
    ban = nhac.ban;
    daGui = bong(nhac.o);
    dienHet(nhac.o);
    themTuDiaChi();
    QM.giuTk(KEY);
    store.del(CHO);
    dangBat();
    luu();
  };
  const gui = async () => {
    clearTimeout(hen);
    hen = 0;
    if (dangGui) return;
    dangGui = true;
    const o = cap();
    const r = await QM.so({ viec: "nhac", ban, o });
    dangGui = false;
    if (r.ok) {
      ban = r.so.nhac.ban;
      daGui = bong(o);
      QM.giuTk(KEY);
      if (daGui === bong(cap())) store.del(CHO); else hen = setTimeout(gui, 0);
      dangBat();
      return;
    }
    if (r.ma !== "STALE") { noi(r.loi, [bat ? "tat" : "bat"]); return; }
    const moi = await QM.so();
    if (!moi.ok) noi(moi.loi, []);
    else if (moi.so.nhac) hoi(moi.so.nhac, "Danh sách trong tài khoản vừa đổi trên máy khác. Chọn danh sách muốn giữ.");
    else { ban = 0; bat = false; store.del(CHO); noi(DA_TAT, ["bat"]); }
  };
  doi = () => {
    if (!bat || daGui === bong(cap())) return;
    store.set(CHO, "1");
    clearTimeout(hen);
    hen = setTimeout(gui, 700);
  };
  addEventListener("pagehide", () => { if (hen) gui(); });
  tk.addEventListener("click", async (e) => {
    const b = e.target.closest("[data-tk]");
    if (!b) return;
    const viec = b.dataset.tk;
    if (viec === "lay") lay(xaSo);
    else if (viec === "tat") {
      clearTimeout(hen);
      hen = 0;
      const r = await QM.so({ viec: "bo-nhac" });
      if (!r.ok) { noi(r.loi, ["tat"]); return; }
      bat = false;
      ban = 0;
      QM.giuTk(KEY, false);
      store.del(CHO);
      noi("Đã xóa khỏi tài khoản. Danh sách còn trên máy này.", ["bat"]);
    } else {
      if (viec === "day") ban = xaSo.ban;
      store.set(KEY, bong(cap()));
      gui();
    }
  });
  window.qid.then(async (m) => {
    if (!m.signed_in) return;
    const r = await QM.so();
    if (!r.ok) { noi(r.loi, []); return; }
    const nhac = r.so.nhac, may = doc(KEY);
    if (!nhac) {
      noi(QM.cuaTk(KEY) ? DA_TAT : "Bật để danh sách này có trên mọi máy đã đăng nhập.", ["bat"]);
    } else if (QM.cuaTk(KEY) ? !store.get(CHO) : !may || !coDong(may)) lay(nhac);
    else if (bong(may) === bong(nhac.o)) lay(nhac);
    else hoi(nhac, "Danh sách trên máy này khác danh sách trong tài khoản. Chọn danh sách muốn giữ.");
  });
})();
