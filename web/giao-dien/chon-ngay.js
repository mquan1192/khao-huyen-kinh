/* Chọn ngày: biểu mẫu (việc, người theo vai, hướng lưng nhà), nhớ lại ở máy này, gấp biểu mẫu lại sau
   khi có kết quả, và lịch kết quả (cả năm hoặc từng tháng, chạm ngày để xem chi tiết).
   Ngày sinh nằm trong thân POST tới /phan/chon-ngay (core.js gửi), không trong địa chỉ trang. Trình duyệt nhớ
   ở khóa "khk.chonngay" như bản cũ (cùng dạng dữ liệu). Không có JavaScript thì biểu mẫu vẫn gửi được. */
"use strict";
(() => {
  const root = document.querySelector(".cn");
  const form = root && root.querySelector(".cn-form");
  if (!form) return;
  const { $, $$, el, store, reduce } = window.QM;
  root.dataset.js = "1";

  const KEY = "khk.chonngay";
  const VAI = JSON.parse(form.dataset.vai || "{}");
  const MAC_DINH = [{ key: "chinh", vi: "Người làm việc", main: true, first: true }, { key: "khac", vi: "Người đi cùng", main: false }];
  const NHA = new Set(["興造動土", "修造動土", "移徙", "安牀"]);
  const list = $("#nguoi-ds");
  const them = $("[data-them]", form);
  const mau = $("#mau-nguoi");
  const khac = $("[name=khac]", form);
  const toiDa = Number($(".cn-nguoi", form).dataset.toiDa) || 6;
  const doc = () => { try { return JSON.parse(store.get(KEY) || "{}"); } catch (e) { return {}; } };
  const last = doc();
  let laso = {};
  try { laso = JSON.parse(store.get("khk.laso") || "{}"); } catch (e) { laso = {}; }
  const p2 = (x) => String(x).padStart(2, "0");
  const tuLaso = laso.cal === "solar" && laso.y ? `${laso.y}-${p2(laso.m)}-${p2(laso.d)}` : "";
  // Mỗi việc nhớ riêng danh sách người của nó (đổi việc rồi quay lại không mất ngày sinh đã nhập).
  const mem = { ...(last.by_action || {}) };
  if (last.people && last.people.length && last.action) mem[last.action] = last.people;
  let dangHien = null;
  let roles = MAC_DINH;

  const viec = () => khac.value || ($("[name=act]:checked", form) || {}).value || "嫁娶";
  const vaiCua = (act) => (VAI.roles && VAI.roles[act]) || VAI.default || MAC_DINH;
  const dongHien = () => $$(".nguoi", list);

  function doiVai(row) {
    const sel = $("[name=prole]", row);
    const r = roles.find((x) => x.key === sel.value) || roles[roles.length - 1];
    row.classList.toggle("chinh", !!r.main);
    $(".nguoi-ct", row).textContent = r.hint_vi || "";
  }
  function themDong(p) {
    const row = mau.content.firstElementChild.cloneNode(true);
    const sel = $("[name=prole]", row);
    sel.replaceChildren(...roles.map((r) => { const o = el("option", null, r.vi); o.value = r.key; return o; }));
    sel.value = p.role;
    $("[name=pname]", row).value = p.name || "";
    $("[name=pbirth]", row).value = p.birth_date || "";
    sel.addEventListener("change", () => doiVai(row));
    window.QM.oNgay(row);
    list.append(row);
    doiVai(row);
  }
  const dongBo = () => {
    them.hidden = list.children.length >= toiDa;
    for (const x of $$(".xoa", list)) x.hidden = list.children.length <= 1;
  };
  const docNguoi = () => dongHien().map((row) => ({
    role: $("[name=prole]", row).value, name: $("[name=pname]", row).value.trim(), birth_date: $("[name=pbirth]", row).value }));
  // Vẽ lại các dòng người cho một việc: người chưa có vai (dữ liệu cũ) xếp lần lượt vào các vai chính;
  // vai chính còn thiếu thì thêm dòng trống.
  function datVai(rs, giu) {
    roles = rs && rs.length ? rs : MAC_DINH;
    const dau = roles.filter((r) => r.first);
    const ra = [], dung = new Set();
    giu.filter((p) => p.birth_date || p.name).forEach((p) => {
      let key = roles.some((r) => r.key === p.role) ? p.role : null;
      if (!key) { const f = dau.find((r) => !dung.has(r.key)); key = (f || roles[roles.length - 1]).key; }
      dung.add(key);
      ra.push({ ...p, role: key });
    });
    for (const r of dau) if (!dung.has(r.key) && ra.length < toiDa) ra.push({ role: r.key });
    ra.sort((x, y) => roles.findIndex((r) => r.key === x.role) - roles.findIndex((r) => r.key === y.role));
    list.replaceChildren();
    ra.slice(0, toiDa).forEach(themDong);
    dongBo();
  }
  function dongBoViec() {
    const act = viec();
    $("#cn-nha").hidden = !NHA.has(act);
    const rs = vaiCua(act);
    if (dangHien && dangHien !== act) mem[dangHien] = docNguoi();
    let nguon = dangHien === act ? docNguoi() : mem[act];
    if (!nguon) {
      // Việc chưa nhập lần nào: mang theo người có vai dùng chung với việc vừa rời; nếu chưa có vai chính
      // nào thì lấy ngày sinh ở "Lá số" cho vai chính (xem cưới: nam là chú rể, nữ là cô dâu).
      nguon = (dangHien ? mem[dangHien] || [] : []).filter((p) => p.birth_date && rs.some((r) => r.key === p.role));
      if (!nguon.some((p) => (rs.find((r) => r.key === p.role) || {}).main) && tuLaso) {
        const rieng = rs.find((r) => r.key === (laso.g === "nam" ? "chu_re" : "co_dau")) || rs[0];
        nguon.unshift({ name: "", birth_date: tuLaso, role: rieng.key });
      }
    }
    datVai(rs, nguon);
    dangHien = act;
  }

  // Khôi phục lần nhập trước.
  const act0 = last.action || "";
  if (act0) {
    const r = $(`[name=act][value="${act0}"]`, form);
    if (r) r.checked = true;
    else if ($(`option[value="${act0}"]`, khac)) { khac.value = act0; for (const x of $$("[name=act]", form)) x.checked = false; }
  }
  if (last.site) $("[name=site]", form).value = last.site;
  if (last.year && $(`[name=year] option[value="${last.year}"]`, form)) $("[name=year]", form).value = String(last.year);
  dongBoViec();

  khac.addEventListener("change", () => {
    if (khac.value) for (const r of $$("[name=act]", form)) r.checked = false;
    else if (!$("[name=act]:checked", form)) { const d = $("[name=act]", form); if (d) d.checked = true; }
    dongBoViec();
  });
  for (const r of $$("[name=act]", form)) r.addEventListener("change", () => { khac.value = ""; dongBoViec(); });
  form.addEventListener("click", (e) => {
    if (e.target.closest("[data-them]")) {
      const dung = new Set($$("[name=prole]", list).map((x) => x.value));
      const tiep = roles.find((r) => !r.first && !dung.has(r.key)) || roles[roles.length - 1];
      themDong({ role: tiep.key });
      dongBo();
    }
    const bo = e.target.closest("[data-bo]");
    if (bo) { bo.closest(".nguoi").remove(); dongBo(); }
    if (e.target.closest("[data-sua]")) {
      form.classList.remove("da-gui");
      $(".cn-tom", form).hidden = true;
      form.scrollIntoView({ block: "start", behavior: reduce.matches ? "auto" : "smooth" });
    }
  });

  // Gửi: nhớ lại, bắt buộc có ít nhất một ngày sinh.
  form.addEventListener("submit", (e) => {
    const ngay = $$("[name=pbirth]", list);
    const co = ngay.filter((x) => x.value);
    if (!co.length) {
      e.preventDefault();
      e.stopPropagation();
      ngay[0].setCustomValidity("Nhập ngày sinh ít nhất một người");
      ngay[0].reportValidity();
      ngay[0].addEventListener("input", () => ngay[0].setCustomValidity(""), { once: true });
      return;
    }
    const act = viec();
    store.set(KEY, JSON.stringify({
      action: act, people: docNguoi().filter((p) => p.birth_date), year: Number($("[name=year]", form).value),
      site: $("[name=site]", form).value, by_action: { ...mem, [act]: docNguoi() } }));
  }, true);

  // ---- kết quả ----
  document.addEventListener("qm:phan", (ev) => {
    const { form: f, dest, status } = ev.detail;
    if (f !== form) return;
    const kq = $(".cn-kq", dest);
    if (!kq || status !== 200) return;
    $("#cn-tom-chu").textContent = kq.dataset.tom || "";
    $(".cn-tom", form).hidden = false;
    form.classList.add("da-gui");
    dungKetQua(kq);
    dest.scrollIntoView({ block: "start", behavior: reduce.matches ? "auto" : "smooth" });
  });

  function dungKetQua(kq) {
    const bo = $(".cn-bo-cuc", kq);
    if (!bo) return;
    const thang = $$(".cn-thang", bo);
    const ten = $(".cn-ten-thang", bo);
    const nut = (n) => $(`[data-buoc="${n}"]`, bo);
    const hien = () => thang.findIndex((t) => t.classList.contains("is-cur"));
    const ve = () => {
      const i = hien();
      const t = thang[i];
      if (ten && t) { const [y, m] = t.dataset.thang.split("-"); ten.textContent = `Tháng ${Number(m)} · ${y}`; }
      nut(-1).disabled = i <= 0;
      nut(1).disabled = i >= thang.length - 1;
    };
    const datThang = (i) => { thang.forEach((t, j) => t.classList.toggle("is-cur", j === i)); ve(); };
    const xem = (kieu) => {
      bo.dataset.view = kieu;
      for (const b of $$("[data-xem]", bo)) b.setAttribute("aria-pressed", String(b.dataset.xem === kieu));
      ve();
    };
    const chon = (iso, cuon) => {
      for (const p of $$(".cn-ct", bo)) p.hidden = true;
      for (const a of $$(".ngay[data-d]", bo)) a.removeAttribute("aria-current");
      if (!iso) { delete bo.dataset.chon; return; }
      const p = $(`#n-${iso}`, bo);
      const o = $(`.ngay[data-d="${iso}"]`, bo);
      if (!p) return;
      p.hidden = false;
      if (o) o.setAttribute("aria-current", "true");
      bo.dataset.chon = iso;
      if (bo.dataset.view === "thang") {
        const i = thang.findIndex((t) => t.dataset.thang === iso.slice(0, 7));
        if (i >= 0) datThang(i);
      }
      if (cuon) p.scrollIntoView({ block: "nearest", behavior: reduce.matches ? "auto" : "smooth" });
    };
    // Màn hẹp: ô ngày to, dễ chạm, nên mở sẵn từng tháng.
    xem(matchMedia("(max-width: 720px)").matches ? "thang" : "nam");
    bo.addEventListener("click", (e) => {
      const x = e.target.closest("[data-xem]");
      if (x) { xem(x.dataset.xem); return; }
      const b = e.target.closest("[data-buoc]");
      if (b) { datThang(Math.max(0, Math.min(thang.length - 1, hien() + Number(b.dataset.buoc)))); return; }
      const m = e.target.closest("[data-mo]");
      if (m) { const i = thang.findIndex((t) => t.dataset.thang === m.dataset.mo); if (i >= 0) { datThang(i); xem("thang"); } return; }
      if (e.target.closest("[data-dong]")) { chon("", false); return; }
      const a = e.target.closest("a[data-d]");
      if (a) { e.preventDefault(); chon(a.dataset.d, true); }
    });
    // Chip "Ngày tốt nhất" nằm ngoài lịch.
    for (const a of $$(".cn-tot a[data-d]", kq)) a.addEventListener("click", (e) => { e.preventDefault(); chon(a.dataset.d, true); });
  }

  // Có sẵn kết quả (biểu mẫu gửi không có JS rồi tải lại bằng JS): dựng lại.
  const co = $(".cn-kq", root);
  if (co) { form.classList.add("da-gui"); $(".cn-tom", form).hidden = false; $("#cn-tom-chu").textContent = co.dataset.tom || ""; dungKetQua(co); }
})();
