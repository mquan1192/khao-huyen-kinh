"use strict";
/* Trang "Về KHK": giới thiệu ngắn và toàn bộ nguồn, chia nhóm.
   Dữ liệu ở nguon.json, sinh từ sources/works.yaml và web/nguon_khac.yaml (web/tools/gen_nguon.py). Không gõ tay nguồn ở đây. */

const VK_WAY = [
  ["源", "Theo sách cổ", "Phép tính lấy từ nguyên văn, ghi rõ sách nào, quyển nào."],
  ["校", "Kiểm chéo", "Tính lại bằng tay, rồi so với các thư viện độc lập."],
  ["異", "Ghi chỗ khác nhau", "Sách chép khác nhau thì nêu cả hai và nói KHK theo bên nào."],
  ["慎", "Không phán", "Chỉ lập bảng và giải nghĩa từng chữ. Không đoán tương lai."],
];
const VK_BAN = { mot_phan: "Bản chép mới có một phần", chua_lay_duoc: "Biết nơi lưu, chưa lấy được", chua_tim_duoc: "Chưa tìm được bản công khai" };
let vkData = null;

function vkLink(url, text) {
  return h("a", { class: "vk-link", href: url, target: "_blank", rel: "noopener noreferrer" }, text, h("span", { "aria-hidden": "true" }, " ↗"));
}

function vkBook(s) {
  return h("li", { class: `vk-row${s.dung ? " is-used" : ""}` },
    h("div", { class: "vk-name" }, h("b", { class: "vk-han", lang: "zh-Hant" }, s.han), h("span", {}, s.vi)),
    h("small", { class: "vk-by" }, s.soan),
    h("div", { class: "vk-tags" },
      s.dung ? h("span", { class: "vk-tag used" }, "Đang dùng") : null,
      s.url ? vkLink(s.url, s.ban === "mot_phan" ? "Bản chép (một phần)" : "Bản chép") : h("span", { class: "vk-tag none" }, VK_BAN[s.ban] || "")));
}

function vkBooks(d) {
  const list = h("div", { class: "vk-books" });
  const pills = h("div", { class: "vk-pills", role: "group", "aria-label": "Lọc theo môn" });
  // Mặc định chỉ hiện sách đang dùng cho trang ngắn; "Tất cả" và từng môn nằm ở hàng nút lọc.
  const pick = (key) => d.sach.filter((s) => (key === "dung" ? s.dung : !key || s.mon === key));
  const draw = (key) => {
    for (const b of pills.children) b.setAttribute("aria-pressed", String(b.dataset.key === key));
    const rows = pick(key), byMon = key === "dung" || !key;
    list.replaceChildren(...d.mon.filter((m) => rows.some((s) => s.mon === m.key)).map((m) =>
      h("section", { class: "vk-mon" }, byMon ? h("h4", {}, m.ten) : null,
        h("ul", { class: "vk-list" }, rows.filter((s) => s.mon === m.key).map(vkBook)))));
  };
  const pill = (key, ten) => h("button", { type: "button", class: "vk-pill", "data-key": key, onclick: () => draw(key) }, ten, h("small", {}, String(pick(key).length)));
  pills.append(pill("dung", "Đang dùng"), pill("", "Tất cả"), ...d.mon.map((m) => pill(m.key, m.ten)));
  draw("dung");
  return h("section", { class: "card vk-group" },
    h("h3", { class: "serif" }, h("span", { class: "glyph", "aria-hidden": "true" }, "書"), "Sách cổ"),
    h("p", { class: "hint" }, "Đang dùng là sách KHK trích trực tiếp vào phép tính. Các sách khác đã vào sổ, chờ đối chiếu."),
    pills, list);
}

function vkGroup(g) {
  return h("section", { class: "card vk-group" },
    h("h3", { class: "serif" }, h("span", { class: "glyph", "aria-hidden": "true" }, g.glyph), g.ten),
    g.ghi ? h("p", { class: "hint" }, g.ghi) : null,
    h("ul", { class: "vk-list" }, g.muc.map((m) => h("li", { class: "vk-row" },
      h("div", { class: "vk-name" }, h("b", {}, m.ten), m.phu ? h("span", {}, m.phu) : null),
      m.ghi ? h("small", { class: "vk-by" }, m.ghi) : null,
      m.url ? h("div", { class: "vk-tags" }, vkLink(m.url, "Trang gốc")) : null))));
}

function vkDraw(d) {
  const used = d.sach.filter((s) => s.dung).length;
  const tools = (d.nhom.find((g) => g.key === "doi_chieu") || { muc: [] }).muc.length;
  const stat = (n, label) => h("div", { class: "card vk-stat" }, h("b", { class: "serif" }, String(n)), h("span", {}, label));
  $("result").replaceChildren(
    h("div", { class: "vk-stats" }, stat(d.sach.length, "bộ sách cổ trong sổ nguồn"), stat(used, "bộ đang trích trực tiếp"), stat(d.mon.length, "môn"), stat(tools, "công cụ đối chiếu")),
    h("section", { class: "card vk-way", "aria-label": "Cách làm" }, VK_WAY.map(([g, t, s]) =>
      h("div", { class: "vk-way-item" }, h("span", { class: "glyph", "aria-hidden": "true" }, g), h("div", {}, h("strong", { class: "serif" }, t), h("p", {}, s))))),
    vkBooks(d), ...d.nhom.map(vkGroup),
    h("p", { class: "hint vk-end" }, `Sổ nguồn kiểm ngày ${d.cap_nhat.split("-").reverse().join("/")}. Kết quả chỉ để tham khảo.`));
}

function showVeKhk() {
  current = null;
  setNav("ve-khk");
  $("mon-title").textContent = "Về Khảo Huyền Kinh";
  $("mon-desc").textContent = "Không ai chứng minh được thuật số đúng hay sai. Vì vậy KHK chọn cách kiểm lại được: mỗi phép tính đều chỉ ra sách nào, quyển nào.";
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
