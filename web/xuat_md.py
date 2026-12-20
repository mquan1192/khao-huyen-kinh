"""Xuất kết quả KHK thành một file Markdown để đọc và lưu trữ.

Không tính lại gì: gọi đúng các môn đã có (Tử Vi, Bát Tự, Hướng nhà, Sổ vận mệnh, Mai Hoa) rồi trình bày lại.

Chọn định dạng theo độ tương thích:
- Hình chính (lá số 4×4, bốn trụ, tám hướng) là bảng Markdown thường, xuống dòng bằng `<br>`: trình đọc nào hiểu bảng
  (GitHub, Obsidian, Typora, VS Code, phần lớn app điện thoại) đều hiện đúng.
- Quẻ vẽ bằng ký tự trong khối mã, nơi nào cũng hiện.
- Hình Mermaid chỉ là phần thêm, tắt được (`mermaid: false`). Mỗi hình Mermaid đều có bảng hoặc dòng chữ cùng nội dung
  ngay cạnh, nên trình đọc không vẽ được Mermaid cũng không mất thông tin.
- Không nhúng ảnh, không HTML ngoài `<br>`, không front matter.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import re
from datetime import date, timedelta
from typing import Any, Callable

import bat_trach as B
import khk_api as A

SCHEMA = "KHK_XUAT_MD_V1"
KINDS = ("la-so", "mai-hoa")
Run = Callable[[str, dict, str], dict]

CAN_VI = dict(zip("甲乙丙丁戊己庚辛壬癸", ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"]))
CHI_VI = dict(zip("子丑寅卯辰巳午未申酉戌亥",
                  ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]))
ELEMENTS = ["Mộc", "Hỏa", "Thổ", "Kim", "Thủy"]
# Lá số: Tỵ ở góc trên trái, đi theo chiều kim đồng hồ, giống lưới trên web.
TUVI_LAYOUT = [["巳", "午", "未", "申"], ["辰", None, None, "酉"], ["卯", None, None, "戌"], ["寅", "丑", "子", "亥"]]
# Tám hướng theo Lạc thư, Nam ở trên, giống lưới trên web.
BT_LAYOUT = [["巽", "離", "坤"], ["震", None, "兌"], ["艮", "坎", "乾"]]
BT_GROUP = {"cat": "tốt", "hung": "xấu", "ban_cung": "bản cung"}
DISCLAIMER = ("Bản này ghi lại cách an sao, lập trụ, lập quẻ theo sách cổ để tham khảo. "
              "Đây không phải lời đoán và chưa được kiểm chứng bằng thực nghiệm. "
              "Việc quan trọng nên quyết theo điều kiện thực tế.")


def ganzhi_vi(gz: str) -> str:
    return " ".join(CAN_VI.get(c) or CHI_VI.get(c) or c for c in str(gz or ""))


def cell(text: Any) -> str:
    """Chữ đặt trong ô bảng: không để `|` hay xuống dòng làm vỡ bảng."""
    return re.sub(r"\s*\n\s*", " ", str(text if text is not None else "")).replace("|", "/").strip()


def table(rows: list[list[str]], header: list[str] | None = None, align: str = "---") -> list[str]:
    head = header if header is not None else rows[0]
    body = rows if header is not None else rows[1:]
    out = ["| " + " | ".join(head) + " |", "|" + "|".join([align] * len(head)) + "|"]
    out += ["| " + " | ".join(r) + " |" for r in body]
    return out


def label(text: Any) -> str:
    """Chữ đặt trong nhãn Mermaid (giữa hai dấu nháy kép)."""
    return re.sub(r"[\"`\[\]{}<>|#;]", " ", str(text or "")).strip()


def mermaid(lines: list[str]) -> list[str]:
    return ["```mermaid", *lines, "```"]


def dmy(iso: str) -> str:
    m = re.match(r"(\d{4})-(\d{2})-(\d{2})", iso or "")
    return f"{m.group(3)}/{m.group(2)}/{m.group(1)}" if m else str(iso or "")


def _hoa(t: str | None) -> str:
    return f" **{t}**" if t else ""


# ---------- Tử Vi ----------
def _palace_cell(p: dict, hz: dict, luu: dict[str, str]) -> str:
    b = p["branch"]
    marks = []
    if (hz.get("dai_han") or {}).get("palace") == b:
        marks.append("ĐH")
    if (hz.get("tieu_han") or {}).get("branch") == b:
        marks.append("TH")
    if (hz.get("luu_nien") or {}).get("thai_tue") == b:
        marks.append("TT")
    head = f"**{p['name_vi']}**" + (" · Thân" if p.get("is_than") else "")
    tk = "".join(f" · {n}" for k, n in (("tuan", "Tuần"), ("triet", "Triệt")) if p.get(k))
    lines = [head, f"{p['can_chi_vi']}{tk}"]

    def star(s: dict, bright: bool) -> str:
        name = re.sub(r"\s*\(.*\)$", "", s["vi"]) + ("°" if s.get("profile") else "")
        br = f" ({s['brightness']['vi']})" if bright and s.get("brightness") else ""
        lu = f" *lưu {luu[s['han']].replace('Hóa ', '')}*" if s.get("han") in luu else ""
        return name + br + _hoa(s.get("sihua")) + lu

    main = [star(s, True) for s in p.get("main_stars") or []]
    lines.append("<br>".join(main) if main else "*(không có sao chính)*")
    aux = [star(s, False) for s in p.get("aux_stars") or []]
    if aux:
        lines.append("*Phụ:* " + ", ".join(aux))
    foot = []
    if p.get("dai_han"):
        foot.append(f"{p['dai_han']['age_start']}–{p['dai_han']['age_end']} tuổi")
    if p.get("trang_sinh"):
        foot.append(p["trang_sinh"])
    if marks:
        foot.append("**" + " ".join(marks) + "**")
    lines.append(" · ".join(foot))
    return "<br>".join(cell(x) for x in lines if x)


def tu_vi_section(tv: dict, use_mermaid: bool) -> list[str]:
    c, hz, cal = tv["chart"], tv.get("horoscope") or {}, tv["calendar"]
    lunar = cal["lunar"]
    by = {p["branch"]: p for p in c["palaces"]}
    luu_items = (hz.get("luu_nien_sihua") or {}).get("items") or []
    luu = {s["star_han"]: s["type"] for s in luu_items}
    sihua = ", ".join(f"{s['star_vi']} {s['type']}" for s in c.get("year_sihua") or [])
    center = [
        f"**Âm lịch**<br>{lunar['day']}/{lunar['month']}{' nhuận' if lunar.get('is_leap_month') else ''} "
        f"năm {lunar['year_can_chi_vi']}<br>giờ {cal['hour_branch_vi']}",
        f"Mệnh ở **{c['menh']['branch_vi']}**<br>Thân ở ô {c['than']['palace_vi']}<br>{c['cuc']['name_vi']}",
        "**Tứ hóa năm sinh**<br>" + "<br>".join(f"{s['star_vi']} {s['type']}" for s in c.get("year_sihua") or []),
        (f"**Năm xem {hz['query_lunar_year']}**<br>{hz.get('year_can_chi_vi', '')} · {hz['nominal_age_tuoi_mu']} tuổi mụ"
         if hz.get("query_lunar_year") else ""),
    ]
    rows, k = [], 0
    for row in TUVI_LAYOUT:
        out = []
        for b in row:
            if b is None:
                out.append(center[k])
                k += 1
            else:
                out.append(_palace_cell(by[b], hz, luu) if b in by else "")
        rows.append(out)
    lines = ["## Lá số Tử Vi", ""]
    lines += table(rows, header=[" "] * 4, align=":---:")
    lines += ["",
              "> **Cách đọc.** Mỗi ô là một cung. Dòng đầu là tên cung và can chi; kế đó là sao chính kèm độ sáng, "
              "rồi phụ tinh. Chữ đậm sau tên sao là tứ hóa năm sinh; chữ nghiêng *lưu* là tứ hóa của năm xem. "
              "ĐH là đại hạn (vận 10 năm), TH là tiểu hạn (vận năm), TT là Thái Tuế. Dấu ° là sao an theo dị bản.",
              ""]
    if sihua:
        lines.append(f"- Tứ hóa năm sinh: {sihua}")
    if luu_items:
        lines.append(f"- Tứ hóa năm xem {hz.get('query_lunar_year', '')} (cách dùng thông dụng, Toàn Thư không có bài riêng): "
                     + ", ".join(f"{s['star_vi']} {s['type']}" for s in luu_items))
    if c.get("menh_chu"):
        lines.append(f"- Mệnh chủ: {c['menh_chu']['vi']}. Thân chủ: {c['than_chu']['vi']}")
    menh = next((p for p in c["palaces"] if p["name_vi"] == "Mệnh"), None)
    tp = (menh or {}).get("tam_phuong_tu_chinh") or {}
    if menh and tp:
        names = {p["name_vi"]: p for p in c["palaces"]}
        doi, hop = tp.get("doi_cung"), tp.get("tam_hop") or []

        def stars(n: str) -> str:
            ms = [s["vi"] for s in (names.get(n) or {}).get("main_stars") or []]
            return ", ".join(ms) if ms else "không có sao chính"

        lines += ["", "### Tam phương tứ chính của cung Mệnh", "",
                  "Bốn cung sách bảo xem cùng nhau: cung Mệnh, cung đối diện và hai cung tam hợp.", ""]
        lines += table([[f"**Mệnh** ({menh['branch_vi']})", "cung đang xem", stars("Mệnh")],
                        *([[f"**{doi}** ({names[doi]['branch_vi']})", "đối cung", stars(doi)]] if doi in names else []),
                        *[[f"**{n}** ({names[n]['branch_vi']})", "tam hợp", stars(n)] for n in hop if n in names]],
                       header=["Cung", "Vị trí", "Sao chính"])
        if use_mermaid:
            node = lambda i, n: f'  N{i}["{label(n)} · {label(names[n]["branch_vi"])}<br/>{label(stars(n))}"]'
            g = ["flowchart TD", node(0, "Mệnh")]
            if doi in names:
                g += [node(1, doi), "  N0 ---|đối cung| N1"]
            for i, n in enumerate([n for n in hop if n in names], start=2):
                g += [node(i, n), f"  N0 ---|tam hợp| N{i}"]
            g.append("  style N0 stroke-width:3px")
            lines += ["", *mermaid(g)]
    return lines


# ---------- Bát Tự ----------
def bat_tu_section(bt: dict, use_mermaid: bool) -> list[str]:
    P, dm = bt["pillars"], bt["day_master"]
    cols = [("year", "Trụ năm"), ("month", "Trụ tháng"), ("day", "Trụ ngày"), ("hour", "Trụ giờ")]
    row = lambda name, f: [f"**{name}**", *[cell(f(P[k], k)) for k, _ in cols]]
    hidden = lambda p, k: "<br>".join(
        f"{CAN_VI.get(s['stem'], s['stem'])} {s['stem']}" + (f" {s['ten_god']['vi']}" if s.get("ten_god") else "")
        + (" (bản khí)" if s.get("main_qi") else "") for s in p.get("hidden_stems") or [])
    rows = [
        row("Thập thần", lambda p, k: "**Nhật chủ**" if k == "day" else (p.get("stem_ten_god") or {}).get("vi", "")),
        row("Can", lambda p, k: f"**{p['stem']}** {CAN_VI.get(p['stem'], '')} · {p['stem_element']}"),
        row("Chi", lambda p, k: f"**{p['branch']}** {CHI_VI.get(p['branch'], '')} · {p['branch_element']}"),
        ["**Tàng can**", *[hidden(P[k], k) for k, _ in cols]],
        row("Nạp âm", lambda p, k: (p.get("nap_am") or {}).get("vi", "")),
        row("Trường sinh", lambda p, k: (p.get("truong_sinh") or {}).get("vi", "") + (" · Không vong" if p.get("void_by_day") else "")),
    ]
    lines = ["## Bát Tự (bốn trụ)", ""]
    lines += table(rows, header=[" ", *[n for _, n in cols]], align=":---:")
    lines += ["",
              f"> **Cách đọc.** Bốn cột là năm, tháng, ngày, giờ sinh. Can của trụ ngày là Nhật chủ, chữ đại diện cho "
              f"người xem: **{CAN_VI.get(dm['stem'], '')} {dm['stem']}** ({dm['polarity']} {dm['element']}). "
              "Thập thần là quan hệ của từng chữ với Nhật chủ.", ""]
    tally = (bt.get("element_tally_raw") or {}).get("counts") or {}
    if tally:
        lines += ["### Ngũ hành trong bốn trụ", "",
                  "Đếm thô 4 can và bản khí của 4 chi, mỗi chữ 1. Chỉ để nhìn nhanh, không phải kết luận vượng nhược.", ""]
        lines += table([[e, str(tally.get(e, 0)), "█" * int(tally.get(e, 0)) or "·"] for e in ELEMENTS],
                       header=["Hành", "Số chữ", "Hình"])
        if use_mermaid and any(tally.get(e) for e in ELEMENTS):
            lines += ["", *mermaid(["pie showData", "  title Ngũ hành trong bốn trụ",
                                    *[f'  "{e}" : {int(tally[e])}' for e in ELEMENTS if tally.get(e)]])]
        lines.append("")
    rels = bt.get("relations") or []
    pv = {"year": "năm", "month": "tháng", "day": "ngày", "hour": "giờ", "liunian": "năm xem", "dayun": "đại vận"}
    if rels:
        lines += ["### Hợp, xung, hình, hại", ""]
        lines += [f"- **{x['vi']}** {x.get('text_vi', '')}" + (f" (hóa {x['transforms_to']})" if x.get("transforms_to") else "")
                  + ": trụ " + " và ".join(pv.get(k, k) for k in x.get("between") or []) for x in rels]
        lines.append("")
    sats: dict[str, dict] = {}
    for t in bt.get("than_sat") or []:
        if t.get("at"):
            e = sats.setdefault(t["id"], {"vi": t["vi"], "at": []})
            e["at"] += [k for k in t["at"] if k not in e["at"]]
    if sats:
        lines += ["### Thần sát rơi vào bốn trụ", ""]
        lines += table([[e["vi"], ", ".join(pv.get(k, k) for k in ("year", "month", "day", "hour") if k in e["at"])]
                        for e in sats.values()], header=["Thần sát", "Ở trụ"])
        lines.append("")
    refs = []
    for t in bt.get("than_sat_tham_khao") or []:
        at = [k for k in ("year", "month", "day", "hour") if ((bt.get("pillars") or {}).get(k) or {}).get("branch") in (t.get("targets") or [])]
        if at:
            refs.append(f"- {t.get('basis_vi', '')}, {t.get('position_vi', '')}: {', '.join(t.get('targets_vi') or [])} ở trụ "
                        + ", ".join(pv[k] for k in at))
    if refs:
        lines += ["### Tham khảo: Nhận can âm (dị bản, không tính điểm)", ""] + refs + [""]
    dy, ln = bt.get("dayun") or {}, bt.get("liunian") or {}
    steps = dy.get("pillars") or []
    if steps:
        now = ln.get("dayun_in_effect_mid_year")
        way = "thuận" if dy.get("direction") == "FORWARD" else "nghịch"
        start = re.sub(r"(\d)\.(\d)", r"\1,\2", re.sub(r"\s*\(.*\)$", "", dy.get("start_age_vi") or ""))
        lines += ["### Đại vận (vận 10 năm)", "", f"Khởi vận lúc {start}, đi {way}."
                  + (f" Năm {ln['year']} đang ở vận **{ganzhi_vi(now)} {now}**." if now and ln.get("year") else ""), ""]
        lines += table([[("**▶** " if p["ganzhi"] == now else "") + f"{p['vi']} {p['ganzhi']}",
                         f"{int(p['start_age_years'])} tuổi", dmy(p.get("approx_start_local", "")),
                         (p.get("stem_ten_god") or {}).get("vi", "")] for p in steps],
                       header=["Đại vận", "Từ", "Bắt đầu (ước tính)", "Thập thần"])
        if use_mermaid:
            g = ["flowchart LR"]
            g += [f'  V{i}["{label(p["vi"])}<br/>{int(p["start_age_years"])} tuổi"]' for i, p in enumerate(steps)]
            g.append("  " + " --> ".join(f"V{i}" for i in range(len(steps))))
            g += [f"  style V{i} stroke-width:3px" for i, p in enumerate(steps) if p["ganzhi"] == now]
            lines += ["", *mermaid(g)]
    return lines


# ---------- Hướng nhà ----------
def huong_nha_section(nha: dict) -> list[str]:
    def grid(m: dict, dirs: list[dict]) -> list[str]:
        by = {d["gua"]: d for d in dirs}
        rows = []
        for r in BT_LAYOUT:
            out = []
            for g in r:
                if g is None:
                    out.append(f"**Cung {m['vi']}**<br>{m['group_vi']}<br>{m['ganzhi_vi']} · {m['yuan']['vi']}")
                else:
                    d, st = by[g], by[g]["star"]
                    out.append(f"**{d['direction_vi']}** ({d['gua_vi']})<br>{st['vi']}<br>*{BT_GROUP.get(st['group'], '')}*")
            rows.append(out)
        return table(rows, header=[" "] * 3, align=":---:")

    m = nha["menh"]
    lines = ["## Hướng nhà (Bát Trạch)", "", *grid(m, nha["directions"]), "",
             "> **Cách đọc.** Bảng xếp như la bàn, hướng Nam ở trên. Theo sách Dương Trạch Thập Thư: hướng có sao tốt "
             "thì đặt cửa, chỗ ở; hướng có sao xấu thì đặt chỗ phụ. Vợ chồng khác cung thì sách lấy cung người chồng."]
    good = [f"{d['direction_vi']} ({d['star']['vi']})" for d in nha["directions"] if d["star"]["group"] == "cat"]
    bad = [f"{d['direction_vi']} ({d['star']['vi']})" for d in nha["directions"] if d["star"]["group"] == "hung"]
    lines += ["", f"- Sao tốt ở: {', '.join(good)}", f"- Sao xấu ở: {', '.join(bad)}"]
    if nha.get("alt"):
        a = nha["alt"]
        lines += ["", f"### Nếu tính năm theo Lập Xuân ({a['menh']['ganzhi_vi']})", "",
                  "Sinh giữa Tết và Lập Xuân nên có hai cách lấy năm; sách không nói rõ lấy mốc nào.", "",
                  *grid(a["menh"], a["directions"])]
    return lines


def _footer(release: str) -> list[str]:
    return ["", "---", "",
            f"*Khảo Huyền Kinh {release}. Tra cứu theo sách cổ, để tham khảo. "
            "File này do người xem tự tải về; máy chủ không lưu ngày sinh.*", ""]


def la_so(inp: dict, run: Run, use_mermaid: bool) -> dict[str, Any]:
    tv = run("tu-vi", inp, "json")
    if not tv.get("ok"):
        return tv
    cal, ni = tv["calendar"], tv.get("normalized_input") or {}
    gender = inp.get("gender") or "nam"
    hhmm = str(inp.get("birth_time") or "")[-5:]
    # Ngày sinh thật: sinh 23:00–23:59 và chọn "tính sang ngày hôm sau" thì solar_date_used đã cộng một ngày;
    # Bát Tự tự áp late_zi_rule với ngày giờ thật, gửi ngày đã cộng thì trụ ngày lệch hai lần.
    sinh = cal["solar_date_used"]
    if cal.get("late_zi_applied"):
        sinh = (date.fromisoformat(sinh) - timedelta(days=1)).isoformat()
    bat_in = {"sex": gender, "birth_time": f"{sinh} {hhmm}"}
    for k in ("query_year", "utc_offset", "late_zi_rule"):
        if inp.get(k) not in (None, ""):
            bat_in[k] = inp[k]
    bt = run("bat-tu", bat_in, "json")
    yp = (bt.get("pillars") or {}).get("year") if bt.get("ok") else None
    try:
        nha = B.build({"year": cal["lunar"]["year"], "gender": gender,
                       **({"year_ganzhi_lichun": yp["stem"] + yp["branch"]} if yp else {})})
    except A.ApiError:
        nha = {"ok": False}
    so = run("van-menh", {**inp, "label": inp.get("label") or "Lá số"}, "md")

    lunar = cal["lunar"]
    name = cell(inp.get("label") or "")[:60]
    title = f"# Lá số{': ' + name if name else ''}"
    lunar_txt = (f"{lunar['day']} tháng {lunar['month']}{' nhuận' if lunar.get('is_leap_month') else ''} "
                 f"năm {lunar['year_can_chi_vi']} ({lunar['year']}), giờ {cal['hour_branch_vi']}")
    lines = [title, "", f"> {DISCLAIMER}", ""]
    lines += table([["Dương lịch", f"{dmy(sinh)}, {hhmm}"],
                    ["Âm lịch", lunar_txt],
                    ["Giới tính", "Nam" if gender == "nam" else "Nữ"],
                    ["Năm xem", str(ni.get("query_year") or inp.get("query_year") or "")],
                    ["Múi giờ", f"UTC+{ni.get('utc_offset', 7):g}"]], header=["Mục", "Giá trị"])
    lines += ["", "**Trong file này:** lá số Tử Vi, Bát Tự (bốn trụ), hướng nhà, rồi phần chữ chi tiết của Sổ vận mệnh "
              "(dòng thời gian, lời sách, ghi chú nguồn).", ""]
    if use_mermaid:
        lines += ["*Vài hình vẽ dùng Mermaid. Trình đọc không vẽ được thì sẽ hiện thành khối chữ; "
                  "nội dung ấy đã có sẵn ở bảng ngay phía trên hình.*", ""]
    lines += tu_vi_section(tv, use_mermaid)
    if bt.get("ok"):
        lines += ["", *bat_tu_section(bt, use_mermaid)]
    if nha.get("ok"):
        lines += ["", *huong_nha_section(nha)]
    if so.get("ok") and so.get("text"):
        body = so["text"].split("\n")
        # Bỏ tiêu đề và câu mở đầu của sổ (đã có ở đầu file), giữ nguyên các mục.
        start = next((i for i, x in enumerate(body) if x.startswith("## ")), None)
        if start is not None:
            lines += ["", "---", "", "# Sổ vận mệnh (phần chữ chi tiết)", "", *body[start:]]
    lines += _footer(tv.get("release") or A.release())
    slug = f"{sinh}-{'nam' if gender == 'nam' else 'nu'}"
    return {"ok": True, "schema": SCHEMA, "kind": "la-so", "mermaid": use_mermaid,
            "filename": f"khk-la-so-{slug}.md", "text": "\n".join(lines).rstrip() + "\n"}


# ---------- Mai Hoa ----------
def hex_art(bits: list[int], moving: list[int] | None = None) -> list[str]:
    """Vẽ quẻ từ trên xuống; bits[0] là hào sơ (dưới cùng)."""
    out = []
    for i in range(5, -1, -1):
        mark = "  ◀ hào động" if (i + 1) in (moving or []) else ""
        out.append(("━━━━━━━━━━━" if bits[i] else "━━━━   ━━━━") + f"   hào {i + 1}{mark}")
    return out


def mai_hoa(inp: dict, run: Run, use_mermaid: bool) -> dict[str, Any]:
    r = run("mai-hoa", inp, "json")
    if not r.get("ok"):
        return r
    main, changed, mutual, rel = r["main"], r["changed"], r["mutual"], r.get("relations") or {}
    t = r.get("time") or {}
    question = cell(r.get("question") or "")[:200]
    lines = ["# Quẻ Mai Hoa", "", f"> {DISCLAIMER}", ""]
    lines += table([["Việc hỏi", question],
                    ["Lúc khởi quẻ", f"{dmy(t.get('cast_time', ''))} {str(t.get('cast_time', ''))[-5:]}"],
                    ["Tháng, ngày", f"tháng {ganzhi_vi(t.get('month_ganzhi'))}, ngày {ganzhi_vi(t.get('day_ganzhi'))}"],
                    ["Cách khởi", "theo số đếm" if r.get("method") == "numbers" else "theo năm tháng ngày giờ"]],
                   header=["Mục", "Giá trị"])
    lines += ["", "## Quẻ", "", f"**Quẻ chủ: {main['name_vi']}** ({main['name']})", "",
              "```text", *hex_art(main["bits"], [r["moving_line"]]), "```", "",
              f"**Quẻ biến: {changed['name_vi']}** ({changed['name']})", "",
              "```text", *hex_art(changed["bits"]), "```", "",
              "> **Cách đọc.** Vạch liền là hào dương, vạch đứt là hào âm, đếm từ dưới lên. Hào động đổi âm dương "
              "thì quẻ chủ thành quẻ biến. Sách dùng quẻ chủ xem lúc đầu, quẻ hỗ xem diễn biến giữa chừng, "
              "quẻ biến xem kết cục.", ""]
    body, use = r["body"], r["use"]
    rows = [["Thể (người hỏi)", f"{body['vi']} {body['han']}, hành {body['element_vi']}", ""],
            ["Dụng (việc hỏi)", f"{use['vi']} {use['han']}, hành {use['element_vi']}",
             f"Dụng {rel['use']['relation_vi']}" if rel.get("use") else ""]]
    for key, name in (("mutual_upper", "Quẻ hỗ, phần trên"), ("mutual_lower", "Quẻ hỗ, phần dưới"), ("changed", "Quẻ biến")):
        if rel.get(key):
            tg = rel[key]["trigram"]
            rows.append([name, f"{tg['vi']} {tg['han']}, hành {tg['element_vi']}", rel[key]["relation_vi"]])
    lines += ["## Thể và Dụng", "", *table(rows, header=["Vai", "Quẻ đơn", "Quan hệ với Thể"]), ""]
    season = r.get("season") or {}
    if season.get("season_vi"):
        lines += [f"- Mùa lúc khởi quẻ: {season['season_vi']}", ""]
    if use_mermaid:
        lines += mermaid(["flowchart LR",
                          f'  A["Quẻ chủ<br/>{label(main["name_vi"])}"] --> B["Quẻ hỗ<br/>{label(mutual["name"])}"]',
                          f'  B --> C["Quẻ biến<br/>{label(changed["name_vi"])}"]']) + [""]
    notes = [re.sub(r"^[A-Z0-9_]+:\s*", "", str(w)) for w in r.get("warnings") or []]
    if notes:
        lines += ["## Ghi chú nguồn", "", *[f"- {n[:1].upper() + n[1:]}" for n in notes]]
    lines += _footer(A.release())
    day = re.sub(r"[^0-9]", "", str(t.get("cast_time", ""))[:10]) or "que"
    return {"ok": True, "schema": SCHEMA, "kind": "mai-hoa", "mermaid": use_mermaid,
            "filename": f"khk-mai-hoa-{day}.md", "text": "\n".join(lines).rstrip() + "\n"}


BUILDERS = {"la-so": la_so, "mai-hoa": mai_hoa}


def build(payload: Any, run: Any) -> dict[str, Any]:
    """`run(key, payload)` của server chỉ trả JSON; bản chữ (md, text) gọi thẳng `A.run_mon`."""
    if not isinstance(payload, dict):
        raise A.ApiError(400, "INPUT_NOT_OBJECT", "thân yêu cầu phải là một JSON object")
    kind, inp = payload.get("kind"), payload.get("input")
    if kind not in BUILDERS:
        raise A.ApiError(422, "KIND_INVALID", f"kind phải là một trong: {', '.join(KINDS)}")
    if not isinstance(inp, dict):
        raise A.ApiError(422, "INPUT_INVALID", "input là JSON object, giống dữ liệu gửi cho môn tương ứng")

    def call(key: str, pl: dict, fmt: str = "json") -> dict:
        return run(key, pl) if fmt == "json" else A.run_mon(key, pl, fmt)

    return BUILDERS[kind](inp, call, payload.get("mermaid") is not False)
