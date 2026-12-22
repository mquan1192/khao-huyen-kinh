"""Tra điềm mộng (周公解夢), điềm lạ theo giờ và Tiểu Lục Nhâm (玉匣記). Khung tra cứu.

    python knowledge/tools/tap_chiem.py mong rắn          # tìm trong lời Việt (không phân biệt dấu) hoặc câu Hán
    python knowledge/tools/tap_chiem.py gio may_mat 卯     # máy mắt giờ Mão
    python knowledge/tools/tap_chiem.py bam 3 5 辰         # mùng 5 tháng 3 âm lịch, giờ Thìn
    python knowledge/tools/tap_chiem.py --check
    python knowledge/tools/tap_chiem.py --online           # so câu Hán với Wikisource
"""
from __future__ import annotations

import json
import re
import sys
import unicodedata
import urllib.parse
import urllib.request
from pathlib import Path

import yaml

DATA = Path(__file__).resolve().parents[1] / "tap_chiem"
CHI = "子丑寅卯辰巳午未申酉戌亥"
CUNG = ["大安", "留連", "速喜", "赤口", "小吉", "空亡"]


def _doc(ten: str) -> dict:
    return yaml.safe_load((DATA / ten).read_text(encoding="utf-8"))


def _bo_dau(s: str) -> str:
    s = unicodedata.normalize("NFD", s.lower().replace("đ", "d"))
    return "".join(c for c in s if not unicodedata.combining(c))


def mong(tu: str, ca_nen_an: bool = False) -> list[dict]:
    """Từ tiếng Việt khớp trọn từ. Gõ có dấu thì khớp đúng dấu, gõ không dấu thì bỏ dấu cả hai bên."""
    tu = unicodedata.normalize("NFC", tu.strip().lower())
    if not tu:
        raise ValueError("cần một từ để tìm")
    d = _doc("giai_mong.yaml")
    an = set() if ca_nen_an else set(d["nen_an"])
    khong_dau = _bo_dau(tu) == tu
    mau = re.compile(rf"(?<!\w){re.escape(tu)}(?!\w)")
    ra = []
    for m in d["muc"]:
        for han, vi in m["diem"]:
            v = _bo_dau(vi) if khong_dau else vi.lower()
            if han not in an and (tu in han or mau.search(v)):
                ra.append({"muc": m["vi"], "han": han, "vi": vi})
    return ra


def theo_gio(loai: str, gio: str) -> dict:
    ds = {x["id"]: x for x in _doc("diem_theo_gio.yaml")["loai"]}
    if loai not in ds or len(gio) != 1 or gio not in CHI:
        raise ValueError(f"loại phải là một trong {list(ds)}, giờ là một trong {CHI}")
    return {"loai": ds[loai]["vi"], "gio": gio, **ds[loai]["gio"][gio]}


def bam(thang: int, ngay: int, gio: str) -> dict:
    """Tiểu Lục Nhâm: tháng, ngày âm lịch và giờ. Mỗi lần đếm, cung khởi tính là một."""
    if not 1 <= thang <= 12 or not 1 <= ngay <= 30 or len(gio) != 1 or gio not in CHI:
        raise ValueError("tháng 1 đến 12, ngày 1 đến 30, giờ là một địa chi")
    m = (thang - 1) % 6
    n = (m + ngay - 1) % 6
    g = (n + CHI.index(gio)) % 6
    return {"cung_thang": CUNG[m], "cung_ngay": CUNG[n], **_doc("tieu_luc_nham.yaml")["cung"][g]}


def kiem() -> list[str]:
    loi = []
    d, g, t = _doc("giai_mong.yaml"), _doc("diem_theo_gio.yaml"), _doc("tieu_luc_nham.yaml")
    if [m["stt"] for m in d["muc"]] != list(range(1, 28)):
        loi.append("giải mộng không đủ 27 mục")
    tat_ca = [x for m in d["muc"] for x in m["diem"]]
    for x in tat_ca:
        if len(x) != 2 or not re.fullmatch(r"[\u3400-\u9fff\U00020000-\U0003ffff]+", x[0]) or not x[1].strip():
            loi.append(f"điềm sai dạng: {x}")
    for h in set(d["nen_an"]) - {x[0] for x in tat_ca}:
        loi.append(f"nen_an không có trong bảng: {h}")
    for x in g["loai"]:
        if "".join(x["gio"]) != CHI:
            loi.append(f"{x['id']}: không đủ 12 giờ")
        if len({isinstance(v["vi"], dict) for v in x["gio"].values()}) != 1:
            loi.append(f"{x['id']}: lẫn loại có và không có trái phải")
    if [c["han"] for c in t["cung"]] != CUNG:
        loi.append("sáu cung sai thứ tự")
    v = t["cach_tinh"]["vi_du"]
    if bam(v["thang"], v["ngay"], v["gio"])["han"] != v["cung"]:
        loi.append("phép bấm không ra đúng ví dụ của sách")
    return loi


def _tai(trang: str) -> str:
    url = "https://zh.wikisource.org/w/index.php?action=raw&title=" + urllib.parse.quote(trang)
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "khk-reader/1.0"}), timeout=60) as r:
        return re.sub(r"\s", "", r.read().decode("utf-8"))


def online(tai=_tai) -> list[str]:
    d, g, t = _doc("giai_mong.yaml"), _doc("diem_theo_gio.yaml"), _doc("tieu_luc_nham.yaml")
    m, y = tai(d["nguon"]["page"]), tai(g["nguon"]["page"])
    cau = [(m, x[0]) for k in d["muc"] for x in k["diem"]]
    cau += [(y, v["han"]) for x in g["loai"] for v in x["gio"].values()]
    cau += [(y, c["tho"]) for c in t["cung"]] + [(y, t["cach_tinh"]["han"]), (y, t["cach_tinh"]["vi_du"]["han"])]
    return [f"không thấy trong bản chép: {c}" for s, c in cau if re.sub(r"\s", "", c) not in s]


def main(argv: list[str]) -> int:
    try:
        if argv in (["--check"], ["--online"]):
            loi = kiem() + (online() if argv == ["--online"] else [])
            print("\n".join(loi) or "Khớp.")
            return bool(loi)
        if argv[:1] == ["mong"] and len(argv) > 1:
            ra = mong(" ".join(argv[1:]))
        elif argv[:1] == ["gio"] and len(argv) == 3:
            ra = theo_gio(*argv[1:])
        elif argv[:1] == ["bam"] and len(argv) == 4:
            ra = bam(int(argv[1]), int(argv[2]), argv[3])
        else:
            print(__doc__)
            return 2
    except ValueError as e:
        print(e, file=sys.stderr)
        return 2
    print(json.dumps(ra, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
