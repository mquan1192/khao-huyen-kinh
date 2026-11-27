"""Phong thủy P1: 24 sơn và Tam nguyên cửu vận. Chỉ là khung tra cứu, không chấm nhà, không phán tốt xấu.

    python knowledge/tools/phong_thuy.py --check
    python knowledge/tools/phong_thuy.py --huong 172.5        # độ la bàn của hướng nhà (mặt nhà nhìn ra)
    python knowledge/tools/phong_thuy.py --nam 2026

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
VAN_NOTE = ("Mỗi nguyên 60 năm chia 3 vận, mỗi vận 20 năm, cả vòng 9 vận ứng cửu tinh. "
            "(Suy luận từ dữ liệu hiện có: dttt cho mốc nguyên 60 năm, tnnc nói \"八卦三元並九曜\"; "
            "cách chia 20 năm theo các sách Huyền Không đời sau, chờ đối chiếu ở bước đọc sách P0.)")
YEAR_NOTE = ("Năm tính theo năm can chi. Năm đổi ở Tết hay ở Lập Xuân thì các sách lệch nhau; "
             "chỉ quan trọng với vài tuần đầu năm của năm chuyển vận (2044, 2064…). (Giả định cần xác nhận)")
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
            "ghi_chu": ["Chia 24 sơn mỗi sơn 15 độ, Tý ở chính Bắc. (Suy luận từ dữ liệu hiện có)",
                        "Độ đo bằng la bàn theo Bắc từ; KHK không tự đổi sang Bắc thật.",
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
            "ghi_chu": [VAN_NOTE, YEAR_NOTE]}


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
    for need in ("tnk", "dttt", "tnnc"):
        if need not in nguon:
            errs.append(f"nguon: thiếu {need}")
    return errs


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true")
    p.add_argument("--huong", type=float, help="độ la bàn của hướng nhà")
    p.add_argument("--nam", type=int)
    a = p.parse_args(argv)
    try:
        if a.check:
            errs = validate()
            print(json.dumps({"ok": not errs, "errors": errs}, ensure_ascii=False))
            return 1 if errs else 0
        if a.huong is not None:
            print(json.dumps(toa_huong(a.huong), ensure_ascii=False, indent=1))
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
