/* QMystic, phần tương tác dùng chung: giao diện Tự động / Sáng / Tối, chữ to, giải nghĩa khi chạm
   (thuật ngữ .term và chữ Hán [data-h], dữ liệu tải lần chạm đầu), vòng 12 giờ, biểu mẫu gửi đoạn
   (/phan/*), tự tải lại khi hết canh giờ. Trang đã dựng sẵn ở máy chủ; không có JS vẫn đọc được.
   Không có vòng lặp chạy mãi. */
"use strict";
(() => {
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const root = document.documentElement;
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");
  const store = {
    get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } },
    set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* chế độ riêng tư */ } },
    del(k) { try { localStorage.removeItem(k); } catch (e) { /* chế độ riêng tư */ } },
  };
  const emit = (name, detail) => document.dispatchEvent(new CustomEvent("qm:" + name, { detail }));
  const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };
  const QM = (window.QM = { reduce, $, $$, emit, el, store });
  // Mã truy cập đã nhập: khóa "qm-ma"; bản cũ (web/static) giữ ở "khk.token", chép sang một lần.
  QM.ma = () => {
    let v = store.get("qm-ma");
    if (!v) { v = store.get("khk.token"); if (v) store.set("qm-ma", v); }
    return v || "";
  };

  // ---- Lựa chọn dùng chung cho các trang QHome (cookie qhome_ui, qhome-ui.js). Chỉ ghi khi người xem bấm đổi,
  //      ghi cả hai giá trị; lựa chọn riêng của trang vẫn nhớ để dùng khi trình duyệt chặn cookie ----
  let chon = root.dataset.theme || "auto"; // data-theme đổi sau một nhịp khi có hiệu ứng chuyển màu
  const ghiChung = () => window.qhomeUi.write({ theme: chon, big: root.dataset.fs === "l" });

  // ---- Giao diện: Tự động / Sáng / Tối, mỗi lựa chọn một nút. Tự động theo giờ mặt trời ở TP.HCM (boot.js) ----
  const modeOf = window.qmMau;
  function setTheme(choice, ev) {
    chon = choice;
    const apply = () => {
      root.dataset.theme = choice;
      window.qmDatMau(modeOf(choice));
      $$("[data-set-theme]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.setTheme === choice)));
      emit("theme", root.dataset.mode);
    };
    const after = modeOf(choice);
    if (ev && root.dataset.mode !== after && document.startViewTransition && !reduce.matches) {
      root.style.setProperty("--vx", ev.clientX + "px");
      root.style.setProperty("--vy", ev.clientY + "px");
      try { document.startViewTransition({ update: apply, types: ["theme"] }); } catch (e) { apply(); }
    } else apply();
  }
  // Đổi đúng lúc mặt trời mọc hoặc lặn, và khi quay lại trang (trang nền bị trình duyệt hoãn bộ hẹn giờ).
  let hen = 0;
  function ghiGio() {
    const g = window.qmTroi.ngay(new Date()), khi = { moc: g.rise, lan: g.set };
    const dang = new Intl.DateTimeFormat("vi", { hour: "2-digit", minute: "2-digit", hourCycle: "h23", timeZone: "Asia/Ho_Chi_Minh" });
    $$("[data-troi]").forEach((t) => { t.textContent = dang.format(khi[t.dataset.troi]); });
    $$(".set-troi").forEach((p) => {
      p.hidden = false;
      // Trên thanh trên chỉ có hình: giờ mọc, lặn nằm trong chú thích khi rê chuột.
      const chu = [...p.children].map((x) => x.textContent.replace(/(\d\d:)/, " $1")).join(", ");
      $$(".seg-dau [data-set-theme=auto]").forEach((b) => { b.title = chu; });
    });
  }
  function theoTroi() {
    clearTimeout(hen);
    ghiGio();
    if (root.dataset.theme === "auto" && root.dataset.mode !== modeOf("auto")) setTheme("auto");
    hen = setTimeout(theoTroi, Math.min(Math.max(window.qmTroi().until - Date.now() + 1000, 5000), 6 * 3600 * 1000));
  }
  document.addEventListener("visibilitychange", () => { if (!document.hidden) theoTroi(); });
  addEventListener("pageshow", theoTroi);
  $$("[data-set-theme]").forEach((b) => b.addEventListener("click", (e) => { setTheme(b.dataset.setTheme, e); store.set("qm-theme", b.dataset.setTheme); ghiChung(); }));
  setTheme(chon);

  // ---- Chữ to: bật (l) hoặc tắt (m) ----
  function setFs(v) {
    root.dataset.fs = v;
    $$("[data-chu-to]").forEach((b) => b.setAttribute("aria-pressed", String(v === "l")));
    emit("fs", v);
  }
  $$("[data-chu-to]").forEach((b) => b.addEventListener("click", () => {
    setFs(root.dataset.fs === "l" ? "m" : "l");
    store.set("qm-fs", root.dataset.fs);
    ghiChung();
  }));
  setFs(root.dataset.fs);

  // Trang khác của QHome vừa đổi lựa chọn: theo ngay khi tab này hiện lại.
  function theoChung() {
    const c = window.qhomeUi.read(), q = new URLSearchParams(location.search);
    if (document.hidden || !c) return;
    if (!q.has("theme") && c.theme !== chon) setTheme(c.theme);
    if (!q.has("fs") && c.big !== (root.dataset.fs === "l")) setFs(c.big ? "l" : "m");
  }
  document.addEventListener("visibilitychange", theoChung);
  addEventListener("pageshow", theoChung);

  // ---- Ngôn ngữ: máy chủ dịch trang theo cookie qm_lang, nên chọn xong thì tải lại trang ----
  $$("[data-set-lang]").forEach((b) => {
    const v = b.dataset.setLang;
    b.setAttribute("aria-pressed", String(v === root.lang));
    b.addEventListener("click", () => {
      if (v === root.lang) return;
      document.cookie = `qm_lang=${v}; Path=${root.dataset.goc || "/"}; Max-Age=31536000; SameSite=Lax${location.protocol === "https:" ? "; Secure" : ""}`;
      location.reload();
    });
  });

  // ---- Tài khoản: /auth/qid.js cho biết ai đang đăng nhập (window.qid); máy chủ tắt đăng nhập thì không có ----
  // Khóa "qm-tk": tên các khóa đang giữ dữ liệu lấy từ sổ của tài khoản; hết đăng nhập thì xóa các khóa ấy.
  const cua = () => (store.get("qm-tk") || "").split(" ").filter(Boolean);
  QM.cuaTk = (k) => cua().includes(k);
  QM.giuTk = (k, co = true) => {
    const ds = cua().filter((x) => x !== k);
    if (co) ds.push(k);
    if (ds.length) store.set("qm-tk", ds.join(" ")); else store.del("qm-tk");
  };
  function quen() {
    const ds = cua();
    for (const k of ds) { store.del(k); store.del(k + ".cho"); }
    store.del("qm-tk");
    return ds.length > 0;
  }
  const LOI_SO = {
    SIGNED_OUT: "Phiên đăng nhập đã hết. Đăng nhập lại rồi thử tiếp.",
    UNDER_AGE: "Lá số của người dưới 16 tuổi chỉ xem, không lưu vào sổ.",
    INPUT_INVALID: "Tên gợi nhớ hoặc ngày sinh chưa đúng. Kiểm lại rồi lưu.",
    FULL: "Sổ đã đủ 30 lá số. Xóa bớt rồi lưu lại.",
    NOT_FOUND: "Lá số này không còn trong sổ. Tải lại trang.",
    STALE: "Danh sách đã đổi trên máy khác.",
  };
  // Đọc sổ (không tham số) hoặc làm một thay đổi; trả { ok, so } hoặc { ok: false, ma, loi }.
  QM.so = async (viec) => {
    try {
      const r = await fetch("/api/so-cua-toi", viec
        ? { method: "POST", keepalive: true, headers: { "Content-Type": "application/json" }, body: JSON.stringify(viec) }
        : { cache: "no-store" });
      const v = await r.json();
      return v.ok ? v : { ok: false, ma: v.error.code, loi: LOI_SO[v.error.code] || "Chưa mở được sổ, thử lại sau." };
    } catch (e) { return { ok: false, loi: "Không kết nối được máy chủ. Kiểm tra mạng rồi thử lại." }; }
  };
  $$('form[action="/auth/logout"]').forEach((f) => f.addEventListener("submit", quen));
  // Không tải được /auth/qid.js thì coi như khách, để nút Đăng nhập vẫn hiện.
  if (!window.qid && $(".qid-in")) root.dataset.qid = "out";
  if (window.qid) {
    const tuSo = new URLSearchParams(location.search).has("so");
    window.qid.then((m) => {
      store.set("qm-qid", m.signed_in ? "in" : "out");
      if (!m.signed_in) {
        // Biểu mẫu đã điền dữ liệu của tài khoản trước khi biết hết phiên: mở lại trang cho sạch.
        if (quen()) location.reload();
        return;
      }
      // Lịch sử xem: chỉ gửi tên mục. Mở từ sổ (?so=) thì la-so.js gửi kèm mã lá số.
      const muc = document.body.dataset.man;
      if (!["trang-chu", "so-cua-toi", "hom-nay-cua-toi"].includes(muc) && !tuSo) QM.so({ viec: "xem", muc, la_so: null });
      if (!$("#tk-mail")) return;
      const chu = [...(m.name || m.email || "").trim()][0];
      if (chu) $("#tk-chu").textContent = chu.toLocaleUpperCase("vi");
      $("#tk-ten").textContent = m.name || "";
      $("#tk-mail").textContent = m.email || "";
    });
  }
  // Đăng nhập xong về đúng địa chỉ đang xem, kể cả phần sau dấu hỏi (bài văn khấn, tháng của Lịch).
  $$("a.qid-out").forEach((a) => a.addEventListener("click", () => {
    const u = new URL(a.href);
    if (u.searchParams.get("next") !== location.pathname) return;
    u.searchParams.set("next", location.pathname + location.search);
    a.href = u.href;
  }));

  // ---- Giải nghĩa khi chạm: dữ liệu JSON tải ở lần chạm đầu ----
  const cache = {};
  function load(attr) {
    if (!cache[attr]) {
      const url = root.getAttribute(attr);
      cache[attr] = url ? fetch(url).then((r) => (r.ok ? r.json() : null)).catch(() => null) : Promise.resolve(null);
    }
    return cache[attr];
  }
  let gloss = null;
  async function glossary() {
    if (gloss) return gloss;
    const d = await load("data-tu-dien");
    gloss = new Map();
    for (const [, t, plain, def, src, aka] of (d && d.muc) || []) {
      const x = { t, plain, def, src };
      gloss.set(t.toLowerCase(), x);
      for (const a of aka) if (!gloss.has(a.toLowerCase())) gloss.set(a.toLowerCase(), x);
    }
    return gloss;
  }
  async function hanLines(str) {
    const d = (await load("data-chu-han")) || { chu: {}, cum: {} };
    const maxw = Math.max(1, ...Object.keys(d.cum).map((w) => w.length));
    const out = [];
    const cs = [...str];
    for (let i = 0; i < cs.length;) {
      let hit = null;
      for (let n = Math.min(maxw, cs.length - i); n > 1 && !hit; n--) {
        const w = cs.slice(i, i + n).join("");
        if (d.cum[w]) hit = [w, ...d.cum[w]];
      }
      if (!hit && d.chu[cs[i]]) hit = [cs[i], ...d.chu[cs[i]]];
      if (hit) { out.push(hit); i += [...hit[0]].length; } else i++;
    }
    return out;
  }
  const pop = $("#giai");
  function openPop(anchor, nodes) {
    if (!pop) return;
    pop.replaceChildren(...nodes);
    if (pop.showPopover) { try { pop.showPopover(); } catch (e) { /* đã mở */ } } else pop.hidden = false;
    const r = anchor.getBoundingClientRect(), w = pop.offsetWidth, h = pop.offsetHeight, vw = innerWidth, vh = innerHeight;
    const x = Math.min(Math.max(12, r.left + r.width / 2 - w / 2), vw - w - 12);
    let y = r.bottom + 10;
    if (y + h > vh - 90) y = Math.max(12, r.top - h - 10);
    pop.style.left = x + "px";
    pop.style.top = y + "px";
    emit("pop", anchor);
  }
  QM.openPop = openPop;
  document.addEventListener("click", async (e) => {
    const t = e.target.closest(".term");
    if (t) {
      const x = (await glossary()).get(String(t.dataset.t || t.textContent).toLowerCase());
      if (!x) return;
      const nodes = [el("b", "p-t", x.t), el("p", null, x.plain)];
      if (x.def && x.def !== x.plain) nodes.push(el("p", "p-x", x.def));
      nodes.push(el("small", null, x.src));
      openPop(t, nodes);
      return;
    }
    const h = e.target.closest("[data-h]");
    if (h) {
      const lines = await hanLines(h.dataset.h);
      if (!lines.length) return;
      const nodes = lines.map(([c, r, m]) => {
        const p = el("p", "p-h");
        const b = el("b", null, c); b.lang = "zh-Hant";
        p.append(b, " ", el("em", null, r), " " + m);
        return p;
      });
      nodes.push(el("small", null, "Âm Hán Việt, nghĩa chữ"));
      openPop(h, nodes);
    }
  });

  // ---- Vòng 12 giờ: chạm một giờ để xem giờ hoàng đạo ----
  const ctGio = $("#gio-ct");
  function selGio(b) {
    const g = $(`.gio[data-b="${b}"]`);
    if (!g) return;
    $$(".gio[data-b]").forEach((x) => x.setAttribute("aria-pressed", String(x === g)));
    if (ctGio) {
      const head = el("b", null, "Giờ " + g.dataset.vi);
      ctGio.replaceChildren(head, ` ${g.dataset.w} giờ`, el("span", null, g.dataset.than ? "Hoàng đạo · " + g.dataset.than : "Hắc đạo"));
    }
    emit("gio", { b });
  }
  QM.selGio = selGio;
  document.addEventListener("click", (e) => { const g = e.target.closest(".gio[data-b]"); if (g) selGio(g.dataset.b); });

  // ---- Cột hướng dẫn ở màn rộng (boot.js mở sẵn): gập hay mở thì mọi thẻ trong trang theo và nhớ cho lần sau ----
  document.addEventListener("click", (e) => {
    const d = e.target.closest(".gn>summary") && e.target.closest(".gn");
    if (!d || !window.qmGnRong()) return;
    const mo = !d.open; // trình duyệt đổi trạng thái sau sự kiện này
    store.set("qm-gn", mo ? "mo" : "dong");
    $$(".gn").forEach((x) => { if (x !== d) x.open = mo; });
  });

  // ---- Nhóm nút chọn một ----
  $$("[data-tabs]").forEach((g) => g.addEventListener("click", (e) => {
    const b = e.target.closest("button");
    if (b) $$("button", g).forEach((x) => x.setAttribute("aria-pressed", String(x === b)));
  }));

  // ---- Núm trượt của nhóm nút chọn một (nen.css): đo mục đang chọn, đặt vị trí cho nền trượt tới ----
  const NHOM = ".sub,.ls-che-do,.chon,.hn-chon,.km-chon,.kh-chon";
  const DANG = ":scope > :is([aria-pressed=true],[aria-selected=true],[aria-current],label:has(input:checked))";
  function num(g) {
    const m = $(DANG, g);
    if (!m || !m.offsetWidth) { if (!m) delete g.dataset.num; return; }
    const v = `${m.offsetLeft},${m.offsetTop},${m.offsetWidth},${m.offsetHeight}`;
    if (g.numV === v && g.dataset.num) return;
    const dau = !g.dataset.num;
    if (dau) { g.dataset.num = "0"; } else g.dataset.num = "1";
    g.numV = v;
    for (const [k, x] of [["--nx", m.offsetLeft], ["--ny", m.offsetTop], ["--nw", m.offsetWidth], ["--nh", m.offsetHeight]]) g.style.setProperty(k, x + "px");
  }
  const coNum = new WeakSet();
  const doiCo = window.ResizeObserver ? new ResizeObserver((ds) => ds.forEach((d) => { delete d.target.dataset.num; num(d.target); })) : null;
  const doiNut = new MutationObserver((ds) => new Set(ds.map((d) => d.target.parentElement && d.target.parentElement.closest(NHOM))).forEach((g) => { if (g) num(g); }));
  function ganNum() {
    if (!doiCo || !CSS.supports("selector(:has(a))")) return;
    for (const g of $$(NHOM)) {
      if (coNum.has(g) || g.closest(".kh-ds")) continue; // phiếu xem nhà: mỗi mức một màu, giữ nền riêng
      coNum.add(g);
      doiCo.observe(g);
      doiNut.observe(g, { subtree: true, attributes: true, attributeFilter: ["aria-pressed", "aria-selected", "aria-current"] });
    }
  }
  ganNum();
  addEventListener("load", ganNum);
  document.addEventListener("qm:phan", () => requestAnimationFrame(ganNum));
  // Ô radio đổi cả khi trang tự điền lại số đã nhớ, nên đo lại sau mỗi lần đổi, sau khi tải và sau khi có kết quả.
  const doLai = () => requestAnimationFrame(() => $$("[data-num]").forEach(num));
  document.addEventListener("change", doLai);
  addEventListener("load", doLai);
  document.addEventListener("qm:phan", doLai);
  // Chép chữ còn phải chờ máy chủ soạn: đưa lời hứa cho bộ nhớ tạm ngay trong cú chạm. Safari không cho chép
  // nếu gọi sau khi đã chờ fetch.
  QM.chep = async (hua) => {
    const c = navigator.clipboard;
    if (c && c.write && window.ClipboardItem) return c.write([new ClipboardItem({ "text/plain": hua.then((t) => new Blob([t], { type: "text/plain" })) })]);
    return c.writeText(await hua);
  };
  // Dấu tích ngắn trên nút Chép khi chép xong.
  QM.tich = (b) => { b.classList.add("da-chep"); setTimeout(() => b.classList.remove("da-chep"), 1600); };

  // ---- Biểu mẫu gửi đoạn: form[data-phan] POST tới /phan/<tên>, nhận đoạn HTML rồi chèn vào chỗ kết quả.
  //      Không có JS thì biểu mẫu POST thẳng và máy chủ trả cả trang. Dữ liệu nằm trong thân yêu cầu, không trong URL.
  //      Trình đọc màn hình đọc dòng trạng thái #qm-tt ("Đã có kết quả" hoặc lời báo lỗi), không đọc cả phần kết quả.
  let lastForm = null, lastNut = null;
  const tt = $("#qm-tt");
  const baoTT = (t) => { if (tt) { tt.textContent = ""; setTimeout(() => { tt.textContent = t; }, 50); } };
  async function sendForm(form, nut) {
    lastForm = form;
    lastNut = nut;
    const dest = $(form.dataset.dich || "#ket-qua") || form;
    const headers = { "Content-Type": "application/x-www-form-urlencoded", "X-KHK-Phan": "1" };
    const ma = QM.ma();
    if (ma) headers.Authorization = "Bearer " + ma;
    // Nút gửi có tên (mỗi lựa chọn một nút) thì gửi kèm giá trị, như trình duyệt làm khi không có JS.
    const than = new URLSearchParams(new FormData(form));
    if (nut && nut.name) than.append(nut.name, nut.value);
    dest.setAttribute("aria-busy", "true");
    form.classList.add("dang-gui");
    try {
      const res = await fetch(form.action, { method: "POST", headers, body: than, credentials: "same-origin" });
      if (!(res.headers.get("content-type") || "").startsWith("text/html")) throw new Error("không phải đoạn HTML");
      const html = await res.text();
      const tpl = document.createElement("template");
      // Đoạn do chính máy chủ dựng (khk-giao-dien thoát mọi chữ); CSP chặn mọi script nội tuyến.
      tpl.innerHTML = html;
      dest.replaceChildren(tpl.content);
      // Lá số và lịch chọn ngày có hiệu ứng vào riêng; các kết quả khác mờ dần và trượt lên.
      dest.classList.remove("kq-vao");
      if (!$(".ls-kq,.cn-kq", dest)) { void dest.offsetWidth; dest.classList.add("kq-vao"); }
      const loi = res.ok ? null : $(".loi p", dest);
      baoTT(res.ok ? "Đã có kết quả." : (loi ? loi.textContent : "Chưa có kết quả."));
      emit("phan", { form, dest, status: res.status });
    } catch (err) {
      dest.replaceChildren(el("p", "loi", "Chưa gửi được, thử lại sau."));
      baoTT("Chưa gửi được, thử lại sau.");
    } finally {
      dest.removeAttribute("aria-busy");
      form.classList.remove("dang-gui");
    }
  }
  QM.sendForm = sendForm;
  document.addEventListener("animationend", (e) => { if (e.animationName === "kq-vao") e.target.classList.remove("kq-vao"); });
  document.addEventListener("submit", (e) => {
    const f = e.target;
    if (f.matches("form[data-ma]")) {
      const v = new FormData(f).get("ma");
      if (v) store.set("qm-ma", String(v).trim());
      // Không có biểu mẫu nào vừa gửi bằng fetch (trang mở từ một lần gửi không JS): để biểu mẫu mã
      // POST thẳng, nó mang sẵn các ô đã nhập.
      if (lastForm) { e.preventDefault(); sendForm(lastForm, lastNut); }
      return;
    }
    if (f.matches("form[data-phan]")) { e.preventDefault(); sendForm(f, e.submitter); }
  });

  // ---- Hôm nay: hết canh giờ thì tải lại trang (chỉ khi trang đang được xem). Máy chủ ghi số giây còn lại
  //      (data-con) theo đồng hồ của nó; đếm bằng performance.now() nên đồng hồ máy lệch cũng không sao.
  const con = $("[data-con]");
  if (con) {
    const het = performance.now() + (Number(con.dataset.con) + 30) * 1000;
    const check = () => { if (!document.hidden && performance.now() >= het) location.reload(); };
    setTimeout(check, Math.min(Math.max(het - performance.now(), 30000), 2 ** 31 - 1));
    document.addEventListener("visibilitychange", check);
  }
})();
