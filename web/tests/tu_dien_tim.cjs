// Chạy phần tính điểm của web/giao-dien/tu-dien.js trên dữ liệu thật của Từ điển, với các câu thử
// trong tu_dien_tim_cau.json. Dựng mục giống khk-giao-dien/src/tu_dien.rs: tên đã bỏ ngoặc phân biệt;
// tên khác + lời thường để tìm; lời giải = lời thường, chi tiết (nếu khác), nguồn.
// In JSON {"loi": [...], "ket_qua": [...]}; thoát 1 nếu có câu sai.
"use strict";
const fs = require("fs");
const path = require("path");
const GOC = path.resolve(__dirname, "..", "giao-dien");
const tim = require(path.join(GOC, "tu-dien.js"));
const tuDien = JSON.parse(fs.readFileSync(path.join(GOC, "du-lieu", "tu-dien.json"), "utf8")).muc;
const loi = JSON.parse(fs.readFileSync(path.join(GOC, "du-lieu", "tim-loi-thuong.json"), "utf8")).muc;
const cau = JSON.parse(fs.readFileSync(path.join(__dirname, "tu_dien_tim_cau.json"), "utf8")).cau;

const tenGon = (t) => {
  for (const h of [" (sao)", " (Bát Tự)", " (thần)"]) if (t.endsWith(h)) return t.slice(0, -h.length);
  return t;
};
const ten = tuDien.map((m) => m[1]);
const ds = tuDien.map(([, t, thuong, sach, nguon, khac]) => tim.chiMuc({
  ten: tenGon(t),
  khac: [...khac, ...(loi[t] || [])],
  than: [thuong, thuong === sach ? "" : sach, nguon].join(" "),
}));

const sai = [], ket = [];
for (const c of cau) {
  const { ra } = tim.xep(ds, c.q);
  const dau = ra.slice(0, c.top || 3).map((x) => ten[x.i]);
  ket.push({ q: c.q, so: ra.length, dau });
  const thieu = (c.can || []).filter((t) => !dau.includes(t));
  if (thieu.length) sai.push(`${c.q}: thiếu ${thieu.join(", ")} trong ${c.top || 3} đầu (được: ${dau.join(", ")})`);
  if (c.toi_da !== undefined && ra.length > c.toi_da) sai.push(`${c.q}: ${ra.length} kết quả, quá ${c.toi_da}`);
}
console.log(JSON.stringify({ loi: sai, ket_qua: ket }, null, 1));
process.exit(sai.length ? 1 : 0);
