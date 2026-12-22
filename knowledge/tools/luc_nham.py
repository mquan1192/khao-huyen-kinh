"""Đại Lục Nhâm: phép tính đối chiếu, bộ mẫu 720 khóa và kiểm dữ liệu knowledge/luc_nham/.

    python knowledge/tools/luc_nham.py --check       # kiểm YAML, lá số in trong sách, bộ mẫu còn khớp phép tính
    python knowledge/tools/luc_nham.py --write       # sinh lại knowledge/luc_nham/bo_mau.json
    python knowledge/tools/luc_nham.py --online      # tải lại Wikisource, kiểm từng câu Hán còn đúng nguyên văn
    python knowledge/tools/luc_nham.py 甲子 子 午    # một khóa: ngày, nguyệt tướng, giờ

Đây là bản để đối chiếu, viết thẳng theo lời sách cho dễ soát. Bản chạy thật nằm ở crate Rust và phải khớp bo_mau.json.
Quy ước: địa chi đánh số Tý = 0 … Hợi = 11. Thần trên cung địa bàn d là (d + lệch) % 12, lệch = nguyệt tướng - giờ.
Không import gì từ artifact/.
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

GOC = Path(__file__).resolve().parents[1] / "luc_nham"
MAU = GOC / "bo_mau.json"
CAN, CHI = "甲乙丙丁戊己庚辛壬癸", "子丑寅卯辰巳午未申酉戌亥"
NGAY = [CAN[i % 10] + CHI[i % 12] for i in range(60)]
KY = dict(zip(CAN, [2, 4, 5, 7, 5, 7, 8, 10, 11, 1]))  # can ký cung: 甲寅 乙辰 丙戊巳 丁己未 庚申 辛戌 壬亥 癸丑
HANH = {**dict(zip(CAN, "木木火火土土金金水水")), **dict(zip(CHI, "水土木木土火火土金金土水"))}
KHAC = {"木土", "土水", "水火", "火金", "金木"}
HINH = [3, 10, 5, 0, 4, 8, 6, 1, 2, 9, 7, 11]  # tam hình; 辰午酉亥 tự hình
TUONG = "貴蛇雀合勾龍空虎常玄陰后"
QUY = {"甲": (1, 7), "戊": (1, 7), "庚": (1, 7), "乙": (0, 8), "己": (0, 8), "丙": (11, 9), "丁": (11, 9),
       "辛": (6, 2), "壬": (5, 3), "癸": (5, 3)}  # quý nhân (ngày, đêm)


def khac(a: str, b: str) -> bool:
    return HANH[a] + HANH[b] in KHAC


def do_sau(than: int, cung: int, tac: bool) -> int:
    """Độ sâu thiệp hại: đi từ cung đang đứng về cung gốc của thần, đếm hành khắc nó (hoặc bị nó khắc), kể cả can ký cung."""
    n, i = 0, (cung + 1) % 12
    while i != than:
        for x in [CHI[i]] + [c for c in CAN if KY[c] == i]:
            n += khac(x, CHI[than]) if tac else khac(CHI[than], x)
        i = (i + 1) % 12
    return n


def khoa(ngay: str, lech: int, thiep_hai: str = "sau") -> dict:
    """thiep_hai: "sau" đếm độ sâu trước (mặc định), "manh" lấy mạnh, trọng, quý trước (dị bản)."""
    can, chi = ngay[0], CHI.index(ngay[1])
    duong = CAN.index(can) % 2 == 0
    T = lambda d: (d + lech) % 12  # noqa: E731
    a = T(KY[can])
    b, c = T(a), T(chi)
    d = T(c)
    bon = [(a, can, KY[can]), (b, CHI[a], a), (c, CHI[chi], chi), (d, CHI[c], c)]  # (thần trên, chữ dưới, cung dưới)
    ra = lambda phep, cach, ba: {"tu_khoa": [CHI[t] + x for t, x, _ in bon], "phep": phep, "cach": cach,  # noqa: E731
                                 "tam_truyen": "".join(CHI[t] for t in ba)}
    chuyen = lambda x: (x, T(x), T(T(x)))  # noqa: E731
    tac = [k for k in bon if khac(k[1], CHI[k[0]])]  # dưới khắc trên
    ung = tac or [k for k in bon if khac(CHI[k[0]], k[1])]  # không có thì lấy trên khắc dưới
    if lech == 0:
        so = ung[0][0] if ung else (a if duong else c)
        trung = HINH[so]
        if trung == so:  # tự hình: trung truyền lấy bên kia
            trung = c if so == a and (duong or ung) else a
        mat = HINH[trung]
        if mat in (trung, so):  # tự hình, hoặc Tý Mão hình nhau vòng lại sơ truyền: lấy cung xung
            mat = (trung + 6) % 12
        return ra("phuc_ngam", "có khắc" if ung else "自任" if duong else "自信", (so, trung, mat))
    if ung:
        chon = {k[0]: k for k in reversed(ung)}  # thần trùng nhau tính một
        chon = [k for k in ung if chon[k[0]] is k]
        ten = "重審" if tac else "元首"
        if len(chon) > 1:
            ty = [k for k in chon if (k[0] % 2 == 0) == duong]
            ten, chon = "知一", ty or chon
        if len(chon) > 1:
            ten = "涉害"
            if thiep_hai == "sau":
                sau = [do_sau(k[0], k[2], bool(tac)) for k in chon]
                chon = [k for k, s in zip(chon, sau) if s == max(sau)]
            for du, t in ((2, "見機"), (0, "察微")):  # đứng trên 寅申巳亥, rồi 子午卯酉
                nhom = [k for k in chon if k[2] % 3 == du]
                if len(chon) > 1 and nhom:
                    ten, chon = t, nhom
            if len(chon) > 1:
                ten, chon = "綴瑕", [k for k in chon if k[0] == (a if duong else c)] or chon
        phep = {"重審": "tac_khac", "元首": "tac_khac", "知一": "ty_dung"}.get(ten, "thiep_hai")
        return ra("phan_ngam" if lech == 6 else phep, ten, chuyen(chon[0][0]))
    if lech == 6:
        return ra("phan_ngam", "井欄射", (11 if chi == 1 else 5, c, a))
    so_khoa = len({(k[0], k[2]) for k in bon})
    if so_khoa == 2:
        return ra("bat_chuyen", "獨足" if not duong and (d - 2) % 12 == a else "八專",
                  ((a + 2) % 12 if duong else (d - 2) % 12, a, a))
    for cach, dung in (("蒿矢", lambda t: khac(CHI[t], can)), ("彈射", lambda t: khac(can, CHI[t]))):
        xa = list(dict.fromkeys(k[0] for k in bon[1:] if dung(k[0])))
        if xa:
            return ra("dao_khac", cach, chuyen(([t for t in xa if (t % 2 == 0) == duong] or xa)[0]))
    if so_khoa == 3:
        so = T(KY[CAN[(CAN.index(can) + 5) % 10]]) if duong else (chi + 4) % 12
        return ra("biet_trach", "別責", (so, a, a))
    if duong:
        return ra("mao_tinh", "虎視", (T(9), c, a))
    return ra("mao_tinh", "冬蛇掩目", ((9 - lech) % 12, a, c))


def thien_tuong(can: str, lech: int, dem: bool) -> str:
    """Mười hai chữ, chữ thứ i là tướng cưỡi thần CHI[i] của thiên bàn."""
    quy = QUY[can][dem]
    thuan = (quy - lech) % 12 in (11, 0, 1, 2, 3, 4)  # quý nhân đứng trên 亥…辰 thì đi thuận
    return "".join(TUONG[(i - quy) % 12 if thuan else (quy - i) % 12] for i in range(12))


def bo_mau() -> str:
    dong = []
    for ngay in NGAY:
        for lech in range(12):
            r = {"ngay": ngay, "lech": lech, **khoa(ngay, lech)}
            k = khoa(ngay, lech, "manh")
            if k["tam_truyen"] != r["tam_truyen"]:
                r["di_ban"] = {"cach": k["cach"], "tam_truyen": k["tam_truyen"]}
            r["tuong_ngay"], r["tuong_dem"] = (thien_tuong(ngay[0], lech, x) for x in (False, True))
            dong.append(json.dumps(r, ensure_ascii=False))
    return "[\n" + ",\n".join(dong) + "\n]\n"


def doc(ten: str) -> dict:
    return yaml.safe_load((GOC / f"{ten}.yaml").read_text(encoding="utf-8"))


def cau_han():
    """(trang, câu) của mọi câu Hán có ghi nguồn trong các tệp YAML."""
    def di(x, trang):
        if isinstance(x, dict):
            trang = x.get("trang", trang)
            if x.get("han_van"):
                yield trang, x["han_van"]
            if x.get("phu"):
                yield trang, x["phu"]
            for v in x.values():
                yield from di(v, trang)
        elif isinstance(x, list):
            for v in x:
                yield from di(v, trang)
    for p in sorted(GOC.glob("*.yaml")):
        yield from di(yaml.safe_load(p.read_text(encoding="utf-8")), None)


def kiem() -> list[str]:
    loi = []
    if MAU.read_text(encoding="utf-8") != bo_mau():
        loi.append("bo_mau.json lệch phép tính; chạy --write")
    for s in doc("la_so_sach")["la_so"]:
        r = khoa(s["ngay"], (CHI.index(s["tuong"]) - CHI.index(s["gio"])) % 12, s.get("thiep_hai", "sau"))
        if r["tam_truyen"] != s["tam_truyen"]:
            loi.append(f"la_so_sach {s['trang']} {s['ngay']}日{s['gio']}時{s['tuong']}將: sách {s['tam_truyen']}, tính {r['tam_truyen']}")
        if s.get("thien_tuong"):
            t = thien_tuong(s["ngay"][0], (CHI.index(s["tuong"]) - CHI.index(s["gio"])) % 12, s["buoi"] == "dem")
            if "".join(t[CHI.index(c)] for c in s["tam_truyen"]) != s["thien_tuong"]:
                loi.append(f"la_so_sach {s['trang']} {s['ngay']}: thiên tướng lệch")
    for trang, han in cau_han():
        if not trang:
            loi.append(f"câu thiếu trang: {han[:20]}")
    tt = doc("thien_tuong")["tuong"]
    if "".join(t["chu"] for t in tt) != TUONG or any("".join(t["cung"]) != CHI for t in tt):
        loi.append("thien_tuong.yaml: thiếu tướng hoặc thiếu cung")
    if "".join(sorted(t["chi"] for t in doc("nguyet_tuong")["than"])) != "".join(sorted(CHI)):
        loi.append("nguyet_tuong.yaml: thiếu thần")
    return loi


def kiem_mang() -> list[str]:
    loi, kho = [], {}
    sach = lambda t: re.sub(r"\s+|\{\{[^{}]*\}\}|<[^>]+>", "", t)  # noqa: E731
    for trang, han in cau_han():
        if trang not in kho:
            kieu = "render" if "圖書集成" in trang else "raw"  # trang 圖書集成 ghép từ ảnh, mã wiki không có chữ
            url = f"https://zh.wikisource.org/w/index.php?action={kieu}&title=" + urllib.parse.quote(trang)
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "khk-reader/1.0"}), timeout=60) as f:
                kho[trang] = sach(f.read().decode("utf-8"))
            time.sleep(2)
        if sach(han) not in kho[trang]:
            loi.append(f"{trang}: không thấy câu {han}")
    return loi


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]
    if a[:1] == ["--write"]:
        MAU.write_text(bo_mau(), encoding="utf-8")
    elif a and a[0] in ("--check", "--online"):
        loi = kiem() if a[0] == "--check" else kiem_mang()
        print("\n".join(loi) or "OK")
        sys.exit(bool(loi))
    elif len(a) == 3:
        le = (CHI.index(a[1]) - CHI.index(a[2])) % 12
        print(json.dumps({**khoa(a[0], le), "tuong_ngay": thien_tuong(a[0][0], le, False), "tuong_dem": thien_tuong(a[0][0], le, True)},
                         ensure_ascii=False, indent=1))
    else:
        print(__doc__)
