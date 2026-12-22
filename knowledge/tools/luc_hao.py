"""Lục Hào: phép xét hào để đối chiếu, bảng 64 quẻ và quẻ mẫu chép từ sách, kiểm dữ liệu knowledge/luc_hao/.

    python knowledge/tools/luc_hao.py --check                   # kiểm bảng 64 quẻ, 275 quẻ trong sách, quẻ mẫu, luật
    python knowledge/tools/luc_hao.py --online                  # tải lại Wikisource, kiểm từng câu Hán còn đúng nguyên văn
    python knowledge/tools/luc_hao.py 恆 大過 申 癸卯            # xét một quẻ: quẻ chủ, quẻ biến (hoặc -), tháng, ngày

Đây là bản để đối chiếu, viết thẳng theo lời sách. Bản chạy thật nằm ở skill và crate Rust.
Hào đánh số 1 (dưới cùng) đến 6. Không import gì từ artifact/.
"""
from __future__ import annotations

import json
import re
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

import yaml

GOC = Path(__file__).resolve().parents[1] / "luc_hao"
CAN, CHI = "甲乙丙丁戊己庚辛壬癸", "子丑寅卯辰巳午未申酉戌亥"
NGAY = [CAN[i % 10] + CHI[i % 12] for i in range(60)]
HANH = dict(zip(CHI, "水土木木土火火土金金土水"))
SINH = dict(zip("木火土金水", "火土金水木"))
KHAC = dict(zip("木火土金水", "土金水木火"))
BAT = {"乾": (1, 1, 1), "兌": (1, 1, 0), "離": (1, 0, 1), "震": (1, 0, 0), "巽": (0, 1, 1), "坎": (0, 1, 0), "艮": (0, 0, 1), "坤": (0, 0, 0)}
TEN_BAT = {v: k for k, v in BAT.items()}
HANH_BAT = dict(zip(BAT, "金金火木木水土土"))
NAP = {"乾": ("子寅辰", "午申戌"), "坎": ("寅辰午", "申戌子"), "艮": ("辰午申", "戌子寅"), "震": ("子寅辰", "午申戌"),
       "巽": ("丑亥酉", "未巳卯"), "離": ("卯丑亥", "酉未巳"), "坤": ("未巳卯", "丑亥酉"), "兌": ("巳卯丑", "亥酉未")}
CUNG = {"乾": "乾 姤 遯 否 觀 剝 晉 大有", "坎": "坎 節 屯 既濟 革 豐 明夷 師", "艮": "艮 賁 大畜 損 睽 履 中孚 漸",
        "震": "震 豫 解 恆 升 井 大過 隨", "巽": "巽 小畜 家人 益 无妄 噬嗑 頤 蠱", "離": "離 旅 鼎 未濟 蒙 渙 訟 同人",
        "坤": "坤 復 臨 泰 大壯 夬 需 比", "兌": "兌 困 萃 咸 蹇 謙 小過 歸妹"}
THE = (6, 1, 2, 3, 4, 5, 4, 3)
# Tiến thần: 增刪卜易 進神退神章 và 卜筮正宗 quyển 3; riêng 戌→丑, 丑→戌 chỉ 卜筮正宗 chép.
TIEN = dict(zip("亥丑寅辰巳未申", "子辰卯未午戌酉"))
THOAI = {v: k for k, v in TIEN.items()}
DOI = [{"乾", "巽"}, {"坎", "離"}, {"艮", "坤"}, {"震", "兌"}]  # tám quẻ đối cung trên bát quái hậu thiên


def _lap():
    q = {}
    for c, s in CUNG.items():
        b = list(BAT[c]) * 2
        for i, ten in enumerate(s.split()):
            if 1 <= i <= 5:
                b[i - 1] ^= 1
            elif i == 6:
                b[3] ^= 1
            elif i == 7:
                b[:3] = BAT[c]
            q[ten] = (tuple(b), c, THE[i])
    return q


QUE = _lap()
TEN = {v[0]: k for k, v in QUE.items()}


def xung(chi: str) -> str:
    return CHI[(CHI.index(chi) + 6) % 12]


def hop(chi: str) -> str:
    return CHI[(1 - CHI.index(chi)) % 12]


def luc_than(cung_hanh: str, hanh: str) -> str:
    if cung_hanh == hanh:
        return "兄弟"
    return {SINH[cung_hanh]: "子孫", KHAC[cung_hanh]: "妻財"}.get(hanh) or ("父母" if SINH[hanh] == cung_hanh else "官鬼")


def que(ten: str, cung: str | None = None) -> dict:
    b, c, the = QUE[ten]
    chi = NAP[TEN_BAT[b[:3]]][0] + NAP[TEN_BAT[b[3:]]][1]
    return {"ten": ten, "vach": b, "cung": c, "the": the, "ung": (the + 2) % 6 + 1, "chi": chi,
            "than": [luc_than(HANH_BAT[cung or c], HANH[x]) for x in chi]}


def phuc_than(ten: str) -> dict[int, str]:
    """Thân nào quẻ thiếu thì lấy ở quẻ đầu cung, ẩn dưới hào cùng vị trí."""
    q = que(ten)
    dau = que(q["cung"])
    return {i + 1: dau["chi"][i] for i in range(6) if dau["than"][i] not in q["than"]}


def quai_than(ten: str) -> dict:
    """陰世則從五月起，陽世還從子月生: đếm từ hào sơ tới hào Thế. Tìm ở hào hiện, không có thì ở hào ẩn (hào cùng vị trí của quẻ đầu cung)."""
    q = que(ten)
    chi = CHI[((0 if q["vach"][q["the"] - 1] else 6) + q["the"] - 1) % 12]
    hien = [i + 1 for i in range(6) if q["chi"][i] == chi]
    return {"chi": chi, "hien": hien, "an": [] if hien else [i + 1 for i, x in enumerate(que(q["cung"])["chi"]) if x == chi]}


def tuan_khong(ngay: str) -> str:
    d = NGAY.index(ngay) // 10 * 10
    return CHI[(d + 10) % 12] + CHI[(d + 11) % 12]


def vuong_tuong(chi: str, thang: str) -> bool:
    """Vượng: cùng hành với tháng. Tướng: tháng sinh nó."""
    return HANH[chi] == HANH[thang] or SINH[HANH[thang]] == HANH[chi]


def phan_phuc(a: str, b: str) -> list[str]:
    """Phản ngâm, phục ngâm giữa quẻ chủ và quẻ biến (卜筮正宗 quyển 3, mục 11 và 12)."""
    x, y = QUE[a][0], QUE[b][0]
    cap = [(TEN_BAT[x[i:i + 3]], TEN_BAT[y[i:i + 3]]) for i in (0, 3)]
    r = []
    if all({p, q} in DOI for p, q in cap):
        r.append("quai_phan_ngam")
    for ten, doi in (("hao_phan_ngam", {"坤", "巽"}), ("phuc_ngam", {"乾", "震"})):
        trong, ngoai = ({p, q} == doi for p, q in cap)
        if trong or ngoai:
            r.append(ten + ("_ca_hai" if trong and ngoai else "_trong" if trong else "_ngoai"))
    return r


def xet(a: str, b: str | None, thang: str, ngay: str) -> dict:
    """Dấu hiệu từng hào theo lời sách; không luận tốt xấu."""
    q = que(a)
    bien = que(b, q["cung"]) if b else None
    khong, hao = tuan_khong(ngay), {}
    for i, chi in enumerate(q["chi"]):
        dong = bool(b) and q["vach"][i] != bien["vach"][i]
        d = []
        if chi in khong:
            d.append("tuan_khong")
        if xung(chi) == thang:
            d.append("nguyet_pha")
        if xung(chi) == ngay[1]:
            d.append("dong_gap_xung" if dong else "am_dong" if vuong_tuong(chi, thang) else "nhat_pha")
        if hop(chi) == ngay[1]:
            d.append("nhat_hop")
        if dong:
            c = bien["chi"][i]
            d += [k for k, dk in (("tien_than", TIEN.get(chi) == c), ("thoai_than", THOAI.get(chi) == c),
                                  ("hoi_dau_sinh", SINH[HANH[c]] == HANH[chi]), ("hoi_dau_khac", KHAC[HANH[c]] == HANH[chi]),
                                  ("hoa_xung", xung(chi) == c), ("hoa_hop", hop(chi) == c)) if dk]
        if d:
            hao[i + 1] = d
    dong = [i + 1 for i in range(6) if b and q["vach"][i] != bien["vach"][i]]
    return {"dong": dong, "tuan_khong": khong, "hao": hao, "ngam": phan_phuc(a, b) if b else []}


def doc(ten: str) -> dict:
    return yaml.safe_load((GOC / f"{ten}.yaml").read_text(encoding="utf-8"))


def que_sach() -> list[dict]:
    return json.loads((GOC / "que_sach.json").read_text(encoding="utf-8"))


def kiem() -> list[str]:
    loi = []
    bang = {t: (c, o) for c, s in doc("bang_64_que")["cung"].items() for t, o in s.items()}
    if set(bang) != set(QUE):
        loi.append("bang_64_que: thiếu hoặc thừa quẻ")
    for t, (c, o) in bang.items():
        th = quai_than(t)
        if c != QUE[t][1] or o["phuc"] != phuc_than(t):
            loi.append(f"bang_64_que {t}: phục thần sách {o['phuc']}, tính {phuc_than(t)}")
        sach = sorted(o.get("than", []) + o.get("than_an", []) + o.get("sot", []))
        if sach != sorted(th["hien"] + th["an"]) or (o.get("than_an") and o["than_an"] != th["an"]):
            loi.append(f"bang_64_que {t}: quái thân sách {sach}, tính {th}")
    for r in que_sach():
        q = que(r["que"])
        if [q["the"], q["chi"], q["than"]] != [r["the"], r["chi"], r["than"]]:
            loi.append(f"que_sach {r['trang']} {r['cau']}: quẻ {r['que']} lệch")
        if r.get("bien"):
            b = que(r["bien"], q["cung"])
            if [b["chi"], b["than"]] != [r["bien_chi"], r["bien_than"]]:
                loi.append(f"que_sach {r['trang']} {r['cau']}: quẻ biến {r['bien']} lệch")
    for r in doc("que_mau")["que"]:
        x = xet(r["que"], r.get("bien"), r["thang"], r["ngay"])
        for i, ds in r.get("sach_noi", {}).items():
            thieu = set(ds) - set(x["hao"].get(i, []))
            if thieu:
                loi.append(f"que_mau {r['id']} hào {i}: sách nói {sorted(thieu)}, tính {x['hao'].get(i, [])}")
        for i, chi in r.get("phuc", {}).items():
            if phuc_than(r["que"]).get(i) != chi:
                loi.append(f"que_mau {r['id']}: phục thần hào {i} sách {chi}")
        if set(r.get("ngam", [])) != set(x["ngam"]):
            loi.append(f"que_mau {r['id']}: ngâm sách {r.get('ngam', [])}, tính {x['ngam']}")
    luat = doc("quy_tac")["luat"]
    if len({r["id"] for r in luat}) != len(luat):
        loi.append("quy_tac: id trùng")
    for r in luat:
        if not r.get("nguon") or not all(n.get("trang") and n.get("han_van") for n in r["nguon"]):
            loi.append(f"quy_tac {r['id']}: thiếu nguồn")
    return loi


def cau_han():
    """(trang, câu) của mọi câu Hán có ghi nguồn."""
    for r in doc("quy_tac")["luat"]:
        for n in r["nguon"]:
            yield n["trang"], n["han_van"]
    for r in doc("que_mau")["que"]:
        for n in r["nguon"]:
            yield n["trang"], n["han_van"]
    for r in que_sach():
        if r["cau"]:
            yield r["trang"], r["cau"]


def online() -> list[str]:
    kho, loi = {}, []
    gon = lambda s: re.sub(r"\s|<[^>]*>", "", s)  # noqa: E731
    for trang, cau in cau_han():
        if trang.startswith("archive.org"):
            continue  # ảnh khắc gỗ, chỉ đọc được bằng mắt
        if trang not in kho:
            url = "https://zh.wikisource.org/w/index.php?action=raw&title=" + urllib.parse.quote(trang)
            req = urllib.request.Request(url, headers={"User-Agent": "khk-reader/1.0"})
            with urllib.request.urlopen(req, timeout=60) as f:
                kho[trang] = gon(f.read().decode("utf-8"))
            time.sleep(1)
        if gon(cau) not in kho[trang]:
            loi.append(f"{trang}: không thấy {cau}")
    return loi


def main(argv: list[str]) -> int:
    if argv[:1] in (["--check"], ["--online"]):
        loi = kiem() + (online() if argv[0] == "--online" else [])
        print("\n".join(loi) or "Khớp.")
        return bool(loi)
    if len(argv) == 4 and argv[0] in QUE and (argv[1] == "-" or argv[1] in QUE) and argv[2] in CHI and argv[3] in NGAY:
        print(json.dumps(xet(argv[0], None if argv[1] == "-" else argv[1], argv[2], argv[3]), ensure_ascii=False, indent=1))
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
