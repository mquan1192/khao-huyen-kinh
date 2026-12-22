/* Phong thủy (/phong-thuy): phần tương tác của trang dựng sẵn ở máy chủ. Đi cùng css/phong-thuy.css.
   - Nhớ lựa chọn trên máy này như bản cũ (localStorage khk.pt.flow, khk.pt.tlb_*), điền lại biểu mẫu khi mở trang.
   - Đổi một ô thì gửi lại biểu mẫu (POST /phan/phong-thuy, qua QM.sendForm của core.js) sau một nhịp ngắn; cùng
     một biểu mẫu thì dùng lại đoạn cũ, không hỏi lại máy chủ (máy chủ giới hạn số phép tính mỗi phút).
   - Đoạn trả về có các phần data-o="<chỗ>": chuyển từng phần vào chỗ #pt-o-<chỗ> trong năm bước.
   - Vòng la bàn quay theo số độ ngay khi gõ; nhãn sao của tám phương lấy từ đoạn kết quả.
   - Đang chọn nhà: tối đa 3 căn; căn đang điền dùng các ô trên trang, các căn khác gửi bằng ô ẩn.
   - Cụm nút .sub chọn tấm: tấm mới trượt vào theo hướng của nút (phải hay trái), giảm chuyển động thì đổi ngay.
   Không có JavaScript thì biểu mẫu vẫn gửi thẳng và máy chủ trả cả trang có kết quả. */
"use strict";
(() => {
  const QM = window.QM;
  const form = document.getElementById("pt-form");
  if (!QM || !form) return;
  const { $, $$, store, el } = QM;
  const kq = $("#pt-kq");
  const thuocForm = $("#pt-thuoc");
  const KEY = "khk.pt.";
  const CUNG = ["坎", "艮", "震", "巽", "離", "坤", "兌", "乾"];
  const reduce = () => QM.reduce.matches;

  // ---------- Trạng thái (cùng dạng với bản cũ để người dùng giữ được dữ liệu) ----------
  const canMoi = (huong) => ({ kieu: "nha", lay: "cua", ban_cong: "", huong, cua: "", bep: "", phong: "", xay: "", the_dat: [], noi_hinh: [], the_nuoc: [] });
  function napState() {
    let s = null;
    try { s = JSON.parse(store.get(KEY + "flow") || "null"); } catch (e) { s = null; }
    if (!s || !Array.isArray(s.can) || !s.can.length || !Array.isArray(s.nguoi) || !s.nguoi.length) {
      const c = canMoi(Number(store.get(KEY + "huong") || "180") || 0);
      c.the_dat = (store.get(KEY + "dat") || "").split(",").filter(Boolean);
      s = { mode: "o", nguoi: [{ nam: store.get(KEY + "sinh") || "", gioi: store.get(KEY + "gioi") || "nam" }], can: [c], i: 0 };
    }
    s.mode = s.mode === "chon" ? "chon" : "o";
    s.nguoi = s.nguoi.slice(0, 2);
    s.can = s.can.slice(0, 3);
    s.i = Math.min(Math.max(0, s.i | 0), s.can.length - 1);
    if (s.mode === "o") s.i = 0;
    for (const c of s.can) {
      if (c.kieu !== "cc") c.kieu = "nha";
      if (c.lay !== "ban_cong") c.lay = "cua";
      if (c.ban_cong === undefined || (c.ban_cong !== "" && !Number.isFinite(Number(c.ban_cong)))) c.ban_cong = "";
      if (c.lay === "ban_cong" && c.ban_cong === "") c.lay = "cua";
      if (!(Number.isInteger(c.xay) && c.xay >= 1504 && c.xay <= 2400)) c.xay = "";
      for (const k of ["the_dat", "noi_hinh", "the_nuoc"]) if (!Array.isArray(c[k])) c[k] = [];
      if (!Number.isFinite(Number(c.huong))) c.huong = 180;
    }
    return s;
  }
  const S = napState();
  const luu = () => store.set(KEY + "flow", JSON.stringify(S));
  const can = () => S.can[S.i];
  const laBanCong = (c) => c.kieu === "cc" && c.lay === "ban_cong";

  // Ô của căn đang điền: tên gốc (sau "c1_") giữ trong data-base để đổi số căn.
  const oCan = $$("[name]", form).filter((x) => /^c\d+_/.test(x.name));
  for (const x of oCan) x.dataset.base = x.name.replace(/^c\d+_/, "");
  const o = (base) => oCan.filter((x) => x.dataset.base === base);
  const NHOM = { the_dat: "dat", noi_hinh: "noi", the_nuoc: "nuoc" };

  function canVaoO() {
    const c = can(), n = S.i + 1;
    for (const x of oCan) x.name = `c${n}_${x.dataset.base}`;
    for (const x of o("kieu")) x.checked = x.value === c.kieu;
    for (const x of o("lay")) x.checked = x.value === c.lay;
    for (const k of ["huong", "ban_cong", "cua", "bep", "phong", "xay"]) for (const x of o(k)) x.value = c[k] === "" ? "" : String(c[k]);
    for (const [k, b] of Object.entries(NHOM)) for (const x of o(b)) x.checked = c[k].includes(x.value);
  }
  function oVaoCan() {
    const c = can();
    c.kieu = (o("kieu").find((x) => x.checked) || {}).value === "cc" ? "cc" : "nha";
    c.lay = (o("lay").find((x) => x.checked) || {}).value === "ban_cong" ? "ban_cong" : "cua";
    const so = (k) => { const v = o(k)[0].value; return v !== "" && Number.isFinite(Number(v)) ? Number(v) : ""; };
    c.huong = so("huong") === "" ? c.huong : ((so("huong") % 360) + 360) % 360;
    const bc = so("ban_cong");
    c.ban_cong = bc !== "" && bc >= 0 && bc < 360 ? bc : "";
    for (const k of ["cua", "bep", "phong"]) c[k] = o(k)[0].value;
    if (c.kieu === "cc") c.cua = "";
    const y = so("xay");
    c.xay = Number.isInteger(y) && y >= 1504 && y <= 2400 ? y : "";
    for (const [k, b] of Object.entries(NHOM)) c[k] = o(b).filter((x) => x.checked).map((x) => x.value);
  }
  // Các căn khác (đang chọn nhà) đi bằng ô ẩn.
  function oAn() {
    const box = $("#pt-an");
    const them = (name, value) => { const i = el("input"); i.type = "hidden"; i.name = name; i.value = value; box.append(i); };
    box.replaceChildren();
    form.elements.can.value = String(S.i + 1);
    form.elements.so_can.value = String(S.mode === "chon" ? S.can.length : 1);
    if (S.mode !== "chon") return;
    S.can.forEach((c, j) => {
      if (j === S.i) return;
      const p = `c${j + 1}_`;
      for (const k of ["kieu", "lay", "huong", "ban_cong", "cua", "bep", "phong", "xay"]) them(p + k, c[k] === "" ? "" : String(c[k]));
      for (const [k, b] of Object.entries(NHOM)) for (const v of c[k]) them(p + b, v);
    });
  }

  // ---------- Người ở ----------
  const ng2 = $("#pt-ng2");
  function nguoiVaoO() {
    S.nguoi.forEach((p, i) => {
      const n = i + 1;
      form.elements[`nam${n}`].value = p.nam || "";
      for (const r of $$(`[name=gioi${n}]`, form)) r.checked = r.value === (p.gioi === "nu" ? "nu" : "nam");
    });
    const hai = S.nguoi.length > 1;
    ng2.hidden = !hai; ng2.disabled = !hai;
    $("[data-pt=them-nguoi]", form).hidden = hai;
    $("[data-pt=bo-nguoi]", form).hidden = !hai;
  }
  function oVaoNguoi() {
    S.nguoi.forEach((p, i) => {
      const n = i + 1;
      p.nam = form.elements[`nam${n}`].value.trim();
      p.gioi = ($$(`[name=gioi${n}]`, form).find((r) => r.checked) || {}).value === "nu" ? "nu" : "nam";
    });
  }

  // ---------- Chọn nhà: thanh căn ----------
  const canBar = $(".pt-can-bar", form);
  const dang = $(".pt-dang", form);
  function veCanBar() {
    const chon = S.mode === "chon";
    canBar.hidden = !chon;
    dang.hidden = !chon;
    dang.textContent = `Đang điền cho căn ${S.i + 1}`;
    if (!chon) return canBar.replaceChildren();
    const nut = (txt, fn, cls, on) => {
      const b = el("button", cls, txt); b.type = "button";
      if (on !== undefined) b.setAttribute("aria-pressed", String(on));
      b.addEventListener("click", fn);
      return b;
    };
    const kids = S.can.map((_, j) => nut(`Căn ${j + 1}`, () => doiCan(j), null, j === S.i));
    if (S.can.length < 3) kids.push(nut("+ Thêm căn", () => {
      oVaoCan();
      const c = can(), m = canMoi(c.huong);
      Object.assign(m, { kieu: c.kieu, lay: c.lay, ban_cong: c.ban_cong });
      S.can.push(m); doiCan(S.can.length - 1);
    }, "pt-can-them"));
    if (S.can.length > 1) kids.push(nut(`Bỏ căn ${S.i + 1}`, () => {
      S.can.splice(S.i, 1); S.i = Math.max(0, S.i - 1); canVaoO(); capNhat(0);
    }, "pt-can-bo"));
    canBar.replaceChildren(...kids);
  }
  function doiCan(j) {
    oVaoCan();
    S.i = j;
    canVaoO();
    capNhat(0);
  }

  // ---------- Vòng la bàn ----------
  const vong = $(".pt-ring", form);
  const kim = vong && $(".pt-kim", vong);
  const sonG = vong ? $$(".pt-son", vong) : [];
  const range = $(".pt-range", form);
  if (range) range.hidden = false;
  const oChinh = () => o(laBanCong(can()) && can().ban_cong !== "" ? "ban_cong" : "huong")[0];
  function quay(d) {
    if (!kim) return;
    d = ((d % 360) + 360) % 360;
    kim.style.setProperty("--rot", d + "deg");
    const k = (d) => Math.floor((((d - 337.5) % 360) + 360) % 360 / 15);
    const h = k(d), t = k((d + 180) % 360);
    sonG.forEach((g, i) => { g.classList.toggle("on-h", i === h); g.classList.toggle("on-t", i === t); });
    if (range && document.activeElement !== range) range.value = String(d);
  }
  function quayTheoO() { const v = Number(oChinh().value); if (oChinh().value !== "" && Number.isFinite(v)) quay(v); }
  if (range) range.addEventListener("input", () => { const x = oChinh(); x.value = range.value; quay(Number(range.value)); oVaoCan(); capNhat(700); });

  // La bàn điện thoại (nếu máy có). Lấy trung bình vài giây, vẫn nên đo lại bằng la bàn thật.
  const comp = $(".pt-comp", form);
  if (comp && "DeviceOrientationEvent" in window && matchMedia("(pointer: coarse)").matches) {
    comp.hidden = false;
    const note = $(".pt-comp-note", comp);
    $("[data-pt=la-ban]", comp).addEventListener("click", async () => {
      try {
        if (typeof DeviceOrientationEvent.requestPermission === "function" && (await DeviceOrientationEvent.requestPermission()) !== "granted") {
          note.textContent = "Máy chưa cho phép đọc la bàn."; return;
        }
      } catch (e) { note.textContent = "Máy chưa cho phép đọc la bàn."; return; }
      note.textContent = "Giữ máy nằm ngang, đầu máy chỉ ra cửa…";
      let sx = 0, sy = 0, n = 0;
      const ev = "ondeviceorientationabsolute" in window ? "deviceorientationabsolute" : "deviceorientation";
      const on = (e) => {
        const deg = typeof e.webkitCompassHeading === "number" ? e.webkitCompassHeading : e.absolute && e.alpha !== null ? 360 - e.alpha : null;
        if (deg === null) return;
        sx += Math.cos(deg * Math.PI / 180); sy += Math.sin(deg * Math.PI / 180); n++;
      };
      window.addEventListener(ev, on);
      setTimeout(() => {
        window.removeEventListener(ev, on);
        if (!n) { note.textContent = "Máy này không đọc được la bàn. Gõ số đo bằng tay."; return; }
        const deg = Math.round((((Math.atan2(sy, sx) * 180 / Math.PI) + 360) % 360) * 2) / 2;
        note.textContent = `Điện thoại đọc được ${String(deg).replace(".", ",")}°. Số từ điện thoại có thể lệch vài độ, nên đo lại bằng la bàn thật.`;
        oChinh().value = String(deg); quay(deg); oVaoCan(); capNhat(0);
      }, 2500);
    });
  }

  // ---------- Năm bước (details) ----------
  const buoc = $$(".pt-buoc", form);
  function moBuoc(n, cuon) {
    for (const d of buoc) d.open = d.dataset.buoc === String(n);
    const d = buoc[n - 1];
    if (cuon && d) d.scrollIntoView({ block: "start", behavior: reduce() ? "auto" : "smooth" });
  }
  for (const b of $$("[data-tiep]", form)) { b.hidden = false; b.addEventListener("click", () => moBuoc(Number(b.dataset.tiep), true)); }

  // ---------- Cụm nút chọn tấm ----------
  const chonTam = {}; // tên cụm → tấm đang chọn (giữ qua các lần dựng lại)
  function tabs(root) {
    for (const t of $$(".pt-tabs", root)) {
      if (t.dataset.san) continue;
      t.dataset.san = "1";
      const bar = t.firstElementChild, nut = $$("button[data-k]", bar);
      const tam = [...t.children].filter((x) => x.classList.contains("pt-tam"));
      const ten = (t.closest("[data-o]") ? t.closest("[data-o]").dataset.o : t.closest("[data-buoc]").dataset.buoc) + ":" + bar.getAttribute("aria-label");
      const co = (k) => nut.some((b) => b.dataset.k === k);
      let cur = co(chonTam[ten]) ? chonTam[ten] : (nut.find((b) => b.getAttribute("aria-pressed") === "true") || nut[0]).dataset.k;
      const ve = () => {
        for (const b of nut) b.setAttribute("aria-pressed", String(b.dataset.k === cur));
        for (const p of tam) p.hidden = p.dataset.tam !== cur;
      };
      bar.hidden = false;
      ve();
      t.chon = (k) => {
        if (!co(k) || k === cur) return;
        const dir = nut.findIndex((b) => b.dataset.k === k) - nut.findIndex((b) => b.dataset.k === cur);
        cur = k; chonTam[ten] = k; ve();
        const p = tam.find((x) => x.dataset.tam === k);
        if (p && !reduce()) { p.classList.remove("vao-phai", "vao-trai"); void p.offsetWidth; p.classList.add(dir > 0 ? "vao-phai" : "vao-trai"); }
      };
      bar.addEventListener("click", (e) => { const b = e.target.closest("button[data-k]"); if (b) t.chon(b.dataset.k); });
    }
  }
  tabs(form);

  // ---------- Đếm điều đã chọn, câu bồi bổ liên quan ----------
  const boiTam = $(".pt-boi-tam", form);
  function dem() {
    const c = can();
    for (const g of $$(".pt-g", form)) {
      if (g.classList.contains("pt-boi-g")) continue;
      const ins = $$("input[type=checkbox]", g), k = ins.filter((x) => x.checked).length;
      $(".pt-count", g).textContent = k ? `đã chọn ${k}` : `${ins.length} điều`;
    }
    for (const [k, b] of Object.entries(NHOM)) {
      const d = $(`.pt-dem[data-dem=${b}]`, form);
      if (d) d.textContent = c[k].length ? String(c[k].length) : "";
    }
    if (!boiTam) return;
    const chon = new Set(c.the_dat), nuoc = new Set(c.the_nuoc);
    const lq = (li) => (li.dataset.dat || "").split(" ").some((x) => chon.has(x)) || (li.dataset.nuoc || "").split(" ").some((x) => nuoc.has(x));
    let tong = 0;
    for (const g of $$(".pt-boi-g", boiTam)) {
      const ul = $("ul", g), li = $$("li.pt-boi", ul);
      const hit = li.filter(lq);
      tong += hit.length;
      for (const x of li) { const on = hit.includes(x); x.classList.toggle("hit", on); $(".pt-lq", x).hidden = !on; }
      ul.append(...hit, ...li.filter((x) => !hit.includes(x)));
      const n = $(".pt-count", g);
      n.textContent = hit.length ? `${hit.length} câu liên quan` : `${n.dataset.tong} câu`;
      if (hit.length) g.open = true;
    }
    const d = $(".pt-dem[data-dem=boi]", form);
    if (d) d.textContent = tong ? String(tong) : "";
  }

  // ---------- Gửi biểu mẫu, chuyển đoạn kết quả vào chỗ ----------
  const nho = new Map();
  let cuoi = "", hen = 0;
  const than = () => new URLSearchParams(new FormData(form)).toString();
  // Năm đang gõ dở (1 đến 3 chữ số) thì chưa gửi.
  const doDang = () => ["nam1", "nam2", "nam_xem"].some((k) => {
    const x = form.elements[k];
    return x && !x.disabled && /^\d{1,3}$/.test(x.value.trim());
  }) || /^\d{1,3}$/.test(o("xay")[0].value.trim());
  function gui() {
    clearTimeout(hen);
    if (doDang()) return;
    const b = than();
    if (b === cuoi) return;
    cuoi = b;
    if (nho.has(b)) { kq.innerHTML = nho.get(b); chuyen(); return; }
    kq.dataset.than = b;
    QM.sendForm(form);
  }
  function capNhat(ms) {
    luu(); oAn(); veCanBar(); dem(); quayTheoO();
    clearTimeout(hen);
    hen = setTimeout(gui, ms);
  }
  function chuyen() {
    const phan = $$(":scope > [data-o]", kq);
    if (!phan.length) return;
    for (const p of phan) {
      const cho = $("#pt-o-" + p.dataset.o);
      if (!cho) { if (p.dataset.o === "sao") nhanSao(p); p.remove(); continue; }
      const mo = $$("details", cho).map((d) => d.open);
      cho.replaceChildren(...p.childNodes);
      const moi = $$("details", cho);
      if (moi.length === mo.length) moi.forEach((d, i) => { d.open = mo[i]; });
      tabs(cho);
      p.remove();
    }
  }
  // Tên sao tám phương: tô vòng la bàn, thêm vào ô chọn phương.
  function nhanSao(ul) {
    const sao = {};
    for (const li of $$("li", ul)) sao[li.dataset.q] = { vi: li.textContent, tot: li.dataset.tot === "1" };
    const co = Object.keys(sao).length > 0;
    // Tấm Cửa, phòng, bếp: điền sẵn cung mệnh của người chủ (phương Phục Vị) khi chưa tự chọn.
    const menh = $("[name=b_menh]"), pv = $$("li", ul).find((li) => li.textContent.startsWith("Phục Vị"));
    if (menh && pv && !menh.dataset.tay) menh.value = pv.dataset.q;
    for (const g of sonG) { const x = sao[g.dataset.que]; g.classList.toggle("g-tot", co && !!x && x.tot); g.classList.toggle("g-xau", co && !!x && !x.tot); }
    for (const s of $$("select[data-pt-phuong]", form)) for (const op of $$("option[data-chu]", s)) {
      const x = sao[op.value];
      op.textContent = op.dataset.chu + (x ? ` · ${x.vi}` : "");
    }
  }
  document.addEventListener("qm:phan", (e) => {
    const { form: f, dest, status } = e.detail || {};
    if (f === form && dest === kq) {
      if (status === 200 && kq.dataset.than) { if (nho.size > 100) nho.clear(); nho.set(kq.dataset.than, kq.innerHTML); }
      if (status !== 200) cuoi = "";
      chuyen();
    }
  });

  // ---------- Sự kiện của biểu mẫu ----------
  form.addEventListener("input", (e) => {
    const t = e.target;
    if (t === range) return;
    if (/^nam\d$|^gioi\d$/.test(t.name)) oVaoNguoi();
    else if (t.dataset.base) oVaoCan();
    if (t === oChinh()) quayTheoO();
    const go = t.type === "number" || t.type === "text" ? 450 : 250;
    capNhat(go);
  });
  form.addEventListener("change", (e) => {
    const t = e.target;
    if (t.name === "che_do") {
      S.mode = t.value === "chon" ? "chon" : "o";
      if (S.mode === "o") { oVaoCan(); S.i = 0; canVaoO(); }
      return capNhat(0);
    }
    if (t.dataset.base === "kieu" || t.dataset.base === "lay") {
      oVaoCan();
      const c = can();
      // Lần đầu chọn ban công: tạm lấy phía đối diện cửa căn hộ, rồi đo lại.
      if (c.kieu === "cc" && c.lay === "ban_cong" && c.ban_cong === "") { c.ban_cong = (Number(c.huong) + 180) % 360; o("ban_cong")[0].value = String(c.ban_cong); }
      if (c.kieu === "cc") o("cua")[0].value = "";
      oVaoCan();
      return capNhat(0);
    }
    if (t === range) return capNhat(0);
  });
  form.addEventListener("click", (e) => {
    const b = e.target.closest("[data-pt], [data-nam]");
    if (!b) return;
    if (b.dataset.nam) {
      const x = form.elements.nam_xem, y = Number(x.value || new Date().getFullYear()) + Number(b.dataset.nam);
      x.value = String(y); return capNhat(0);
    }
    const k = b.dataset.pt;
    if (k === "them-nguoi") { S.nguoi.push({ nam: "", gioi: S.nguoi[0].gioi === "nam" ? "nu" : "nam" }); nguoiVaoO(); capNhat(0); }
    else if (k === "bo-nguoi") { S.nguoi.length = 1; nguoiVaoO(); capNhat(0); }
    else if (k === "mo-5") { e.preventDefault(); moBuoc(5, true); }
    else if (k === "toi") { e.preventDefault(); toiDong(b.getAttribute("href").slice(1)); }
    else if (k === "md") taiMd(b);
    else if (k === "in") inTo();
  });
  // Mở bước 5 ở đúng nhóm và đúng dòng.
  function toiDong(id) {
    moBuoc(5, false);
    const row = document.getElementById(id);
    if (!row) return;
    for (let p = row.parentElement; p && p !== form; p = p.parentElement) {
      if (p.tagName === "DETAILS") p.open = true;
      if (p.classList.contains("pt-tam")) { const t = p.parentElement; if (t.chon) t.chon(p.dataset.tam); }
    }
    row.open = true;
    row.scrollIntoView({ block: "start", behavior: reduce() ? "auto" : "smooth" });
  }

  // ---------- Lưu: tệp .md và bản in (máy chủ dựng sẵn trong đoạn kết quả) ----------
  function taiMd(b) {
    const tpl = $("template.pt-md", form);
    if (!tpl) return;
    const url = URL.createObjectURL(new Blob([tpl.content.textContent], { type: "text/markdown;charset=utf-8" }));
    const name = `khk-phong-thuy-${new Date().toISOString().slice(0, 10)}.md`;
    const a = el("a"); a.href = url; a.download = name; a.hidden = true;
    document.body.append(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 4000);
    const msg = b.parentElement.querySelector("[role=status]");
    if (msg) msg.textContent = `Đã tải ${name}`;
  }
  function inTo() {
    const tpl = $("template.pt-in-t", form);
    if (!tpl) return;
    for (const x of $$("body > .pt-in")) x.remove();
    const to = tpl.content.firstElementChild.cloneNode(true);
    document.body.append(to);
    document.body.classList.add("pt-printing");
    const xong = () => { to.remove(); document.body.classList.remove("pt-printing"); removeEventListener("afterprint", xong); };
    addEventListener("afterprint", xong);
    print();
  }

  // ---------- Thước cửa ----------
  if (thuocForm) {
    const tf = (n) => $$(`[name=${n}][form=pt-thuoc]`);
    const don = store.get(KEY + "tlb_don") === "tac" ? "tac" : "cm";
    for (const r of tf("don")) r.checked = r.value === don;
    tf("so")[0].value = store.get(KEY + "tlb_so") || "";
    tf("tho")[0].value = store.get(KEY + "tlb_tho") || "";
    let tm = 0;
    const guiThuoc = () => {
      store.set(KEY + "tlb_don", (tf("don").find((r) => r.checked) || {}).value || "cm");
      store.set(KEY + "tlb_so", tf("so")[0].value);
      store.set(KEY + "tlb_tho", tf("tho")[0].value);
      clearTimeout(tm);
      tm = setTimeout(() => QM.sendForm(thuocForm), 400);
    };
    for (const x of [...tf("don"), ...tf("so"), ...tf("tho")]) x.addEventListener("input", guiThuoc);
    if (tf("so")[0].value) guiThuoc();
  }

  // ---------- Cửa, phòng, bếp ----------
  const oMenh = $("[name=b_menh]");
  if (oMenh) oMenh.addEventListener("input", () => { oMenh.dataset.tay = "1"; });

  // ---------- Mở trang ----------
  for (const b of $$(".pt-gui")) b.hidden = true;
  for (const b of $$("[data-nam]", form)) b.hidden = false;
  for (const r of $$("[name=che_do]", form)) r.checked = r.value === S.mode;
  nguoiVaoO();
  canVaoO();
  // Lần đầu (chưa có năm sinh) mở bước 1; đã điền rồi thì mở thẳng kết quả.
  moBuoc(S.nguoi[0].nam ? 5 : 1, false);
  capNhat(0);
})();
