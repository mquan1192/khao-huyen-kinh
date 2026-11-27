"""Văn khấn KHK: kiểm dữ liệu và điền sẵn bài khấn.

    python knowledge/tools/van_khan.py --check                                  # kiểm cấu trúc, nguồn
    python knowledge/tools/van_khan.py --list                                   # liệt kê các lễ
    python knowledge/tools/van_khan.py --bai ong_tao --ngay 2027-01-29 \\
        --tin-chu "Nguyễn Văn A" --dia-chi "Quận 3, TP.HCM"                      # in bài đã điền

Dữ liệu ở knowledge/van_khan/: nguon.yaml (sổ nguồn), hanh_khien.yaml (12 vị Hành khiển), bai/*.yaml (mỗi lễ
một file). Ngày âm lịch, can chi lấy từ âm lịch Việt của KHK (skills/khk-tu-vi/scripts/vn_lunar.py, UTC+7).

Mô-đun không lưu tên, địa chỉ người dùng; chỉ điền vào bài rồi trả về.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from datetime import date, timedelta
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True

import yaml

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "knowledge" / "van_khan"
sys.path.insert(0, str(ROOT / "skills" / "khk-tu-vi" / "scripts"))
import vn_lunar  # noqa: E402

SCHEMA = "KHK_VAN_KHAN_V1"
NHOM = {"tet": "Tết, lễ trong năm", "vong_doi": "Giỗ, vòng đời", "thuong_ky": "Mùng 1, rằm",
        "nha_dat": "Nhà đất, làm ăn"}  # thứ tự hiện trên web
NGAY_KIEU = {"am_co_dinh", "giao_thua", "hang_thang", "ngay_mat", "tu_chon", "tiet_khi"}
LOAI_NGUON = {"co_thu", "sach_in", "bao", "dia_phuong"}
TIN_CAY = {"co_thu", "sach_in", "tuc_le"}
REQUIRED = ("id", "ten", "nhom", "ngay", "khi_cung", "sam_le", "trinh_tu", "bai_khan", "nguon", "tin_cay")
FIELDS = {  # chỗ trống người dùng tự điền
    "tin_chu": "tên người khấn", "dia_chi": "nơi ở", "ho": "họ của gia tiên", "nguoi_mat": "người được cúng",
    "ten_be": "tên bé",
}
AUTO = {"ngay_am", "thang_am", "nam_am", "ngay_can_chi", "nam_cu", "nam_moi",
        "hk_cu", "hb_cu", "pq_cu", "hk_moi", "hb_moi", "pq_moi"}
BLANK = "……"
STEMS_VI = ("Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý")
CHI_VI = ("Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi")
THANG_VI = ("Giêng", "Hai", "Ba", "Tư", "Năm", "Sáu", "Bảy", "Tám", "Chín", "Mười", "Mười một", "Chạp")
PLACEHOLDER = re.compile(r"\{([a-z_]+)\}")
MAX_FIELD = 120


class VanKhanError(ValueError):
    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code = code


def _yaml(p: Path) -> Any:
    return yaml.safe_load(p.read_text(encoding="utf-8"))


def load_nguon() -> dict[str, dict]:
    return {n["id"]: n for n in _yaml(DATA / "nguon.yaml")["nguon"]}


def load_hanh_khien() -> dict:
    return _yaml(DATA / "hanh_khien.yaml")


def load_bai() -> dict[str, dict]:
    out = {}
    for p in sorted((DATA / "bai").glob("*.yaml")):
        b = _yaml(p)
        out[b["id"]] = b
    return out


# ---------------- lịch ----------------
def year_ganzhi(lunar_year: int) -> str:
    return f"{STEMS_VI[(lunar_year - 4) % 10]} {CHI_VI[(lunar_year - 4) % 12]}"


def day_ganzhi(d: date) -> str:
    """Can chi ngày theo số ngày Julius: 1/1/2000 là ngày Mậu Ngọ."""
    jd = d.toordinal() + 1721425  # ordinal → JDN
    return f"{STEMS_VI[(jd + 9) % 10]} {CHI_VI[(jd + 1) % 12]}"


def thang_vi(month: int, leap: bool) -> str:
    return THANG_VI[month - 1] + (" nhuận" if leap else "")


def lunar_of(d: date) -> vn_lunar.LunarDate:
    try:
        return vn_lunar.solar_to_lunar(d.day, d.month, d.year)
    except vn_lunar.CalendarRangeError as e:
        raise VanKhanError("DATE_OUT_OF_RANGE", str(e)) from e


def solar_of(year: int, month: int, day: int, leap: bool = False) -> date:
    dd, mm, yy = vn_lunar.lunar_to_solar(day, month, year, leap)
    return date(yy, mm, dd)


def last_day_of_lunar_year(lunar_year: int) -> date:
    """Ngày cuối tháng Chạp (29 hoặc 30): hôm trước mùng 1 Tết năm sau."""
    return solar_of(lunar_year + 1, 1, 1) - timedelta(days=1)


def hanh_khien_of(lunar_year: int) -> dict[str, str]:
    return load_hanh_khien()["nam"][CHI_VI[(lunar_year - 4) % 12]]


def suggest_date(bai: dict, today: date) -> date:
    """Ngày gợi ý gần nhất từ hôm nay (kể cả hôm nay) cho lễ có ngày âm cố định."""
    kind = bai["ngay"]["kieu"]
    lt = lunar_of(today)
    if kind == "am_co_dinh":
        m, dday = bai["ngay"]["thang"], bai["ngay"]["ngay"]
        for y in (lt.year, lt.year + 1):
            cand = last_day_of_lunar_year(y) if (m == 12 and dday == 30) else solar_of(y, m, dday)
            if cand >= today:
                return cand
    if kind == "giao_thua":
        for y in (lt.year, lt.year + 1):
            cand = last_day_of_lunar_year(y)
            if cand >= today:
                return cand
    if kind == "tiet_khi":  # ví dụ Thanh minh: ngày giao tiết theo giờ Việt Nam (UTC+7)
        sys.path.insert(0, str(ROOT / "skills" / "khk-lich" / "scripts"))
        import khk_lich  # noqa: E402  nạp muộn, chỉ lễ theo tiết khí cần
        lon = bai["ngay"]["kinh_do"]
        for y in (today.year, today.year + 1):
            for t in khk_lich.terms_in_year(y):
                cand = t.local(7.0).date()
                if t.longitude == lon and cand >= today:
                    return cand
    if kind == "hang_thang":
        for n in range(0, 32):
            d = today + timedelta(days=n)
            if lunar_of(d).day in bai["ngay"]["ngay"]:
                return d
    return today


def auto_fields(bai: dict, d: date) -> dict[str, str]:
    lt = lunar_of(d)
    out = {"ngay_am": str(lt.day), "thang_am": thang_vi(lt.month, lt.is_leap), "nam_am": year_ganzhi(lt.year),
           "ngay_can_chi": day_ganzhi(d)}
    if bai["ngay"]["kieu"] == "giao_thua":
        old = lt.year if lt.month == 12 else lt.year - 1  # đêm 30 Chạp hoặc ngày mùng 1 đều ra cùng một giao thừa
        cu, moi = hanh_khien_of(old), hanh_khien_of(old + 1)
        out.update(nam_cu=year_ganzhi(old), nam_moi=year_ganzhi(old + 1),
                   hk_cu=cu["hanh_khien"], hb_cu=cu["hanh_binh"], pq_cu=cu["phan_quan"],
                   hk_moi=moi["hanh_khien"], hb_moi=moi["hanh_binh"], pq_moi=moi["phan_quan"])
    return out


# ---------------- điền bài ----------------
def _clean(v: Any, key: str) -> str:
    if v is None:
        return ""
    if not isinstance(v, str):
        raise VanKhanError("FIELD_INVALID", f"{key} phải là chuỗi")
    v = " ".join(v.split())
    if len(v) > MAX_FIELD:
        raise VanKhanError("FIELD_TOO_LONG", f"{key} dài quá {MAX_FIELD} ký tự")
    return v


def fill(bai_id: str, ngay: date | None = None, fields: dict[str, Any] | None = None, phat: bool = True,
         today: date | None = None, keep_user: bool = False) -> dict[str, Any]:
    """Điền bài khấn. keep_user=True: giữ nguyên chỗ trống người dùng ({tin_chu}…) để trình duyệt tự điền,
    nhờ vậy tên và địa chỉ không phải gửi lên máy chủ."""
    all_bai = load_bai()
    if bai_id not in all_bai:
        raise VanKhanError("BAI_UNKNOWN", f"không có lễ {bai_id!r}")
    bai = all_bai[bai_id]
    fields = fields or {}
    unknown = set(fields) - set(FIELDS)
    if unknown:
        raise VanKhanError("FIELD_UNKNOWN", "trường không dùng: " + ", ".join(sorted(unknown)))
    user = {k: _clean(fields.get(k), k) for k in FIELDS}
    d = ngay or suggest_date(bai, today or date.today())
    vals = auto_fields(bai, d)
    missing: list[str] = []
    used: list[str] = []
    sections = []
    for bk in bai["bai_khan"]:
        lines = []
        for raw in bk["loi"].rstrip("\n").split("\n"):
            if raw.startswith("[phat]"):
                if not phat:
                    continue
                raw = raw[len("[phat]"):]

            def rep(m: re.Match) -> str:
                k = m.group(1)
                if k in vals:
                    return vals[k]
                if k not in used:
                    used.append(k)
                if keep_user:
                    return m.group(0)
                if user.get(k):
                    return user[k]
                if k not in missing:
                    missing.append(k)
                return BLANK
            lines.append(PLACEHOLDER.sub(rep, raw))
        sections.append({"id": bk["id"], "ten": bk["ten"], "noi_khan": bk.get("noi_khan"), "loi": lines})
    lt = lunar_of(d)
    nguon = load_nguon()
    return {
        "ok": True, "schema": SCHEMA, "id": bai["id"], "ten": bai["ten"], "nhom": bai["nhom"],
        "ngay": {"duong": d.isoformat(), "am": {"day": lt.day, "month": lt.month, "is_leap": lt.is_leap,
                                                  "year": lt.year, "year_vi": year_ganzhi(lt.year)},
                 "can_chi_ngay": vals["ngay_can_chi"], "tu_chon": ngay is not None},
        "khi_cung": bai["khi_cung"], "y_nghia": bai.get("y_nghia"),
        "sam_le": bai["sam_le"], "trinh_tu": bai["trinh_tu"], "bai_khan": sections,
        "con_trong": [{"key": k, "vi": FIELDS[k]} for k in missing],
        "truong": [{"key": k, "vi": FIELDS[k]} for k in used],
        "ghi_chu": bai.get("ghi_chu", []), "di_ban": bai.get("di_ban", []),
        "nguon": [{"id": n, "ten": nguon[n]["ten"], "url": nguon[n].get("url"), "loai": nguon[n]["loai"]}
                  for n in bai["nguon"]],
        "boundaries": {"rule_type": "FOLK_CUSTOM", "predictive_claim": False, "personal_data_stored": False,
                       "note": "Bản phổ thông đã đối chiếu, lấy lối miền Nam làm gốc. Nhà có lệ riêng thì theo lệ nhà."},
    }


def listing() -> list[dict[str, Any]]:
    """Các lễ theo thứ tự nhóm (NHOM) rồi thu_tu; kèm câu đầu của khi_cung để hiện trên thẻ."""
    order = list(NHOM)
    rows = sorted(load_bai().values(), key=lambda b: (order.index(b["nhom"]), b.get("thu_tu", 99), b["id"]))
    return [{"id": b["id"], "ten": b["ten"], "nhom": b["nhom"], "nhom_vi": NHOM[b["nhom"]],
             "khi": b["khi_cung"].split(". ")[0].rstrip(".") + "."} for b in rows]


# ---------------- kiểm ----------------
def validate() -> list[str]:
    errs: list[str] = []
    nguon = load_nguon()
    for n in nguon.values():
        if n.get("loai") not in LOAI_NGUON:
            errs.append(f"nguon {n.get('id')}: loai lạ {n.get('loai')!r}")
        if n.get("loai") in {"bao", "dia_phuong", "co_thu"} and not str(n.get("url", "")).startswith("http"):
            errs.append(f"nguon {n['id']}: thiếu url")
    hk = load_hanh_khien()
    if list(hk["nam"]) != list(CHI_VI):
        errs.append("hanh_khien: phải đủ 12 chi theo thứ tự Tý → Hợi")
    for v in hk["nam"].values():
        if set(v) != {"hanh_khien", "hanh_binh", "phan_quan"}:
            errs.append(f"hanh_khien: thiếu trường ở {v}")
    for src in hk["nguon_doi_chieu"]:
        if src not in nguon:
            errs.append(f"hanh_khien: nguồn {src} không có trong nguon.yaml")
    for db in hk["di_ban"]:
        if hk["nam"][db["nam"]][db["muc"]] != db["chon"]:
            errs.append(f"hanh_khien: dị bản {db['nam']}/{db['muc']} chọn {db['chon']} nhưng bảng ghi khác")
        votes = {k: len(v) for k, v in db["phieu"].items()}
        if votes.get(db["chon"], 0) != max(votes.values()):
            errs.append(f"hanh_khien: {db['nam']}/{db['muc']} không chọn cách nhiều phiếu nhất")
        for ids in db["phieu"].values():
            errs += [f"hanh_khien: phiếu {i} không có trong nguon.yaml" for i in ids if i not in nguon]
    ids = set()
    for p in sorted((DATA / "bai").glob("*.yaml")):
        b = _yaml(p)
        bid = b.get("id", p.stem)
        if bid != p.stem:
            errs.append(f"{p.name}: id phải trùng tên file")
        if bid in ids:
            errs.append(f"{bid}: id trùng")
        ids.add(bid)
        errs += [f"{bid}: thiếu {k}" for k in REQUIRED if k not in b]
        if not isinstance(b.get("thu_tu", 0), int):
            errs.append(f"{bid}: thu_tu phải là số nguyên")
        if b.get("nhom") not in NHOM:
            errs.append(f"{bid}: nhom lạ")
        if b.get("ngay", {}).get("kieu") not in NGAY_KIEU:
            errs.append(f"{bid}: ngay.kieu lạ")
        if b.get("tin_cay") not in TIN_CAY:
            errs.append(f"{bid}: tin_cay lạ")
        errs += [f"{bid}: nguồn {n} không có trong nguon.yaml" for n in b.get("nguon", []) if n not in nguon]
        if sum(1 for n in b.get("nguon", []) if nguon.get(n, {}).get("loai") != "sach_in") < 2:
            errs.append(f"{bid}: cần ít nhất 2 nguồn đọc được (không tính sach_in)")
        if not set(b.get("sam_le", {})) <= {"chung", "nam", "bac", "trung"}:
            errs.append(f"{bid}: sam_le chỉ có chung, nam, bac, trung")
        text = json.dumps(b, ensure_ascii=False)
        for m in re.finditer(r"\(([a-z]+_[a-z_]+)\)", text):  # mã nguồn trích trong lời ghi, ví dụ (vne_tao)
            if m.group(1) not in nguon:
                errs.append(f"{bid}: trích nguồn ({m.group(1)}) không có trong nguon.yaml")
        for bk in b.get("bai_khan", []):
            for k in PLACEHOLDER.findall(bk.get("loi", "")):
                if k not in FIELDS and k not in AUTO:
                    errs.append(f"{bid}/{bk.get('id')}: chỗ trống lạ {{{k}}}")
            if b.get("ngay", {}).get("kieu") != "giao_thua" and re.search(r"\{(nam_cu|nam_moi|hk_|hb_|pq_)", bk.get("loi", "")):
                errs.append(f"{bid}/{bk.get('id')}: chỗ trống năm cũ/mới chỉ dùng cho giao thừa")
    return errs


def _print_text(r: dict) -> None:
    am = r["ngay"]["am"]
    print(f"# {r['ten']}\nNgày {r['ngay']['duong']} (âm {am['day']}/{am['month']}{' nhuận' if am['is_leap'] else ''}, "
          f"năm {am['year_vi']})\n")
    for s in r["bai_khan"]:
        print(f"## {s['ten']}\n")
        print("\n".join(s["loi"]) + "\n")
    if r["con_trong"]:
        print("Còn trống: " + ", ".join(x["vi"] for x in r["con_trong"]))


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--bai")
    ap.add_argument("--ngay", help="ngày dương YYYY-MM-DD; bỏ trống thì lấy ngày gần nhất của lễ")
    ap.add_argument("--tin-chu")
    ap.add_argument("--dia-chi")
    ap.add_argument("--ho")
    ap.add_argument("--nguoi-mat")
    ap.add_argument("--khong-phat", action="store_true", help="bỏ các câu Nam mô")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    if a.check:
        errs = validate()
        print(json.dumps({"ok": not errs, "errors": errs, "bai": len(load_bai())}, ensure_ascii=False))
        return 1 if errs else 0
    if a.list:
        print(json.dumps(listing(), ensure_ascii=False, indent=1))
        return 0
    if not a.bai:
        ap.error("cần --check, --list hoặc --bai")
    try:
        d = date.fromisoformat(a.ngay) if a.ngay else None
        fields = {k: v for k, v in {"tin_chu": a.tin_chu, "dia_chi": a.dia_chi, "ho": a.ho,
                                    "nguoi_mat": a.nguoi_mat}.items() if v}
        r = fill(a.bai, d, fields, phat=not a.khong_phat)
    except (VanKhanError, ValueError) as e:
        print(json.dumps({"ok": False, "error": {"code": getattr(e, "code", "INPUT_INVALID"), "message": str(e)}},
                         ensure_ascii=False))
        return 2
    if a.json:
        print(json.dumps(r, ensure_ascii=False, indent=1))
    else:
        _print_text(r)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
