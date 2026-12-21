/* Từ điển: ô tìm không phân biệt dấu, lọc theo nhóm, bộ đếm. Trang đã dựng sẵn đủ mục ở máy chủ; không
   có JavaScript thì cả danh sách vẫn đọc được, chỉ không lọc.

   Cách tìm (chỉ theo từ, không gọi dịch vụ nào):
   - bỏ dấu, đ thành d, viết thường; mỗi từ gõ vào phải khớp ĐẦU một từ của mục ("ban" khớp "bàn",
     không khớp "Thái Ất bản"); từ ngắn (1–2 chữ) không phải từ cuối thì phải trùng nguyên từ;
   - mỗi mục có ba lớp: tên; tên khác và lời thường hay gõ (`data-a`, `data-k`, gắn từ
     du-lieu/tim-loi-thuong.json); lời giải. Khớp ở tên nặng nhất, rồi lớp hai, rồi lời giải;
     cả cụm gõ vào trùng nguyên một cụm của tên hay lớp hai thì cộng thêm;
   - bỏ vài từ hỏi ("nào", "gì"...) khi còn từ khác;
   - mục phải khớp đủ mọi từ; không có thì báo trống (khớp một phần chỉ ra mục nhiễu).
   Phần tính điểm không đụng DOM, xuất ra `module.exports` để web/tests chạy bằng node. */
"use strict";
(() => {
  // Bỏ dấu, đ thành d, viết thường: "mệnh" khớp "menh".
  const fold = (s) => String(s).normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
  // Tách từ; mỗi chữ Hán là một từ riêng.
  const tu = (s) => fold(s).replace(/([\u3400-\u9fff])/g, " $1 ").split(/[^0-9a-z\u3400-\u9fff]+/).filter(Boolean);
  // Từ hỏi bỏ đi; không đưa vào đây từ nào trùng chữ thuật ngữ sau khi bỏ dấu (khong = Không, co = Cơ...).
  const HOI = new Set(["nao", "gi", "duoc", "nhe", "oi", "vay"]);

  // Từ gõ vào: bỏ từ hỏi khi còn từ khác.
  function tach(q) {
    const t = tu(q);
    const giu = t.filter((x) => !HOI.has(x));
    return giu.length ? giu : t;
  }

  // Một mục để tìm: ten, khac (mảng cụm), than (chuỗi).
  function chiMuc({ ten, khac = [], than = "" }) {
    const cum = (a) => a.map((x) => tu(x).join(" ")).filter(Boolean);
    return {
      ten: tu(ten), tenCum: cum([ten]),
      khac: tu(khac.join(" ")), khacCum: cum(khac),
      than: tu(than),
    };
  }

  // Từ khớp: từ cuối (đang gõ dở) và từ từ 3 chữ trở lên khớp đầu từ; từ ngắn ở giữa phải trùng nguyên
  // từ, để "đi xa" không ra "Địa".
  const dau = (ws, t, mo = true) => ws.some((w) => (mo || t.length > 2 ? w.startsWith(t) : w === t));
  const W_TEN = 4, W_KHAC = 3, W_THAN = 1;

  // Điểm của một mục với các từ gõ vào: { khop: số từ khớp, diem }.
  function cham(m, toks) {
    let khop = 0, diem = 0;
    toks.forEach((t, k) => {
      const mo = k === toks.length - 1;
      const w = dau(m.ten, t, mo) ? W_TEN : dau(m.khac, t, mo) ? W_KHAC : dau(m.than, t, mo) ? W_THAN : 0;
      if (w) { khop++; diem += w; }
    });
    const cau = toks.join(" ");
    if (toks.length && khop === toks.length) {
      if (m.tenCum.includes(cau)) diem += 20;
      else if (m.khacCum.includes(cau)) diem += 12;
      else if (m.tenCum.some((c) => c.startsWith(cau)) || m.khacCum.some((c) => c.startsWith(cau))) diem += 6;
    }
    return { khop, diem };
  }

  // Xếp hạng: chỉ giữ mục khớp đủ mọi từ, trả [{ i, diem }] theo điểm giảm dần (cùng điểm giữ thứ tự gốc).
  function xep(ds, q) {
    const toks = tach(q);
    if (!toks.length) return { toks, ra: ds.map((_, i) => ({ i, diem: 0 })) };
    const cs = ds.map((m, i) => ({ i, ...cham(m, toks) }));
    const ra = cs.filter((x) => x.khop === toks.length);
    ra.sort((a, b) => b.diem - a.diem || a.i - b.i);
    return { toks, ra };
  }

  const api = { fold, tach, chiMuc, cham, xep };
  if (typeof module === "object" && module.exports) { module.exports = api; return; }

  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const q = $("#td-q"), dem = $("#td-dem"), rong = $("#td-rong"), han = $("#td-han");
  if (!q || !dem) return;
  const els = $$(".muc");
  const goc = els.slice();
  const ds = els.map((el) => {
    const b = $("summary b", el);
    const khac = [...(el.dataset.a || "").split("|"), ...(el.dataset.k || "").split("|")].map((x) => x.trim()).filter(Boolean);
    return chiMuc({ ten: b ? b.textContent : "", khac, than: [...el.children].filter((x) => x.tagName !== "SUMMARY").map((x) => x.textContent).join(" ") });
  });
  const o = $$(".td-o").map((el) => ({ el, s: tu(el.dataset.h + " " + el.dataset.s) }));
  const nhom = $$(".td-nhom");
  const tong = Number(dem.dataset.tong), tongHan = Number(dem.dataset.han);
  const chips = $$(".td-chip .chip");
  let g = "";

  function ap() {
    const { toks, ra } = xep(ds, q.value);
    const thu = new Map(ra.map((x, k) => [x.i, k]));
    let nm = 0, nh = 0;
    els.forEach((el, i) => {
      const v = g !== "*han" && (g === "" || el.dataset.g === g) && thu.has(i);
      el.hidden = !v;
      if (v) nm++;
    });
    // Đang tìm thì xếp mục khớp nhất lên đầu; ô trống thì trả thứ tự gốc.
    const thuTu = toks.length ? ra.map((x) => els[x.i]).concat(goc.filter((_, i) => !thu.has(i))) : goc;
    rong.before(...thuTu);
    for (const x of o) {
      const v = (g === "" || g === "*han") && toks.every((t, k) => dau(x.s, t, k === toks.length - 1));
      x.el.hidden = !v;
      if (v) nh++;
    }
    // Đang tìm và ít kết quả thì mở sẵn từng mục.
    for (const el of els) if (!el.hidden) el.open = toks.length > 0 && nm <= 10;
    for (const n of nhom) n.hidden = !n.querySelector(".td-o:not([hidden])");
    if (han) han.hidden = (g !== "" && g !== "*han") || (nh === 0 && (toks.length > 0 || g === "*han"));
    rong.hidden = nm + nh > 0;
    dem.textContent = toks.length || g
      ? `${g === "*han" ? "" : `${nm} / ${tong} thuật ngữ, `}${nh} / ${tongHan} chữ Hán`
      : `${tong} thuật ngữ, ${tongHan} chữ Hán`;
  }
  q.addEventListener("input", ap);
  q.addEventListener("keydown", (e) => { if (e.key === "Enter") e.preventDefault(); });
  chips.forEach((b) => b.addEventListener("click", () => {
    g = b.dataset.g;
    chips.forEach((x) => x.setAttribute("aria-pressed", String(x === b)));
    ap();
  }));
  // /tu-dien#han mở thẳng bảng chữ Hán.
  if (location.hash === "#han") { const b = chips.find((x) => x.dataset.g === "*han"); if (b) b.click(); }
  ap();
})();
