"""Phong thủy: 24 sơn, Tam nguyên cửu vận, sao năm (Tử Bạch) bay cửu cung. Chỉ là khung tra cứu, không chấm nhà.

    python knowledge/tools/phong_thuy.py --check
    python knowledge/tools/phong_thuy.py --huong 172.5        # độ la bàn của hướng nhà (mặt nhà nhìn ra)
    python knowledge/tools/phong_thuy.py --nam 2026           # vận và sao năm
    python knowledge/tools/phong_thuy.py --the-dat thanh_long,truoc_cao   # bảng kiểm thế đất quanh nhà
    python knowledge/tools/phong_thuy.py --bo-tri 坎           # sách dặn bố trí nhà thế nào cho người cung Khảm

Nguồn ở knowledge/phong_thuy/nguon.yaml. Chỗ nào là suy luận của KHK thì kết quả ghi rõ trong "ghi_chu".
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True

import yaml

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "knowledge" / "phong_thuy"
SCHEMA = "KHK_PHONG_THUY_V1"

# Thứ tự vòng 24 long theo 天玉經內傳 (tnk), nối hai đoạn "子癸丑艮…坤申" và "申庚酉辛戌乾亥壬".
TNK_ORDER = "子癸丑艮寅甲卯乙辰巽巳丙午丁未坤申" + "庚酉辛戌乾亥壬"
# Tam nguyên theo 陽宅十書 (dttt): mỗi nguyên 60 năm, Thượng nguyên mở từ năm Giáp Tý 1504, vòng 180 năm.
YUAN_EPOCH = 1504
YUAN = (("上元", "Thượng nguyên"), ("中元", "Trung nguyên"), ("下元", "Hạ nguyên"))
VAN_YEARS = 20  # 60 năm một nguyên chia ba vận (xem ghi chú VAN_NOTE)
YUAN_NOTE = ("Tam nguyên 180 năm, mỗi nguyên 60 năm; Giáp Tý 1684 là Thượng nguyên (xkbf quyển 8, dttt quyển 675), "
             "nên 1864 và 2044 cũng là Thượng nguyên.")
VAN_NOTE = ("Mỗi nguyên chia 3 vận, mỗi vận 20 năm, cả vòng 9 vận ứng cửu tinh. "
            "(Suy luận từ dữ liệu hiện có: kho sách đã đọc chưa có câu nào nói vận 20 năm; "
            "cách chia này theo các sách Huyền Không đời sau, chờ Thẩm Thị Huyền Không Học.)")
YEAR_NOTE = ("Năm phong thủy đổi ở Lập Xuân, không ở Tết: xkbf và yhj gọi Lập Xuân là lúc \"新舊歲官交承\". "
             "Sinh hay làm việc giữa Tết và Lập Xuân thì tính theo năm cũ. Sách nói gián tiếp, 2 sách đồng ý, 0 sách khác.")
NIEN_NOTE = ("Sao năm vào trung cung rồi bay thuận theo Lạc thư: giữa, Càn, Đoài, Cấn, Ly, Khảm, Khôn, Chấn, Tốn "
             "(xkbf quyển 8, yhj). Giáp Tý Thượng nguyên Nhất Bạch, Trung nguyên Tứ Lục, Hạ nguyên Thất Xích; "
             "mỗi năm lùi một sao.")
# Đường bay thuận của cửu tinh (xkbf quyển 8: 「甲子一白入中宫二黑在乾三碧在兌四緑在艮五黄在離六白在坎七赤在坤八白在震九紫在巽」).
LUO_PATH = ("中", "乾", "兌", "艮", "離", "坎", "坤", "震", "巽")
CUNG_VI = {"中": "Trung cung", "乾": "Càn", "兌": "Đoài", "艮": "Cấn", "離": "Ly", "坎": "Khảm", "坤": "Khôn", "震": "Chấn", "巽": "Tốn"}
CUNG_PHUONG = {"中": "Giữa", "乾": "Tây Bắc", "兌": "Tây", "艮": "Đông Bắc", "離": "Nam", "坎": "Bắc", "坤": "Tây Nam", "震": "Đông", "巽": "Đông Nam"}
NIEN_EPOCH = 1684  # 康熙二十三年甲子, Thượng nguyên, Nhất Bạch vào giữa (xkbf quyển 8)
NINE_STAR = ("Nhất Bạch", "Nhị Hắc", "Tam Bích", "Tứ Lục", "Ngũ Hoàng", "Lục Bạch", "Thất Xích", "Bát Bạch", "Cửu Tử")
MIN_YEAR, MAX_YEAR = 1504, 2400


class PhongThuyError(ValueError):
    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code = code


def _yaml(name: str) -> Any:
    return yaml.safe_load((DATA / name).read_text(encoding="utf-8"))


def load_son() -> list[dict]:
    return _yaml("son24.yaml")["son"]


def load_the_dat() -> dict:
    return _yaml("the_dat.yaml")


def load_bo_tri() -> dict:
    return _yaml("bo_tri.yaml")


def load_nguon() -> dict[str, dict]:
    return {n["id"]: n for n in _yaml("nguon.yaml")["nguon"]}


def _norm(deg: Any) -> float:
    if isinstance(deg, bool) or not isinstance(deg, (int, float)):
        raise PhongThuyError("DEGREE_INVALID", "độ la bàn phải là số")
    if deg != deg or deg in (float("inf"), float("-inf")):
        raise PhongThuyError("DEGREE_INVALID", "độ la bàn phải là số hữu hạn")
    return float(deg) % 360.0


def son_at(deg: Any) -> dict[str, Any]:
    """Sơn chứa độ `deg`, độ lệch khỏi tâm sơn (âm là lệch về phía ngược chiều kim đồng hồ) và sơn kề phía lệch."""
    d = _norm(deg)
    son = load_son()
    # Tâm Tý ở 0 độ, mỗi sơn 15 độ: sơn thứ k (từ Nhâm) phủ [337.5 + 15k, 352.5 + 15k).
    k = int(((d - 337.5) % 360.0) // 15)
    s = son[k]
    off = (d - s["tam"] + 180.0) % 360.0 - 180.0
    side = son[(k + (1 if off >= 0 else -1)) % 24]
    return {**s, "do": round(d, 2), "lech": round(off, 2), "ke": {"han": side["han"], "vi": side["vi"]}}


def toa_huong(huong_deg: Any) -> dict[str, Any]:
    """Hướng là phía mặt nhà nhìn ra; tọa là phía sau lưng, đối 180 độ."""
    h = son_at(huong_deg)
    t = son_at(_norm(huong_deg) + 180.0)
    return {"ok": True, "schema": SCHEMA, "huong": h, "toa": t,
            "goi": f"Tọa {t['vi']} hướng {h['vi']}",
            "ghi_chu": ["Mỗi quái quản 3 sơn, 24 sơn chia đều mỗi sơn 15 độ, Tý ở giữa chính Bắc (xkbf quyển 33, quyển 12).",
                        "Độ đo bằng la bàn theo Bắc từ, đọc ở vòng Chính châm (正針) như xkbf dặn khi định hướng; "
                        "KHK không tự đổi sang Bắc thật.",
                        "Khi độ nằm sát ranh hai sơn, đo lại ở vài chỗ trong nhà; KHK chưa tính kiêm hướng, để bước sau."]}


def van_of(year: Any) -> dict[str, Any]:
    if isinstance(year, bool) or not isinstance(year, int):
        raise PhongThuyError("YEAR_INVALID", "năm phải là số nguyên")
    if not MIN_YEAR <= year <= MAX_YEAR:
        raise PhongThuyError("YEAR_OUT_OF_RANGE", f"năm phải trong {MIN_YEAR}–{MAX_YEAR}")
    k = (year - YUAN_EPOCH) % 180
    y, n = k // 60, k % 60
    van = y * 3 + n // VAN_YEARS + 1
    start = year - k % VAN_YEARS
    return {"ok": True, "schema": SCHEMA, "nam": year,
            "nguyen": {"han": YUAN[y][0], "vi": YUAN[y][1], "tu": year - n, "den": year - n + 59},
            "van": {"so": van, "sao": NINE_STAR[van - 1], "tu": start, "den": start + VAN_YEARS - 1},
            "nien": nien_tinh(year),
            "ghi_chu": [YUAN_NOTE, VAN_NOTE, YEAR_NOTE, NIEN_NOTE]}


def nien_tinh(year: int) -> dict[str, Any]:
    """Sao năm (Tử Bạch) vào trung cung và cửu cung bay thuận. Năm tính từ Lập Xuân."""
    s = (1 - (year - NIEN_EPOCH)) % 9 or 9
    cung = [{"cung": c, "vi": CUNG_VI[c], "phuong": CUNG_PHUONG[c], "so": (s - 1 + i) % 9 + 1,
             "sao": NINE_STAR[(s - 1 + i) % 9]} for i, c in enumerate(LUO_PATH)]
    return {"so": s, "sao": NINE_STAR[s - 1], "cung": cung}


LOAI_THE_DAT = {"cat": "Sách nói tốt", "hung": "Sách nói kỵ", "ghi": "Sách nói tùy lúc"}


def the_dat(chon: Any = None) -> dict[str, Any]:
    """Bảng kiểm thế đất (dttt, 論宅外形第一). `chon` là các mục người dùng thấy đúng với nhà mình; chỉ đếm, không chấm điểm."""
    d = load_the_dat()
    ids = [m["id"] for m in d["muc"]]
    if chon is None:
        chon = []
    if not isinstance(chon, list) or not all(isinstance(x, str) for x in chon):
        raise PhongThuyError("CHON_INVALID", "chon là danh sách mã mục")
    lost = sorted(set(chon) - set(ids))
    if lost:
        raise PhongThuyError("CHON_UNKNOWN", "mã mục không có: " + ", ".join(lost))
    hit = [m for m in d["muc"] if m["id"] in set(chon)]
    tu_linh = [m["id"] for m in d["muc"] if m["nhom"] == "tu_linh"]
    dem = {k: sum(1 for m in hit if m["loai"] == k) for k in LOAI_THE_DAT}
    return {"ok": True, "schema": SCHEMA,
            "nguon": {"id": d["nguon"], "quyen": d["quyen"], "muc": d["muc_sach"]},
            "loai": LOAI_THE_DAT,
            "nhom": [{"key": g["key"], "ten": g["ten"], "ghi": g.get("ghi")} for g in d["nhom"]],
            "muc": [{k: m[k] for k in ("id", "nhom", "loai", "han", "viec", "dich")} for m in d["muc"]],
            "chon": [m["id"] for m in hit], "dem": dem,
            "du_tu_linh": bool(tu_linh) and all(x in set(chon) for x in tu_linh),
            "ghi_chu": ["Câu sách theo dttt quyển 675, mục 論宅外形第一; chỉ một sách, chưa đối chiếu sách thứ hai.",
                        "Trước, sau, trái, phải tính khi đứng trong nhà nhìn ra cửa chính. (Suy luận từ dữ liệu hiện có: "
                        "sách không nói đứng ở đâu.)",
                        "KHK chỉ đếm số câu sách khớp, không cộng thành điểm và không kết luận nhà tốt hay xấu."]}


GUA8 = "乾坎艮震巽離坤兌"
SAO_KEY = "生天延伏禍六五絕"
BO_TRI_VIEC = ("o", "trach", "cua", "loi", "gieng", "bep", "coi_xay", "chuong", "nuoc")


def bo_tri(cung: Any) -> dict[str, Any]:
    """Lời sách dặn bố trí nhà cho người có cung mệnh `cung` (một chữ trong 乾坎艮震巽離坤兌). Chỉ chép và dịch, không chấm."""
    if not isinstance(cung, str) or len(cung) != 1 or cung not in GUA8:
        raise PhongThuyError("CUNG_INVALID", "cung là một trong 乾 坎 艮 震 巽 離 坤 兌")
    d = load_bo_tri()
    c = d["cung"][cung]
    muc = []
    for m in c["muc"]:
        row = {"viec": m["viec"], "ten": d["viec"][m["viec"]], "han": m["han"], "dich": m["dich"]}
        if m.get("phuong"):
            row["phuong"] = [{"cung": g, "vi": CUNG_VI[g], "phuong": CUNG_PHUONG[g], "sao": s}
                             for g, s in zip(m["phuong"], m["sao"])]
        if m.get("ky"):
            row["ky"] = [{"cung": g, "vi": CUNG_VI[g], "phuong": CUNG_PHUONG[g]} for g in m["ky"]]
        if m.get("ghi"):
            row["ghi"] = m["ghi"]
        muc.append(row)
    return {"ok": True, "schema": SCHEMA, "cung": cung, "vi": CUNG_VI[cung], "nhom": c["nhom"], "quyet": c["quyet"],
            "nguon": {"id": d["nguon"], "quyen": d["quyen"], "muc": d["muc_sach"]},
            "muc": muc,
            "nguyen_tac": [{k: x[k] for k in ("id", "han", "dich")} for x in d["nguyen_tac"]],
            "vo_chong": d["vo_chong"],
            "ghi_chu": ["Lời sách theo dttt quyển 675, thiên 論福元第二; chỉ một sách, chưa đối chiếu sách thứ hai.",
                        "Sách viết cho nhà có sân, nhiều dãy: \"dãy phía nam\" là dãy nhà nằm ở phía nam của sân. "
                        "(Suy luận từ dữ liệu hiện có: sách không định nghĩa.)",
                        "Áp cho nhà ống, chung cư ngày nay là cách hiểu của người đọc; KHK chỉ chép và dịch lời sách, "
                        "không kết luận nhà tốt hay xấu."]}


def _validate_bo_tri(nguon: dict[str, dict]) -> list[str]:
    errs: list[str] = []
    d = load_bo_tri()
    if d["nguon"] not in nguon:
        errs.append(f"bo_tri: nguồn {d['nguon']} không có trong nguon.yaml")
    if set(d["cung"]) != set(GUA8):
        errs.append("bo_tri: phải đủ 8 cung")
    for x in d["nguyen_tac"]:
        if not all(x.get(k) for k in ("id", "han", "dich")):
            errs.append(f"bo_tri: nguyên tắc {x.get('id')} thiếu trường")
    for k in ("dong", "tay"):
        if not all(d["vo_chong"].get(k, {}).get(f) for f in ("ten", "han", "dich")):
            errs.append(f"bo_tri: vo_chong.{k} thiếu trường")
    for g, c in d["cung"].items():
        if c.get("nhom") != ("dong" if g in "震巽坎離" else "tay"):
            errs.append(f"bo_tri: {g} sai nhóm")
        if len(c.get("quyet", "")) != 8 or c["quyet"][0] != g:
            errs.append(f"bo_tri: {g} câu quyết phải 8 chữ, mở bằng tên cung")
        if sorted(m["viec"] for m in c["muc"]) != sorted(BO_TRI_VIEC):
            errs.append(f"bo_tri: {g} phải có đủ 9 việc, mỗi việc một mục")
        for m in c["muc"]:
            if m["viec"] not in d["viec"] or not m.get("han") or not m.get("dich"):
                errs.append(f"bo_tri: {g}/{m.get('viec')} thiếu trường")
            ph, sao = m.get("phuong") or [], m.get("sao") or []
            if len(ph) != len(sao) or any(p not in GUA8 for p in ph) or any(s is not None and s not in SAO_KEY for s in sao):
                errs.append(f"bo_tri: {g}/{m['viec']} phuong và sao không khớp")
            # Sao sách gọi tên phải khớp câu quyết du niên của chính cung đó (đếm theo vòng 乾坎艮震巽離坤兌).
            i = GUA8.index(g)
            ring = {g: "伏"} | {GUA8[(i + k + 1) % 8]: c["quyet"][k + 1] for k in range(7)}
            for p, s in zip(ph, sao):
                if s is not None and p in GUA8 and ring[p] != s:
                    errs.append(f"bo_tri: {g}/{m['viec']} sách gọi {p} là {s}, câu quyết cho {ring[p]}")
    return errs


def validate() -> list[str]:
    errs: list[str] = []
    nguon = load_nguon()
    son = load_son()
    if len(son) != 24:
        errs.append("son24: phải có 24 sơn")
        return errs
    ring = "".join(s["han"] for s in son)
    if ring[1:] + ring[0] != TNK_ORDER:
        errs.append("son24: thứ tự khác thứ tự vòng của tnk")
    for i, s in enumerate(son):
        if s["tam"] != (345 + 15 * i) % 360:
            errs.append(f"son24: {s['han']} tâm {s['tam']} sai")
        mid = son[(i // 3) * 3 + 1]["han"]  # sơn giữa nhóm là chính phương của quái
        if s["que"] != {"子": "坎", "艮": "艮", "卯": "震", "巽": "巽", "午": "離", "坤": "坤", "酉": "兌", "乾": "乾"}.get(mid):
            errs.append(f"son24: {s['han']} không thuộc quái của {mid}")
    for i in range(0, 24, 3):
        if len({x["que"] for x in son[i:i + 3]}) != 1:
            errs.append(f"son24: ba sơn từ {son[i]['han']} khác quái")
    if [c["so"] for c in nien_tinh(NIEN_EPOCH)["cung"]] != list(range(1, 10)):
        errs.append("nien_tinh: Giáp Tý 1684 phải là Nhất Bạch vào giữa, Nhị Hắc ở Càn…")
    td = load_the_dat()
    keys = {g["key"] for g in td["nhom"]}
    seen: set[str] = set()
    if td["nguon"] not in nguon:
        errs.append(f"the_dat: nguồn {td['nguon']} không có trong nguon.yaml")
    for m in td["muc"]:
        if m["id"] in seen:
            errs.append(f"the_dat: trùng mã {m['id']}")
        seen.add(m["id"])
        if m["nhom"] not in keys or m["loai"] not in LOAI_THE_DAT or not all(m.get(k) for k in ("han", "viec", "dich")):
            errs.append(f"the_dat: mục {m['id']} thiếu trường hoặc sai nhóm, loại")
    errs += _validate_bo_tri(nguon)
    for need in ("tnk", "dttt", "tnnc", "xkbf", "yhj"):
        if need not in nguon:
            errs.append(f"nguon: thiếu {need}")
    return errs


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true")
    p.add_argument("--huong", type=float, help="độ la bàn của hướng nhà")
    p.add_argument("--nam", type=int)
    p.add_argument("--the-dat", help="các mã mục thế đất, cách nhau bằng dấu phẩy")
    p.add_argument("--bo-tri", help="cung mệnh, một chữ trong 乾坎艮震巽離坤兌")
    a = p.parse_args(argv)
    try:
        if a.check:
            errs = validate()
            print(json.dumps({"ok": not errs, "errors": errs}, ensure_ascii=False))
            return 1 if errs else 0
        if a.huong is not None:
            print(json.dumps(toa_huong(a.huong), ensure_ascii=False, indent=1))
            return 0
        if a.the_dat is not None:
            r = the_dat([x for x in a.the_dat.split(",") if x])
            print(json.dumps({k: r[k] for k in ("ok", "chon", "dem", "du_tu_linh", "ghi_chu")}, ensure_ascii=False, indent=1))
            return 0
        if a.bo_tri is not None:
            print(json.dumps(bo_tri(a.bo_tri), ensure_ascii=False, indent=1))
            return 0
        if a.nam is not None:
            print(json.dumps(van_of(a.nam), ensure_ascii=False, indent=1))
            return 0
    except PhongThuyError as e:
        print(json.dumps({"ok": False, "error": {"code": e.code, "message": str(e)}}, ensure_ascii=False))
        return 2
    p.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
