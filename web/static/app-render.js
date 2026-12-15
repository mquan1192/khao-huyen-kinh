/* Hiển thị kết quả riêng từng môn (Tử Vi, Bát Tự, Kỳ Môn, quẻ…).
   Tách từ app.js (audit 15/12/2026). Các tệp app-*.js là script thường (defer), chạy theo thứ tự trong index.html
   và dùng chung biến toàn cục; app.js nạp cuối cùng và gọi boot(). */
"use strict";

// ---------- hiển thị riêng từng môn ----------
const RENDER = {
  "tu-vi": renderTuVi,
  "bat-tu": renderBatTu,
  "lich": renderLich,
  "tam-thuc": (r) => (r.system === "qimen" ? renderQimen(r) : summary(r.summary_vi)),
  "trach-nhat": renderTrachNhat,
};

function summary(text) { return text ? h("p", { class: "card summary" }, text) : null; }

function hexView(name, sub, bits, moving) {
  return h("div", { class: "hex" },
    h("div", { class: "lines", "aria-hidden": "true" }, bits.map((b, i) =>
      h("div", { class: "line" + (b ? "" : " yin") + ((moving || []).includes(i + 1) ? " moving" : "") }))),
    h("div", { class: "name" }, name), h("small", {}, sub));
}

function renderHexes(key, r) {
  const wrap = h("div", { class: "hexes card" });
  if (key === "mai-hoa") {
    wrap.append(hexView(r.main.name, r.main.name_vi, r.main.bits, [r.moving_line]),
      h("span", { class: "hex-arrow", "aria-hidden": "true" }, "→"),
      hexView(r.changed.name, r.changed.name_vi, r.changed.bits));
    const rel = r.relations || {};
    const row = (label, gloss, ...body) => [h("dt", gloss ? { "data-gloss": gloss } : {}, label), h("dd", {}, body)];
    return h("div", { class: "mh" }, wrap, h("dl", { class: "card mh-sum" },
      row("Quẻ chủ", "Quẻ chủ", r.main.name_vi),
      row("Quẻ biến", "Quẻ biến", r.changed.name_vi),
      row("Thể (người hỏi)", "Thể", `${r.body.vi}, hành ${r.body.element_vi}`),
      row("Dụng (việc hỏi)", "Dụng", `${r.use.vi}, hành ${r.use.element_vi}`),
      rel.use ? row("Thể và Dụng", null, `Dụng ${rel.use.relation_vi}`) : [],
      row("Vạch động", "Hào động", `vạch thứ ${r.moving_line}, đếm từ dưới lên`),
      row("Quẻ hỗ", "Quẻ hỗ", h("span", { class: "han" }, r.mutual.name))));
  }
  wrap.append(hexView(r.main.name, r.main.name_vi, r.main.bits, r.moving_lines));
  if (r.changed) wrap.append(h("span", { class: "hex-arrow", "aria-hidden": "true" }, "→"), hexView(r.changed.name, r.changed.name_vi, r.changed.bits));
  const t = r.time || {};
  return h("div", {}, wrap, summary(`Cung ${r.main.palace_vi}, ${r.main.stage_vi}. Nguyệt kiến ${t.month_ganzhi || ""}, nhật thần ${t.day_ganzhi || ""}, tuần không ${(t.xunkong_vi || []).join(" ")}.`));
}

function renderTuVi(r) {
  const c = r.chart, hz = r.horoscope || {};
  const byBranch = Object.fromEntries(c.palaces.map((p) => [p.branch, p]));
  const sihua = Object.fromEntries((c.year_sihua || []).map((s) => [s.star_han, s.type.replace("Hóa ", "")]));
  const luuItems = (hz.luu_nien_sihua && hz.luu_nien_sihua.items) || [];
  const luuBy = Object.fromEntries(luuItems.map((s) => [s.star_han, s.type.replace("Hóa ", "")]));
  // Tứ hóa sinh niên tô nền; tứ hóa lưu niên (theo can năm xem) viền đứt.
  const hoa = (han) => [sihua[han] ? h("i", { class: `hoa hoa-${sihua[han]}` }, sihua[han]) : null,
    luuBy[han] ? h("i", { class: `hoa luu hoa-${luuBy[han]}`, title: `Lưu niên Hóa ${luuBy[han]}` }, luuBy[han]) : null];
  // Sao theo sách Việt mang dấu ᵛ; tên sao là chữ đầu tiên của ô để chú giải tra được.
  const minorRow = (cls, list) => (list.length ? h("div", { class: cls }, list.map((s) =>
    h("span", { class: s.tier === "SACH_VIET" ? "vn" : null, title: s.note || null }, s.vi, s.tier === "SACH_VIET" ? h("sup", { "aria-label": "theo sách Việt" }, "v") : null))) : null);
  const layout = [["巳", "午", "未", "申"], ["辰", null, null, "酉"], ["卯", null, null, "戌"], ["寅", "丑", "子", "亥"]];
  const grid = h("div", { class: "tuvi" });
  layout.forEach((row, ri) => row.forEach((b, ci) => {
    if (b === null) {
      if (ri === 1 && ci === 1) {
        grid.append(h("div", { class: "center" },
          h("strong", {}, `${r.calendar.lunar.day}/${r.calendar.lunar.month}${r.calendar.lunar.is_leap_month ? " nhuận" : ""} ${r.calendar.lunar.year_can_chi_vi}, giờ ${r.calendar.hour_branch_vi}`),
          h("div", {}, `Mệnh ${c.menh.branch_vi} · Thân cư ${c.than.palace_vi} · ${c.cuc.name_vi}`),
          h("div", { class: "sihua" }, (c.year_sihua || []).map((s) => h("span", {}, s.star_vi, h("i", { class: `hoa hoa-${s.type.replace("Hóa ", "")}` }, s.type.replace("Hóa ", ""))))),
          c.menh_chu ? h("div", { class: "chu" }, `Mệnh chủ ${c.menh_chu.vi} · Thân chủ ${c.than_chu.vi}`) : null,
          hz.query_lunar_year ? h("div", { class: "hz" }, `Năm ${hz.query_lunar_year} · ${hz.nominal_age_tuoi_mu} tuổi${hz.dai_han && hz.dai_han.palace_vi ? ` · đại hạn ${hz.dai_han.palace_vi}` : ""}${hz.tieu_han ? ` · tiểu hạn ${hz.tieu_han.palace_vi}` : ""}`) : null,
          luuItems.length ? h("div", { class: "sihua luu-line", "aria-label": "Tứ hóa lưu niên" }, luuItems.map((s) =>
            h("span", {}, s.star_vi, h("i", { class: `hoa luu hoa-${s.type.replace("Hóa ", "")}` }, s.type.replace("Hóa ", ""))))) : null));
      }
      return;
    }
    const p = byBranch[b];
    if (!p) { grid.append(h("div", { class: "cung" })); return; }
    const marks = [];
    if (hz.dai_han && hz.dai_han.palace === b) marks.push("ĐH");
    if (hz.tieu_han && hz.tieu_han.branch === b) marks.push("TH");
    if (hz.luu_nien && hz.luu_nien.thai_tue === b) marks.push("TT");
    grid.append(h("div", { class: "cung" + (p.name_vi === "Mệnh" ? " menh" : ""), "data-cung": p.name_vi, "data-chi": String("子丑寅卯辰巳午未申酉戌亥".indexOf(b)) },
      h("div", { class: "cung-head" }, h("b", {}, p.name_vi, p.is_than ? " · Thân" : ""),
        h("span", {}, p.can_chi_vi, p.tuan ? h("em", { class: "tk" }, "Tuần") : null, p.triet ? h("em", { class: "tk" }, "Triệt") : null)),
      h("ul", { class: "main" }, p.main_stars.map((s) => h("li", {}, s.vi, s.brightness ? h("small", {}, ` ${s.brightness.vi}`) : null, hoa(s.han)))),
      h("div", { class: "aux" }, p.aux_stars.map((s) => h("span", { class: s.profile ? "var" : null, title: s.vi }, s.vi.replace(/\s*\(.*\)$/, ""), s.profile ? h("sup", { "aria-label": "dị bản" }, "°") : null, hoa(s.han)))),
      minorRow("minor", (p.minor_stars || []).filter((s) => s.group === "tap_dieu")),
      minorRow("rings", (p.minor_stars || []).filter((s) => s.group !== "tap_dieu")),
      h("div", { class: "cung-foot" }, h("span", {}, p.trang_sinh || ""), h("span", {}, p.dai_han ? `${p.dai_han.age_start}–${p.dai_han.age_end}` : ""), marks.length ? h("b", { class: "mk" }, marks.join(" ")) : null)));
  }));
  // Gọn: chính tinh và phụ tinh chính. Đủ sao: thêm tạp diệu, vòng Bác Sĩ, Mệnh chủ, Thân chủ.
  // Đọc từng ô: thay lưới bằng 12 ô xếp dọc, mỗi ô có lời giải nghĩa (huong-dan.js).
  const ctx = palaceCtx(r);
  const list = palaceList(ctx);
  const hasMinor = c.palaces.some((p) => (p.minor_stars || []).length);
  const setMode = (v) => {
    grid.classList.toggle("full", v === "1");
    grid.hidden = v === "2"; legend.hidden = v === "2"; list.hidden = v !== "2";
    if (v === "2") palaceClose();
    store.set(LASO_FULL_KEY, v);
  };
  let start = store.get(LASO_FULL_KEY) || "0";
  if (start === "1" && !hasMinor) start = "0";
  const opts = [["0", "Gọn"], ...(hasMinor ? [["1", "Đủ sao"]] : []), ["2", "Đọc từng ô"]];
  const mode = h("div", { class: "seg tuvi-mode", role: "radiogroup", "aria-label": "Cách xem lá số" }, opts.map(([v, t]) =>
    h("label", {}, h("input", { type: "radio", name: "tuvi-mode", value: v, checked: v === start }), h("span", {}, t))));
  mode.addEventListener("change", (e) => setMode(e.target.value));
  palaceWire(grid, ctx);
  const wrap = h("div", { class: "tuvi-wrap" });
  const tourBtn = h("button", { type: "button", class: "small", onclick: () => {
    if (!grid.hidden) return tuviTour(wrap, tourBtn);
    mode.querySelector('input[value="0"]').click(); // phần chỉ từng bước cần lưới lá số
    requestAnimationFrame(() => tuviTour(wrap, tourBtn));
  } }, "Chỉ từng bước trên lá số");
  // Đọc theo thứ tự sách dặn: Mệnh Thân, các ô chiếu, Phúc Đức, vận 10 năm, năm đang xem (huong-dan.js).
  const docBtn = h("button", { type: "button", class: "small", onclick: () => {
    if (!grid.hidden) return tuviDoc(wrap, docBtn, ctx);
    mode.querySelector('input[value="0"]').click();
    requestAnimationFrame(() => tuviDoc(wrap, docBtn, ctx));
  } }, "Đọc theo thứ tự sách dặn");
  const help = h("div", { class: "help-pair" },
    helpCard("tuvi", HELP_TAB.tuvi, h("div", { class: "help-actions" }, tourBtn,
      h("small", { class: "hint" }, "Muốn đọc lần lượt từng ô bằng chữ, chọn Đọc từng ô ở dưới."))),
    helpCard("tuvi-doc", HELP_DOC.tuvi, h("div", {}, h("div", { class: "help-actions" }, docBtn), docSaiCard())));
  const legend = h("p", { class: "legend" },
    h("span", {}, "ĐH đại hạn · TH tiểu hạn · TT Thái Tuế"),
    luuItems.length ? h("span", { "data-gloss": "Tứ hóa lưu niên" }, "Viền đứt: tứ hóa lưu niên") : null,
    h("span", { class: "pick-note" }, "Chạm một ô để đọc giải thích và xem tam phương tứ chính"),
    c.palaces.some((p) => p.aux_stars.some((s) => s.profile)) ? h("span", { class: "var-note" }, "° dị bản") : null,
    c.palaces.some((p) => (p.minor_stars || []).some((s) => s.tier === "SACH_VIET")) ? h("span", { class: "vn-note" }, "ᵛ sách Việt") : null);
  wrap.append(help, mode, grid, legend, list);
  setMode(start);
  return wrap;
}

// Bát Trạch: lưới 3×3 theo Lạc thư, Nam ở trên (戴九履一), giữa là cung mệnh.
const BT_LAYOUT = ["巽", "離", "坤", "震", null, "兌", "艮", "坎", "乾"];
function renderBatTrach(r) {
  const grid = (m, dirs) => {
    const by = Object.fromEntries(dirs.map((d) => [d.gua, d]));
    return h("div", { class: "qimen bt-grid", role: "list", "aria-label": "Tám hướng" }, BT_LAYOUT.map((g) => {
      if (!g) return h("div", { class: "cung bt-center", role: "listitem" }, h("strong", { class: "serif" }, `Cung ${m.vi}`),
        h("span", { "data-gloss": "Đông tứ mệnh" }, m.group_vi), h("small", {}, `${m.ganzhi_vi} · ${m.yuan.vi}`));
      const d = by[g], st = d.star;
      return h("div", { class: `cung bt-${st.group}`, role: "listitem" },
        h("span", { class: "bt-dir" }, d.direction_vi), h("span", { class: "bt-gua" }, d.gua_vi),
        h("b", { class: "bt-star", title: `${st.han} · ${st.nine_vi}`, "data-gloss": st.han === "天乙" ? "Thiên Ất (Bát Trạch)" : st.vi }, st.vi), h("small", {}, st.nine_vi));
    }));
  };
  const alt = r.alt ? h("div", {}, h("h3", { class: "sub" }, `Nếu tính năm theo Lập Xuân (${r.alt.menh.ganzhi_vi})`), grid(r.alt.menh, r.alt.directions)) : null;
  return h("div", { class: "bt" }, grid(r.menh, r.directions),
    h("p", { class: "legend" }, h("span", { class: "bt-key cat" }, "Sao tốt"), h("span", { class: "bt-key hung" }, "Sao xấu"), h("span", { class: "bt-key ban_cung" }, "Bản cung")),
    h("p", { class: "hint", "data-gloss-scan": "" }, "Theo sách Dương Trạch Thập Thư: hướng có sao tốt thì đặt cửa, chỗ ở; hướng có sao xấu thì đặt chỗ phụ. Vợ chồng khác cung thì sách lấy cung người chồng."),
    alt, warnings(r));
}

const CAN_VI = { 甲: "Giáp", 乙: "Ất", 丙: "Bính", 丁: "Đinh", 戊: "Mậu", 己: "Kỷ", 庚: "Canh", 辛: "Tân", 壬: "Nhâm", 癸: "Quý" };
// "丙午" thành "Bính Ngọ": người mới đọc được, chữ Hán vẫn giữ bên cạnh.
function ganzhiVi(gz) { return [...String(gz || "")].map((c) => CAN_VI[c] || CHI_VI[c] || c).join(" "); }

// Thẻ Bát Tự của Xem lá số lúc đầu còn ẩn (chưa đo được bề rộng) nên gọi lại khi mở thẻ.
function dayunCenter(row) {
  const now = row && row.querySelector(".now");
  if (now && row.clientWidth) row.scrollLeft = Math.max(0, now.offsetLeft - row.offsetLeft - (row.clientWidth - now.offsetWidth) / 2);
}

// Hai thẻ hướng dẫn của Bát Tự: Cách đọc (trên bảng có gì) và Đọc theo thứ tự (chỉ từng cột, huong-dan.js).
function batTuHelp() {
  const btn = h("button", { type: "button", class: "small", onclick: () => battuDoc(btn.closest(".help-pair").parentElement, btn) }, "Chỉ từng cột theo thứ tự");
  return h("div", { class: "help-pair" }, helpCard("battu", HELP_TAB.battu),
    helpCard("battu-doc", HELP_DOC.battu, h("div", {}, h("div", { class: "help-actions" }, btn), docQuotes(DOC_Q.battu))));
}

function renderBatTu(r) {
  const cols = [["year", "Trụ năm"], ["month", "Trụ tháng"], ["day", "Trụ ngày"], ["hour", "Trụ giờ"]];
  const P = r.pillars;
  const dy = r.dayun || {};
  const ln = r.liunian || {};
  const pillars = h("div", { class: "pillars" }, cols.map(([k, label]) => {
    const p = P[k];
    return h("div", { class: "pillar" + (k === "day" ? " day" : "") },
      h("span", { class: "lbl" }, label),
      h("span", { class: "god" }, k === "day" ? "Nhật chủ" : p.stem_ten_god ? p.stem_ten_god.vi : ""),
      h("span", { class: `big el-${p.stem_element}` }, p.stem), h("span", { class: "el" }, p.stem_element),
      h("span", { class: `big el-${p.branch_element}` }, p.branch), h("span", { class: "el" }, p.branch_element),
      h("span", { class: "vi" }, p.vi),
      p.nap_am ? h("span", { class: "na", title: p.nap_am.note || null }, p.nap_am.vi) : null,
      p.truong_sinh ? h("span", { class: "ts" }, h("span", { "data-gloss": "Trường Sinh (Bát Tự)" }, p.truong_sinh.vi),
        p.void_by_day ? h("em", { class: "tk", "data-gloss": "Tuần không (Bát Tự)" }, "Không") : null) : null,
      h("div", { class: "hidden" }, p.hidden_stems.map((s) => h("span", { class: s.main_qi ? "main-qi" : null, title: s.main_qi ? "bản khí" : null },
        h("b", { class: `glyph el-${s.element}` }, s.stem), h("small", {}, s.ten_god ? s.ten_god.vi : "")))));
  }));
  const dayun = h("div", { class: "dayun" }, (dy.pillars || []).map((p) =>
    h("div", { class: "step" + (p.ganzhi === ln.dayun_in_effect_mid_year ? " now" : "") },
      h("b", {}, p.ganzhi), h("div", {}, p.vi), h("small", {}, `${Math.floor(p.start_age_years)} tuổi · ${p.stem_ten_god ? p.stem_ten_god.vi : ""}`),
      p.truong_sinh ? h("small", { class: "ts", "data-gloss": "Trường Sinh (Bát Tự)" }, p.truong_sinh.vi) : null)));
  // Hàng đại vận cuộn ngang: đưa sẵn vận đang đi vào giữa (chỉ cuộn trong hàng, không cuộn trang).
  requestAnimationFrame(() => dayunCenter(dayun));
  // Hợp xung hình hại và thần sát: mỗi mục một nhãn, chạm tên để xem nghĩa.
  const PV = { year: "năm", month: "tháng", day: "ngày", hour: "giờ", liunian: "năm xem", dayun: "đại vận" };
  const REL = { can_hop: ["hop", "Can hợp"], luc_hop: ["hop", "Lục hợp"], tam_hop: ["hop", "Tam hợp"], luc_xung: ["xung", "Lục xung"],
    tam_hinh: ["hinh", "Tam hình"], tam_hinh_du: ["hinh", "Tam hình"], tu_hinh: ["hinh", "Tam hình"], luc_hai: ["hai", "Lục hại"] };
  const SAT_GLOSS = { loc: "Lộc (Bát Tự)", hoa_cai: "Hoa Cái (Bát Tự)", kiep_sat: "Kiếp Sát (Bát Tự)", co_than: "Cô Thần (Bát Tự)", qua_tu: "Quả Tú (Bát Tự)",
    nguyet_duc: "Nguyệt Đức (Bát Tự)", thien_duc: "Thiên Đức (Bát Tự)", khong_vong: "Tuần không (Bát Tự)", ham_tri: "Hàm Trì" };
  const relChip = (x) => h("span", { class: `chip rel rel-${REL[x.type][0]}` }, h("b", { "data-gloss": REL[x.type][1] }, x.vi), ` ${x.text_vi}`,
    x.transforms_to ? ` (hóa ${x.transforms_to})` : "", " ", h("i", {}, x.between.map((k) => PV[k]).join(" · ")));
  const satChip = (id, vi, where, title) => h("span", { class: "chip sat", title: title || null }, h("b", { "data-gloss": SAT_GLOSS[id] || vi }, vi), where ? h("i", {}, where) : null);
  const sats = new Map(); // gộp các căn cứ (theo ngày, theo năm) của cùng một sao
  for (const t of r.than_sat || []) {
    if (!t.at.length) continue;
    const e = sats.get(t.id) || { vi: t.vi, at: new Set(), why: [] };
    t.at.forEach((k) => e.at.add(k)); e.why.push(`${t.basis_vi}: ${t.targets_vi.join(", ")}`);
    sats.set(t.id, e);
  }
  const order = ["year", "month", "day", "hour"];
  // Nhận can âm: dị bản, chỉ tham khảo, không tính điểm. Hiện riêng, chỉ khi chi ấy có trong bốn trụ.
  const refs = new Map();
  for (const t of r.than_sat_tham_khao || []) {
    const at = order.filter((k) => t.targets.includes(P[k].branch));
    if (!at.length) continue;
    const e = refs.get(t.id) || { vi: "Nhận can âm", at: new Set(), why: [] };
    at.forEach((k) => e.at.add(k)); e.why.push(`${t.basis_vi}, ${t.position_vi}: ${t.targets_vi.join(", ")}`);
    refs.set(t.id, e);
  }
  const rels = r.relations || [];
  const tk = r.tuan_khong ? r.tuan_khong.day : null;
  const extra = r.relations ? [
    h("div", { class: "divider" }, "Hợp xung"),
    rels.length ? h("div", { class: "chips" }, rels.map(relChip)) : h("p", { class: "hint none" }, "Bốn trụ không có hợp, xung, hình, hại."),
    h("div", { class: "divider" }, "Thần sát"),
    sats.size ? h("div", { class: "chips" }, [...sats].map(([id, e]) => satChip(id, e.vi, order.filter((k) => e.at.has(k)).map((k) => PV[k]).join(" · "), e.why.join("; "))))
      : h("p", { class: "hint none" }, "Không có thần sát nào rơi vào bốn trụ."),
    refs.size ? h("div", { class: "chips ref" }, h("span", { class: "ref-tag" }, "Tham khảo"),
      [...refs].map(([id, e]) => satChip(id, e.vi, order.filter((k) => e.at.has(k)).map((k) => PV[k]).join(" · "), `${e.why.join("; ")}. Dị bản, không tính điểm.`))) : null,
    tk ? h("p", { class: "hint tuan" }, `Trụ ngày thuộc tuần ${tk.tuan_vi}, không vong ở ${tk.void_vi.join(", ")}.`) : null,
  ] : [];
  const lnSat = new Map(); // một sao có thể trúng theo cả can chi năm lẫn ngày: chỉ hiện một lần
  for (const x of ln.than_sat_hits || []) lnSat.set(x.id, { vi: x.vi, why: [...((lnSat.get(x.id) || {}).why || []), x.basis_vi] });
  const lnMeet = [...(ln.relations || []).map(relChip), ...[...lnSat].map(([id, e]) => satChip(id, e.vi, "", e.why.join("; ")))];
  const mq = (P.month.hidden_stems || []).find((x) => x.main_qi);
  const monthGod = mq && mq.ten_god ? mq.ten_god.vi : r.month_command.month_ten_god;
  return h("div", { class: "bt" },
    summary(`Nhật chủ ${ganzhiVi(r.day_master.stem)} ${r.day_master.stem} (${r.day_master.polarity} ${r.day_master.element}) · nguyệt lệnh ${monthGod} · khởi vận ${(dy.start_age_vi || "").replace(/\s*\(.*\)$/, "").replace(/(\d)\.(\d)/, "$1,$2")}, ${dy.direction === "FORWARD" ? "thuận" : "nghịch"}`),
    pillars, extra, h("div", { class: "divider" }, "Đại vận"), dayun,
    ln.year ? h("div", { class: "card ln" },
      h("p", { class: "summary" }, `Năm ${ln.year} ${ganzhiVi(ln.ganzhi)} ${ln.ganzhi}${ln.nap_am ? ", nạp âm " + ln.nap_am.vi : ""}: ${ln.stem_ten_god ? ln.stem_ten_god.vi : ""} · đại vận đang đi ${ganzhiVi(ln.dayun_in_effect_mid_year)} ${ln.dayun_in_effect_mid_year}`),
      lnMeet.length ? h("div", { class: "chips" }, lnMeet) : null) : null);
}

function renderLich(r) {
  if (r.pillars) return summary(["year", "month", "day", "hour"].map((k) => `${r.pillars[k].han} ${r.pillars[k].vi}`).join(" · "));
  if (r.terms) return h("table", { class: "terms" }, r.terms.map((t) => h("tr", {}, h("td", {}, t.han), h("td", {}, t.vi), h("td", {}, t.local))));
  return null;
}

function renderQimen(r) {
  const order = [4, 9, 2, 3, 5, 7, 8, 1, 6];
  const by = Object.fromEntries(r.palaces.map((p) => [p.palace, p]));
  const earth = Object.fromEntries(r.earth_plate.map((p) => [p.palace, p]));
  const grid = h("div", { class: "qimen" }, order.map((n) => {
    const p = by[n];
    if (!p || !(p.heaven_stems || []).length) return h("div", { class: "cung" }, h("span", { class: "num", "aria-hidden": "true" }, n),
      h("div", { class: "cung-head" }, h("b", {}, earth[n] ? earth[n].palace_vi : n)),
      h("div", {}, earth[n] ? `Địa: ${earth[n].stem}` : ""),
      n === 5 ? h("small", { class: "hint" }, "Trung cung ký Khôn 2 (theo quy ước KHK)") : null);
    // data-cung, data-door, nhãn Trực phù / Trực sử: cho thẻ "Đọc theo thứ tự" chỉ đúng ô (huong-dan.js, kymonDoc).
    const phu = r.zhifu && r.zhifu.to_palace === n, su = r.zhishi && r.zhishi.to_palace === n;
    return h("div", { class: "cung" + (phu ? " zhifu" : "") + (su ? " zhishi" : ""), "data-cung": p.palace_vi, "data-door": p.door_vi || "" },
      h("span", { class: "num", "aria-hidden": "true" }, n),
      h("div", { class: "cung-head" }, h("b", {}, p.palace_vi), h("span", {}, p.spirit_vi || "")),
      phu || su ? h("div", { class: "qm-mk" }, phu ? h("span", {}, "Trực phù") : null, su ? h("span", {}, "Trực sử") : null) : null,
      h("div", { class: "td" }, h("span", {}, `Thiên: ${(p.heaven_stems || []).join(" ")}`), h("span", { class: "sep", "aria-hidden": "true" }, " · "),
        h("span", {}, `Địa: ${(p.earth_stems || []).join(" ")}`)),
      h("div", { class: "qm-sao" }, (p.stars_vi || []).join(", ")),
      h("div", { class: "door" }, p.door_vi ? `${p.door_vi} môn` : ""),
      (p.patterns || []).length ? h("small", { class: "qm-cach" }, p.patterns.map((x) => (typeof x === "string" ? x : x.vi || x.name || x.key || "")).filter(Boolean).join(", ")) : null);
  }));
  // Câu tóm tắt tự gạch chấm thuật ngữ (siêu thần, tiếp khí, đặt nhuận, trực phù…) để chạm xem nghĩa.
  const sum = summary(`${r.summary_vi}. Trực phù ${r.zhifu.vi}, trực sử ${r.zhishi.vi} môn. Giờ ${r.time.hour_ganzhi}, ngày ${r.time.day_ganzhi}.`);
  if (sum) sum.setAttribute("data-gloss-scan", "");
  return h("div", {}, sum, grid);
}

function renderTrachNhat(r) {
  const wd = ["", "T2", "T3", "T4", "T5", "T6", "T7", "CN"];
  const rows = (list) => list.map((x) => h("tr", {},
    h("td", {}, h("b", {}, x.date), h("div", {}, `${wd[x.weekday]} · ${x.day_ganzhi}`), x.lunar ? h("small", {}, `${x.lunar.day}/${x.lunar.month}${x.lunar.is_leap ? " nhuận" : ""} âm`) : null),
    h("td", {}, (x.yi_matched || []).join(", ") || "–"),
    h("td", {}, (x.ji_matched || []).join(", ") || "–"),
    h("td", {}, (x.hours || []).map((g) => `${g.branch}${g.window ? " " + g.window : ""}`).join(", ")),
    h("td", {}, (x.review_reasons_vi || []).join("; "))));
  const head = h("tr", {}, ["Ngày", "Hợp việc này vì có", "Kỵ việc này vì có", "Giờ", "Cần xem lại vì"].map((t) => h("th", {}, t)));
  return h("div", {},
    summary(`${r.action_vi} (${r.action}), ${r.range[0]} đến ${r.range[1]}: xét ${r.evaluated} ngày, ${r.strict_candidates.length} ngày đủ điều kiện, ${r.review_required.length} ngày cần xem lại, ${r.rejected_dates.length} ngày kỵ.`),
    r.strict_candidates.length ? h("h3", {}, "Đủ điều kiện") : null,
    r.strict_candidates.length ? h("div", { class: "scroll" }, h("table", { class: "days" }, head.cloneNode(true), rows(r.strict_candidates))) : null,
    r.review_required.length ? h("h3", {}, "Cần xem lại") : null,
    r.review_required.length ? h("div", { class: "scroll" }, h("table", { class: "days" }, head.cloneNode(true), rows(r.review_required.slice(0, 15)))) : null);
}

// Markdown tối giản cho Sổ vận mệnh: tiêu đề, danh sách, bảng, chữ đậm, trích dẫn. Không chèn HTML thô.
// fold: mỗi mục lớn (tiêu đề cấp 2) thành một khối gấp được, đóng sẵn, cho trang đỡ dài trên điện thoại.
function renderMd(md, fold) {
  const top = h("div", { class: "md card" + (fold ? " md-fold" : "") });
  let root = top;
  const inline = (s) => {
    const parts = s.split(/(\*\*[^*]+\*\*|`[^`]+`)/g);
    return parts.map((p) => (p.startsWith("**") && p.endsWith("**") ? h("strong", {}, p.slice(2, -2)) : p.startsWith("`") && p.endsWith("`") ? h("code", {}, p.slice(1, -1)) : p));
  };
  const lines = md.split("\n");
  let list = null, table = null;
  const flush = () => { list = null; table = null; };
  for (const line of lines) {
    let m;
    if (fold && (m = line.match(/^##\s+(.*)/))) { flush(); root = h("div", { class: "md-sec" }); top.append(h("details", {}, h("summary", { class: "serif" }, inline(m[1])), root)); }
    else if ((m = line.match(/^(#{1,4})\s+(.*)/))) { flush(); root.append(h(`h${Math.min(m[1].length + 1, 5)}`, {}, inline(m[2]))); }
    else if ((m = line.match(/^\s*[-*]\s+(.*)/))) { table = null; if (!list) { list = h("ul"); root.append(list); } list.append(h("li", {}, inline(m[1]))); }
    else if (/^\s*\|/.test(line)) {
      list = null;
      if (/^\s*\|[\s:|-]+\|\s*$/.test(line)) continue;
      const cells = line.trim().replace(/^\||\|$/g, "").split("|").map((c) => c.trim());
      if (!table) { table = h("table"); root.append(h("div", { class: "scroll" }, table)); table.append(h("tr", {}, cells.map((c) => h("th", {}, inline(c))))); }
      else table.append(h("tr", {}, cells.map((c) => h("td", {}, inline(c)))));
    }
    else if ((m = line.match(/^>\s?(.*)/))) { flush(); root.append(h("blockquote", {}, inline(m[1]))); }
    else if (line.trim() === "") flush();
    else { flush(); root.append(h("p", {}, inline(line))); }
  }
  return top;
}
