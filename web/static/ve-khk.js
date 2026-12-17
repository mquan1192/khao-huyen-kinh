"use strict";
/* Trang "Về KHK": giới thiệu ngắn và toàn bộ nguồn, chia nhóm.
   Dữ liệu ở nguon.json, sinh từ sổ nguồn, sổ sách đã đọc và sổ đối chiếu (web/tools/gen_nguon.py). Không gõ tay nguồn ở đây. */

const VK_WAY = [
  ["源", "Theo sách cổ", "Phép tính lấy từ nguyên văn, ghi rõ sách nào, quyển nào."],
  ["讀", "Đọc bản gốc", "Chép câu nguyên văn, so lại từng chữ với bản gốc. Sách nào chưa đọc thì ghi rõ là chưa."],
  ["校", "Kiểm chéo", "So nhiều sách với nhau, theo cách đa số sách cùng chép."],
  ["異", "Ghi chỗ khác nhau", "Sách chép khác nhau thì nêu cả hai và nói KHK theo bên nào."],
  ["慎", "Không phán", "Chỉ lập bảng và giải nghĩa từng chữ. Không đoán tương lai."],
];
const VK_BAN = { mot_phan: "Bản chép mới có một phần", chua_lay_duoc: "Biết nơi lưu, chưa lấy được", chua_tim_duoc: "Chưa tìm được bản công khai" };
let vkData = null;

const VK_LOP = { trich: "Đang trích", so: "Trong sổ nguồn" };
const VK_NOI = { ws: "Wikisource", wp: "Wikipedia", khac: "Trang gốc" };
const VK_DOC = { toan_bo: "Đã đọc", doan: "Đọc đoạn liên quan", tay: "Đọc phần dùng tới" };
const vkNum = (n) => n.toLocaleString("vi-VN");

// Một dòng sách: chữ Hán, tên Việt, người soạn. Có trang công khai thì cả dòng là đường dẫn.
function vkBook(s) {
  const src = s.url ? h("span", { class: "vk-src" }, s.ban === "mot_phan" ? "Wikisource (một phần)" : VK_NOI[s.noi], h("span", { "aria-hidden": "true" }, " ↗"))
    : h("span", { class: "vk-src none" }, VK_BAN[s.ban] || "");
  const tag = VK_LOP[s.lop];
  // Sách thư mục: nơi xem nằm ngay sau tên người soạn cho dòng gọn; sách đang trích và trong sổ có thêm dòng nhãn.
  const body = [
    h("span", { class: "vk-name" }, h("b", { class: "vk-han", lang: "zh-Hant" }, s.han), h("span", {}, s.vi)),
    h("small", { class: "vk-by" }, s.soan, tag ? null : [" · ", src],
      s.doc ? h("span", { class: `vk-read ${s.doc.cach}`, title: s.doc.phan || `${vkNum(s.doc.chu)} chữ, ${vkNum(s.doc.phieu)} câu trích` }, VK_DOC[s.doc.cach]) : null),
    tag ? h("span", { class: "vk-meta" }, h("span", { class: `vk-tag ${s.lop}` }, tag), src) : null,
  ];
  return h("li", { class: `vk-row lop-${s.lop}` }, s.url ? h("a", { href: s.url, target: "_blank", rel: "noopener noreferrer" }, body) : h("div", {}, body));
}

function vkBooks(d) {
  const list = h("div", { class: "vk-books" });
  const pills = h("div", { class: "vk-pills", role: "group", "aria-label": "Lọc sách" });
  const pick = (key) => d.sach.filter((s) => !key || (key === "trich" ? s.lop === "trich" : key === "doc" ? !!s.doc : s.mon === key));
  const draw = (key) => {
    for (const b of pills.children) b.setAttribute("aria-pressed", String(b.dataset.key === key));
    const rows = pick(key);
    list.replaceChildren(...d.mon.filter((m) => rows.some((s) => s.mon === m.key)).map((m) => {
      const mine = rows.filter((s) => s.mon === m.key);
      return h("section", { class: "vk-mon" }, h("h4", {}, m.ten, h("small", {}, String(mine.length))), h("ul", { class: "vk-list" }, mine.map(vkBook)));
    }));
  };
  const pill = (key, ten) => h("button", { type: "button", class: "vk-pill", "data-key": key, onclick: () => draw(key) }, ten, h("small", {}, String(pick(key).length)));
  pills.append(pill("", "Tất cả"), pill("trich", "Đang trích"), pill("doc", "Đã đọc"), ...d.mon.map((m) => pill(m.key, m.ten.split(/[,:]/)[0])));
  draw("");
  return h("section", { class: "vk-sec" },
    h("h3", { class: "serif" }, "Thư tịch", h("small", {}, `${d.sach.length} bộ`)),
    h("p", { class: "hint vk-legend" },
      h("span", { class: "vk-tag trich" }, "Đang trích"), " phép tính lấy thẳng từ sách này. ",
      h("span", { class: "vk-tag so" }, "Trong sổ nguồn"), " đã ghi sổ. ",
      h("span", { class: "vk-read toan_bo" }, "Đã đọc"), " đọc hết, chép câu nguyên văn để đối chiếu. ",
      h("span", { class: "vk-read" }, "Viền đứt"), " mới đọc phần dùng tới. Không có nhãn là chưa đọc."),
    pills, list);
}

function vkGroup(g) {
  return h("section", { class: "vk-sec" },
    h("h3", { class: "serif" }, g.ten, h("small", {}, String(g.muc.length))),
    g.ghi ? h("p", { class: "hint" }, g.ghi) : null,
    h("ul", { class: "vk-list" }, g.muc.map((m) => {
      const body = [h("span", { class: "vk-name" }, h("b", {}, m.ten), m.phu ? h("span", {}, m.phu) : null),
        m.ghi ? h("small", { class: "vk-by" }, m.ghi) : null,
        m.url ? h("span", { class: "vk-meta" }, h("span", { class: "vk-src" }, "Trang gốc", h("span", { "aria-hidden": "true" }, " ↗"))) : null];
      return h("li", { class: "vk-row" }, m.url ? h("a", { href: m.url, target: "_blank", rel: "noopener noreferrer" }, body) : h("div", {}, body));
    })));
}

function vkDraw(d) {
  const r = d.doc;
  const stat = (n, label, sub) => h("div", { class: "card vk-stat" }, h("b", { class: "serif" }, String(n)), h("span", {}, label), sub ? h("small", {}, sub) : null);
  $("result").replaceChildren(
    h("div", { class: "vk-stats" }, stat(`${r.bo}/${d.sach.length}`, "bộ sách đã đọc", `${r.toan_bo} đọc hết · ${r.mot_phan} một phần · ${r.chua_doc} chưa đọc`), stat(`${(r.chu / 1e6).toLocaleString("vi-VN", { maximumFractionDigits: 1 })} triệu`, "chữ Hán đã đọc"),
      stat(vkNum(r.phieu), "câu trích nguyên văn"), stat(r.diem, "điểm đối chiếu nhiều sách")),
    h("section", { class: "card vk-way", "aria-label": "Cách làm" }, VK_WAY.map(([g, t, s]) =>
      h("div", { class: "vk-way-item" }, h("span", { class: "glyph", "aria-hidden": "true" }, g), h("div", {}, h("strong", { class: "serif" }, t), h("p", {}, s))))),
    vkBooks(d), ...d.nhom.map(vkGroup),
    h("p", { class: "hint vk-end" }, `Sổ đọc sách tính đến ngày ${r.ngay.split("-").reverse().join("/")}, ${(r.ty_le_khop * 100).toLocaleString("vi-VN", { maximumFractionDigits: 2 })}% câu trích khớp từng chữ với bản gốc. Sổ nguồn kiểm ngày ${d.cap_nhat.split("-").reverse().join("/")}. Kết quả chỉ để tham khảo.`));
}

function showVeKhk() {
  current = null;
  setNav("ve-khk");
  $("mon-title").textContent = "Về QMystic";
  $("mon-desc").textContent = "QMystic là tên mới của Khảo Huyền Kinh (KHK). Không ai chứng minh được thuật số đúng hay sai, vì vậy KHK chọn cách kiểm lại được: mỗi phép tính đều chỉ ra sách nào, quyển nào.";
  $("mon-glyph").textContent = "源";
  const form = $("form");
  form.classList.remove("done");
  form.replaceChildren(); form.hidden = true;
  form.onsubmit = (e) => e.preventDefault(); form.oninput = null; form.onchange = null;
  if (vkData) return vkDraw(vkData);
  $("result").replaceChildren(h("p", { class: "hint" }, "Đang mở sổ nguồn…"));
  fetch("nguon.json", { headers: { Accept: "application/json" } }).then((r) => { if (!r.ok) throw new Error(String(r.status)); return r.json(); })
    .then((d) => { vkData = d; if (location.hash === "#ve-khk") vkDraw(d); })
    .catch(() => { if (location.hash === "#ve-khk") $("result").replaceChildren(h("p", { class: "hint", role: "alert" }, "Chưa mở được sổ nguồn. Thử tải lại trang.")); });
}
