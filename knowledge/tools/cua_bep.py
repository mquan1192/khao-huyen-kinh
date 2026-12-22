"""Cửa, phòng chính, bếp theo 陽宅三要, và hướng miệng bếp theo 八宅明鏡. Khung tra cứu, không chấm nhà.

    python knowledge/tools/cua_bep.py 乾 坤 艮            # cửa Càn, phòng chính Khôn, bếp Cấn
    python knowledge/tools/cua_bep.py 乾 坤 艮 --menh 坎  # thêm phương đặt bếp và miệng bếp của người mệnh Khảm
    python knowledge/tools/cua_bep.py --check
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "knowledge" / "phong_thuy"
GUA = "乾坎艮震巽離坤兌"
TAY = set("乾坤艮兌")
# Bài Đại Du Niên: từ quẻ gốc đi theo chiều GUA, bảy chữ là sao của bảy quẻ kế tiếp (sources/doi_chieu.yaml, pt_dai_du_nien).
DU_NIEN = {"乾": "六天五禍絕延生", "坎": "五天生延絕禍六", "艮": "六絕禍生延天五", "震": "延生禍絕五天六",
           "巽": "天五六禍生絕延", "離": "六五絕延禍生天", "坤": "天延絕生禍五六", "兌": "生禍延絕六五天"}
SAO = {"生": "生氣", "天": "天乙", "延": "延年", "絕": "絕命", "五": "五鬼", "禍": "禍害", "六": "六煞"}
TOT = ("生氣", "天乙", "延年", "伏位")
MUC = {"0": "sách chê", "1": "khen chê lẫn nhau", "2": "sách khen"}


def _doc(ten: str) -> dict:
    return yaml.safe_load((DATA / ten).read_text(encoding="utf-8"))


def sao(goc: str, phuong: str) -> str:
    if goc not in GUA or phuong not in GUA or len(goc) != 1 or len(phuong) != 1:
        raise ValueError(f"quẻ phải là một trong {GUA}: {goc!r}, {phuong!r}")
    k = (GUA.index(phuong) - GUA.index(goc)) % 8
    return "伏位" if k == 0 else SAO[DU_NIEN[goc][k - 1]]


def xem(cua: str, chu: str, bep: str, menh: str | None = None) -> dict:
    d = _doc("cua_chu_bep.yaml")
    sao(cua, bep)  # kiểm quẻ nhập
    s = sao(cua, chu)
    cap = next(c for c in d["cap"] if c["cua"] == cua and c["chu"] == chu)
    ra = {"cua": cua, "chu": chu, "bep": bep, "sao_chu": s, "sao_bep_tu_cua": sao(cua, bep), "sao_bep_tu_chu": sao(chu, bep),
          "cung_nhom": len({x in TAY for x in (cua, chu, bep)}) == 1,
          "sach_noi": MUC[cap["bep"][d["thu_tu_bep"].index(bep)]],
          "cau": {"han": cap["han"], "dich": cap["dich"], "to": cap["to"]}}
    if menh:
        ra["menh"] = {"que": menh, "bep_dat_o": [g for g in GUA if sao(menh, g) not in TOT],
                      "mieng_bep_quay_ve": [g for g in GUA if sao(menh, g) in TOT]}
    return ra


def kiem() -> list[str]:
    loi = []
    d, m = _doc("cua_chu_bep.yaml"), _doc("bat_trach_minh_canh.yaml")
    if "".join(d["thu_tu_bep"]) != GUA:
        loi.append("thu_tu_bep khác thứ tự tám quẻ")
    if len(d["cap"]) != 64 or len({(c["cua"], c["chu"]) for c in d["cap"]}) != 64:
        loi.append("không đủ 64 cặp cửa và phòng chính")
    for c in d["cap"]:
        ten = c["cua"] + c["chu"]
        if c["sao"] != sao(c["cua"], c["chu"]):
            loi.append(f"{ten}: sách ghi {c['sao']}, bài Đại Du Niên ra {sao(c['cua'], c['chu'])}")
        if len(c["han"]) != 7:
            loi.append(f"{ten}: câu Hán không đủ bảy chữ")
        if len(c["bep"]) != 8 or set(c["bep"]) - set("012"):
            loi.append(f"{ten}: chuỗi bếp sai")
    ids = [x["id"] for x in m["bo_tri"] + m["the_nha"]]
    if len(ids) != len(set(ids)):
        loi.append("bat_trach_minh_canh: trùng id")
    return loi


def thong_ke() -> dict[str, dict[str, int]]:
    """Đếm lời sách theo việc cửa, phòng chính, bếp có cùng nhóm Đông tứ hoặc Tây tứ không."""
    d = _doc("cua_chu_bep.yaml")
    ra = {k: {v: 0 for v in MUC.values()} for k in ("cung_nhom", "khac_nhom")}
    for c in d["cap"]:
        for g, b in zip(GUA, c["bep"]):
            nhom = "cung_nhom" if len({x in TAY for x in (c["cua"], c["chu"], g)}) == 1 else "khac_nhom"
            ra[nhom][MUC[b]] += 1
    return ra


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("que", nargs="*", help="cửa, phòng chính, bếp")
    ap.add_argument("--menh")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    if a.check:
        loi = kiem()
        print("\n".join(loi) or "Khớp. " + json.dumps(thong_ke(), ensure_ascii=False))
        return 1 if loi else 0
    if len(a.que) != 3:
        ap.error("cần đủ ba quẻ: cửa, phòng chính, bếp")
    try:
        print(json.dumps(xem(*a.que, menh=a.menh), ensure_ascii=False, indent=2))
    except ValueError as e:
        ap.error(str(e))
    return 0


if __name__ == "__main__":
    sys.exit(main())
