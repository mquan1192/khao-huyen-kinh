"""Phong thủy: 24 sơn, Tam nguyên cửu vận, sao năm (Tử Bạch), Bát Trạch, phi tinh Huyền Không. Khung tra cứu, không chấm nhà.

    python knowledge/tools/phong_thuy.py --check
    python knowledge/tools/phong_thuy.py --huong 172.5        # độ la bàn của hướng nhà (mặt nhà nhìn ra)
    python knowledge/tools/phong_thuy.py --nam 2026           # vận và sao năm
    python knowledge/tools/phong_thuy.py --the-dat thanh_long,truoc_cao   # bảng kiểm thế đất quanh nhà
    python knowledge/tools/phong_thuy.py --bo-tri 坎           # sách dặn bố trí nhà thế nào cho người cung Khảm
    python knowledge/tools/phong_thuy.py --xem-nha '{"nguoi": ["坎"], "huong": 180, "bep": "艮"}'   # gộp các bước cho một căn
    python knowledge/tools/phong_thuy.py --phi-tinh '{"huong": 180, "nam": 2015}'   # Huyền Không: vận bàn, sơn tinh, hướng tinh
    python knowledge/tools/phong_thuy.py --thuoc-lo-ban 28    # Thước Lỗ Ban: 2 thước 8 tấc thước thợ rơi vào cung nào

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
VAN_NOTE = ("Mỗi nguyên chia 3 vận, mỗi vận 20 năm, cả vòng 9 vận ứng cửu tinh, theo Thẩm Thị Huyền Không Học "
            "(tttkh quyển 4: \"又分为三运，每运二十年…如同治三年甲子交上元\"). Một sách nói thẳng; các sách khác KHK đã đọc "
            "chỉ nói tam nguyên 60 năm.")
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


def load_ngu_hanh() -> dict:
    return _yaml("ngu_hanh.yaml")


def load_noi_hinh() -> dict:
    return _yaml("noi_hinh.yaml")


def load_cai_tao() -> dict:
    return _yaml("cai_tao.yaml")


def load_tuc_le() -> dict:
    return _yaml("tuc_le.yaml")


def load_the_nuoc() -> dict:
    return _yaml("the_nuoc.yaml")


def load_boi_mach() -> dict:
    return _yaml("boi_mach.yaml")


def load_thuoc_lo_ban() -> dict:
    return _yaml("thuoc_lo_ban.yaml")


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
            "nien": nien_tinh(year), "linh_chinh": linh_chinh(van, year - start),
            "ghi_chu": [YUAN_NOTE, VAN_NOTE, YEAR_NOTE, NIEN_NOTE]}


def linh_chinh(van: int, nam_thu: int = 0) -> dict[str, Any]:
    """Chính thần, linh thần của một vận (tttkh quyển 1, 论阴阳零正). Vận 5 gửi ở Khôn mười năm đầu, ở Cấn mười năm sau.
    `nam_thu`: năm thứ mấy trong vận, tính từ 0."""
    if van == 5:
        chinh = 2 if nam_thu < VAN_YEARS // 2 else 8
    else:
        chinh = van
    linh = 10 - chinh
    def o(n: int) -> dict[str, Any]:
        g = NUM_LUO[n]
        return {"so": n, "sao": NINE_STAR[n - 1], "cung": g, "vi": CUNG_VI[g], "phuong": CUNG_PHUONG[g]}
    return {"van": van, "chinh": o(chinh), "linh": o(linh), "gui": van == 5,
            "giai": (f"Vận {van}: phương {CUNG_PHUONG[NUM_LUO[chinh]]} là phương chính thần, sách nói hợp đất cao, đất đặc; "
                     f"phương {CUNG_PHUONG[NUM_LUO[linh]]} là phương linh thần, sách nói hợp chỗ thấp, có nước."
                     + (" Vận 5 không có phương riêng nên gửi ở Khôn mười năm đầu, ở Cấn mười năm sau. Quyển 5 nói chi tiết hơn: "
                        "linh thần là sơn Tuất, Sửu rồi Thìn, Mùi; KHK tính theo quyển 1." if van == 5 else "")),
            "ghi": "Theo Thẩm Thị Huyền Không Học quyển 1, một sách. Câu về đất cao và nước là lời án của người soạn lại sách."}


def nien_tinh(year: int) -> dict[str, Any]:
    """Sao năm (Tử Bạch) vào trung cung và cửu cung bay thuận. Năm tính từ Lập Xuân."""
    s = (1 - (year - NIEN_EPOCH)) % 9 or 9
    cung = [{"cung": c, "vi": CUNG_VI[c], "phuong": CUNG_PHUONG[c], "so": (s - 1 + i) % 9 + 1,
             "sao": NINE_STAR[(s - 1 + i) % 9]} for i, c in enumerate(LUO_PATH)]
    return {"so": s, "sao": NINE_STAR[s - 1], "cung": cung}


# ---------- Huyền Không phi tinh theo Thẩm Thị Huyền Không Học (tttkh), dữ liệu ở huyen_khong.yaml ----------
# Số Lạc thư của chín cung; ba sơn của một cung theo thứ tự vòng là địa, thiên, nhân nguyên (Nhâm Tý Quý, Sửu Cấn Dần…).
LUO_NUM = {"坎": 1, "坤": 2, "震": 3, "巽": 4, "中": 5, "乾": 6, "兌": 7, "艮": 8, "離": 9}
NUM_LUO = {v: k for k, v in LUO_NUM.items()}
NGUYEN_POS = ("dia", "thien", "nhan")
PHAM = {"dao_son_dao_huong": "当旺", "thuong_son_ha_thuy": "上山下水", "thuong_son": "上山", "ha_thuy": "下水"}


def load_huyen_khong() -> dict:
    return _yaml("huyen_khong.yaml")


def _hk_tables() -> tuple[dict[int, str], dict[str, tuple[int, int]], set[str], dict[str, int]]:
    """Ba sơn của mỗi cung (theo số Lạc thư), vị trí của mỗi sơn, các sơn dương, sao thế của mỗi sơn."""
    son = load_son()
    pal: dict[int, str] = {}
    for i in range(0, 24, 3):
        pal[LUO_NUM[son[i]["que"]]] = "".join(s["han"] for s in son[i:i + 3])
    loc = {c: (n, k) for n, chars in pal.items() for k, c in enumerate(chars)}
    hk = load_huyen_khong()
    duong = set("".join(hk["nguyen_long"][x]["duong"] for x in ("thien", "nhan", "dia")))
    return pal, loc, duong, hk["the_quai_sao"]["sao"]


def _bay(center: int, thuan: bool) -> dict[int, int]:
    """Số ở ô giữa rồi bay thuận (giữa, Càn, Đoài, Cấn, Ly, Khảm, Khôn, Chấn, Tốn) hoặc nghịch: cung số n nhận số nào."""
    return {n: (center - 1 + (n - 5 if thuan else 5 - n)) % 9 + 1 for n in range(1, 10)}


def _ban(van: int, son: str, the: bool) -> dict[str, Any]:
    """Vận bàn và hai bàn sao cho nhà tọa `son`, xây ở vận `van`. `the`: dùng sao thế (thế quái) khi kiêm hướng."""
    pal, loc, duong, the_sao = _hk_tables()
    n, k = loc[son]
    hn = 10 - n
    huong = pal[hn][k]
    van_ban = _bay(van, True)
    out: dict[str, Any] = {"son": son, "huong": huong, "cung_son": n, "cung_huong": hn, "van_ban": van_ban}
    for name, pn, ch in (("son_tinh", n, son), ("huong_tinh", hn, huong)):
        den = van_ban[pn]
        # Số 5 không có phương: thuận nghịch xét theo chính sơn hay hướng của nhà, và không có sao thế.
        ref = ch if den == 5 else pal[den][k]
        vao = the_sao[ref] if the and den != 5 else den
        thuan = ref in duong
        out[name] = {"den": den, "vao": vao, "di": "thuan" if thuan else "nghich", "theo": ref,
                     "doi": vao != den, "ban": _bay(vao, thuan)}
    s, h = out["son_tinh"]["ban"], out["huong_tinh"]["ban"]
    up, down = h[n] == van, s[hn] == van  # hướng tinh vượng ra sau lưng: thượng sơn; sơn tinh vượng ra trước mặt: hạ thủy
    out["pham"] = ("dao_son_dao_huong" if s[n] == van and h[hn] == van else
                   "thuong_son_ha_thuy" if up and down else "thuong_son" if up else "ha_thuy" if down else None)
    fu = [x for x in ("son_tinh", "huong_tinh") if out[x]["vao"] == 5 and out[x]["di"] == "thuan"]
    out["phuc_ngam"] = fu
    out["phan_ngam"] = van == 5 and son in load_huyen_khong()["phan_ngam_van5"]
    hv = out["huong_tinh"]["vao"]
    out["nhap_tu"] = None if hv == 5 else {"van": hv, "sau": ((hv - van) % 9) * VAN_YEARS}
    return out


def _kiem(toa: dict) -> dict[str, Any] | None:
    """Tọa lệch khỏi giữa sơn: lệch sang sơn kề cùng quái cùng âm dương thì kiêm được; khác âm dương là sai (差錯);
    sang quái khác là ra khỏi quái (出卦). Xét theo tọa, vì hướng đối 180 độ nên lệch như nhau."""
    _, loc, duong, _ = _hk_tables()
    ke = toa["ke"]["han"]
    if loc[ke][0] != loc[toa["han"]][0]:
        loai = "xuat_quai"
    elif (ke in duong) != (toa["han"] in duong):
        loai = "sai_am_duong"
    else:
        loai = "kiem_duoc"
    return {"lech": abs(toa["lech"]), "ke": toa["ke"], "loai": loai}


RING8 = (1, 8, 3, 4, 9, 2, 7, 6)  # tám cung theo chiều kim đồng hồ từ Khảm, ghi bằng số Lạc thư
HA_DO = ({1, 6}, {2, 7}, {3, 8}, {4, 9})
CHI12 = "子丑寅卯辰巳午未申酉戌亥"
CHI_VI = ("Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi")
THAI_TUE_CUNG = dict(zip(CHI12, "坎艮艮震巽巽離坤坤兌乾乾"))


def _thanh_mon(b: dict[str, Any]) -> list[dict[str, Any]]:
    """Hai thành môn của nhà (tttkh quyển 1, 论城门): hai cung kề cung trước mặt, lấy sơn cùng nguyên với hướng.
    Dùng được khi sơn cùng nguyên của số vận bàn ở cung đó là âm (đặt vào giữa đi nghịch thì sao vượng tới thành môn).
    Số 5 ở cung thành môn: lấy sơn của chính cung đó. Sách (quyển 4, lời án) lấy sơn cùng nguyên của sao vận ("变相");
    hai cách cho cùng âm dương ở cả 48/48 ô, vì số 5 luôn ở cung đối với sao vận."""
    pal, loc, duong, _ = _hk_tables()
    hn = b["cung_huong"]
    k = loc[b["huong"]][1]
    vi = {x["han"]: x["vi"] for x in load_son()}
    i = RING8.index(hn)
    out = []
    for pn in (RING8[i - 1], RING8[(i + 1) % 8]):
        son = pal[pn][k]
        sao = b["van_ban"][pn]
        ref = son if sao == 5 else pal[sao][k]
        g = NUM_LUO[pn]
        chinh = {pn, hn} in HA_DO
        out.append({"cung": g, "vi": CUNG_VI[g], "phuong": CUNG_PHUONG[g], "son": {"han": son, "vi": vi[son]},
                    "van_sao": sao, "theo": {"han": ref, "vi": vi[ref], "am": ref not in duong}, "dung_duoc": ref not in duong,
                    "chinh": chinh, "chinh_theo": ("sach" if hn in (1, 3, 7, 9) else "suy_luan") if chinh else None})
    return out


def _luu_nien(b: dict[str, Any], nam: int) -> dict[str, Any]:
    """Sao năm chồng lên nhà (tttkh quyển 2, 论选择): Ngũ Hoàng năm tới cung nào, có tới phía sau nhà không; phương Thái Tuế."""
    if isinstance(nam, bool) or not isinstance(nam, int) or not MIN_YEAR <= nam <= MAX_YEAR:
        raise PhongThuyError("YEAR_INVALID", f"nam_xem là số nguyên trong {MIN_YEAR}–{MAX_YEAR}")
    nt = nien_tinh(nam)
    by = {LUO_NUM[c["cung"]]: c["so"] for c in nt["cung"]}
    nh = next(n for n, v in by.items() if v == 5)
    chi = CHI12[(nam - 4) % 12]
    tg = THAI_TUE_CUNG[chi]
    tn = LUO_NUM[tg]
    def o(n: int) -> dict[str, Any]:
        g = NUM_LUO[n]
        return {"cung": g, "vi": CUNG_VI.get(g, "Giữa"), "phuong": CUNG_PHUONG.get(g, "giữa nhà")}
    return {"nam": nam, "sao": nt["sao"], "so": nt["so"], "cung": by,
            "ngu_hoang": {**o(nh), "toi_toa": nh == b["cung_son"], "toi_huong": nh == b["cung_huong"]},
            "thai_tue": {"chi": chi, "chi_vi": CHI_VI[CHI12.index(chi)], **o(tn), "sao_nam": by[tn],
                         "o_toa": tn == b["cung_son"], "o_huong": tn == b["cung_huong"]}}


def _hk_rule(hk: dict, rid: str) -> dict[str, Any]:
    r = next(x for x in hk["quy_tac"] if x["id"] == rid)
    ng = r.get("nguon", hk["nguon"])
    return {**{k: r[k] for k in ("id", "ten", "han", "dich", "quyen", "muc")}, "nguon": ng,
            "nguon_vi": load_nguon()[ng]["vi"]}


PHU_MAU = ({1, 4, 7}, {2, 5, 8}, {3, 6, 9})  # 父母三般卦
KIEP_NHOM = {"that": (9, 6, 3), "gia": (1, 4, 7)}  # Ly, Càn, Chấn: đả kiếp thật; Khảm, Tốn, Đoài: giả


def _cuc(b: dict[str, Any], van: int) -> dict[str, Any]:
    """Toàn cục hợp thập, toàn cục hợp tam ban, thất tinh đả kiếp (tttkh quyển 1; khớp lời tóm tắt 24 sơn ở quyển 4)."""
    hk = load_huyen_khong()
    vb, s, h = b["van_ban"], b["son_tinh"]["ban"], b["huong_tinh"]["ban"]
    tam = [n for n in range(1, 10) if n != 5]
    hop = [x for x, ban in (("son", s), ("huong", h)) if all(vb[n] + ban[n] == 10 for n in tam)]
    tam_ban = all({vb[n], s[n], h[n]} in PHU_MAU for n in range(1, 10))
    hn = b["cung_huong"]
    kiep = None
    if s[hn] == van and h[hn] == van:
        loai = next((k for k, ps in KIEP_NHOM.items() if hn in ps), None)
        if loai:
            son = b["son"]
            bo = sorted({vb[KIEP_NHOM[loai][0]], s[KIEP_NHOM[loai][0]], h[KIEP_NHOM[loai][0]]})
            trong = next((x["cung"] for x in hk["da_kiep_nen_trong"] if x["van"] == van and x["son"] == son), None)
            kiep = {"loai": loai, "cung": [NUM_LUO[n] for n in KIEP_NHOM[loai]],
                    "xem": "乾" if loai == "that" else "巽",
                    "khong_dung": any(x["van"] == van and x["son"] == son for x in hk["da_kiep_khong_dung"]),
                    "nen_trong": trong}
    return {"hop_thap": hop, "tam_ban": tam_ban, "da_kiep": kiep}


def _thuy_phap(b: dict[str, Any], vx: int, nam_thu: int) -> dict[str, Any]:
    """Nước ở đâu, đất cao ở đâu theo vận đang xét `vx` (tttkh quyển 1, 论阴阳零正): sao vượng bàn hướng hợp nước,
    sao vượng bàn sơn hợp đất cao; so với phương linh thần, chính thần của vận đó."""
    s, h = b["son_tinh"]["ban"], b["huong_tinh"]["ban"]
    def o(n: int) -> dict[str, Any]:
        g = NUM_LUO[n]
        return {"cung": g, "vi": CUNG_VI[g], "phuong": CUNG_PHUONG[g]}
    nuoc = next(n for n in range(1, 10) if h[n] == vx)
    cao = next(n for n in range(1, 10) if s[n] == vx)
    nguyen = (vx - 1) // 3
    sau = [v for v in range(vx + 1, nguyen * 3 + 4)]  # các vận sau trong cùng nguyên
    cung_nguyen = [{**o(n), "sao": h[n]} for n in range(1, 10) if h[n] in sau and n != 5]
    lc = linh_chinh(vx, nam_thu)
    return {"van": vx, "sao": NINE_STAR[vx - 1], "nuoc": {**o(nuoc), "giua": nuoc == 5},
            "cao": {**o(cao), "giua": cao == 5}, "cung_nguyen": cung_nguyen,
            "linh": lc["linh"], "chinh": lc["chinh"], "gui": lc["gui"],
            "nuoc_tuong_dac": nuoc != 5 and NUM_LUO[nuoc] == lc["linh"]["cung"],
            "cao_tuong_dac": cao != 5 and NUM_LUO[cao] == lc["chinh"]["cung"]}


THANG_SAO = {"仲": 8, "季": 5, "孟": 2}  # sao tháng Giêng: năm Tý Ngọ Mão Dậu, Thìn Tuất Sửu Mùi, Dần Thân Tỵ Hợi (xkbf quyển 8)
CHI_NHOM = dict(zip("子午卯酉辰戌丑未寅申巳亥", "仲仲仲仲季季季季孟孟孟孟"))
THANG_TIET = (("立春", "Lập Xuân"), ("驚蟄", "Kinh Trập"), ("清明", "Thanh Minh"), ("立夏", "Lập Hạ"), ("芒種", "Mang Chủng"),
              ("小暑", "Tiểu Thử"), ("立秋", "Lập Thu"), ("白露", "Bạch Lộ"), ("寒露", "Hàn Lộ"), ("立冬", "Lập Đông"),
              ("大雪", "Đại Tuyết"), ("小寒", "Tiểu Hàn"))


def _lich() -> Any:
    """Thư viện tiết khí của skill khk-lich (bảng JPL), nạp theo đường dẫn một lần."""
    name = "khk_lich_pt"
    if name not in sys.modules:
        import importlib.util
        spec = importlib.util.spec_from_file_location(name, ROOT / "skills" / "khk-lich" / "scripts" / "khk_lich.py")
        mod = importlib.util.module_from_spec(spec)
        sys.modules[name] = mod
        spec.loader.exec_module(mod)
    return sys.modules[name]


def _tiet_ngay(nam: int, thang: int) -> str | None:
    """Ngày giờ (UTC+7) bắt đầu tháng tiết `thang` của năm phong thủy `nam`; ngoài bảng tiết khí thì None."""
    lich = _lich()
    y = nam + 1 if thang == 12 else nam
    lon = (315 + 30 * (thang - 1)) % 360
    try:
        t = next(x for x in lich.terms_in_year(y) if x.longitude == lon)
    except (lich.LichError, StopIteration):
        return None
    return t.local(7.0).strftime("%Y-%m-%d %H:%M")


def sao_thang(nam: int, thang: int) -> dict[str, Any]:
    """Sao tháng (月紫白): tháng tiết 1–12 của năm phong thủy `nam` (tháng 1 từ Lập Xuân). xkbf quyển 8, tttkh quyển 6."""
    if isinstance(thang, bool) or not isinstance(thang, int) or not 1 <= thang <= 12:
        raise PhongThuyError("THANG_INVALID", "thang_xem là số nguyên 1–12 (tháng theo tiết, tháng 1 bắt đầu từ Lập Xuân)")
    chi = CHI12[(nam - 4) % 12]
    so = (THANG_SAO[CHI_NHOM[chi]] - (thang - 1) - 1) % 9 + 1
    cung = [{"cung": c, "vi": CUNG_VI[c], "phuong": CUNG_PHUONG[c], "so": (so - 1 + i) % 9 + 1,
             "sao": NINE_STAR[(so - 1 + i) % 9]} for i, c in enumerate(LUO_PATH)]
    nh = next(c["cung"] for c in cung if c["so"] == 5)
    return {"nam": nam, "thang": thang, "tiet": {"han": THANG_TIET[thang - 1][0], "vi": THANG_TIET[thang - 1][1],
            "tu": _tiet_ngay(nam, thang), "den": _tiet_ngay(nam, thang + 1) if thang < 12 else _tiet_ngay(nam + 1, 1)},
            "so": so, "sao": NINE_STAR[so - 1], "cung": cung, "ngu_hoang": nh}


def phi_tinh(p: Any) -> dict[str, Any]:
    """Phi tinh Huyền Không cho một căn: vận bàn, sơn tinh, hướng tinh, cách phạm theo Thẩm thị.

    p: {"huong": độ la bàn của hướng nhà, "nam": năm xây xong hoặc sửa lớn} hoặc {"huong", "van": 1–9}.
    "the": "tu_dong" (mặc định: lệch từ 3 độ thì dùng thế quái), "co" hoặc "khong".
    """
    if not isinstance(p, dict):
        raise PhongThuyError("INPUT_INVALID", "đầu vào là một object")
    extra = set(p) - {"huong", "nam", "van", "the", "nam_xem", "thang_xem"}
    if extra:
        raise PhongThuyError("FIELD_UNKNOWN", "trường không dùng: " + ", ".join(sorted(extra)))
    hk = load_huyen_khong()
    th = toa_huong(p.get("huong"))
    if (p.get("nam") is None) == (p.get("van") is None):
        raise PhongThuyError("VAN_INVALID", "cho một trong hai: nam (năm xây xong hoặc sửa lớn) hoặc van (1–9)")
    if p.get("nam") is not None:
        vo = van_of(p["nam"])
        van = vo["van"]["so"]
        van_info = {"so": van, "sao": NINE_STAR[van - 1], "tu": vo["van"]["tu"], "den": vo["van"]["den"], "nam": p["nam"]}
    else:
        van = p["van"]
        if isinstance(van, bool) or not isinstance(van, int) or not 1 <= van <= 9:
            raise PhongThuyError("VAN_INVALID", "van là số nguyên 1–9")
        van_info = {"so": van, "sao": NINE_STAR[van - 1]}
    if p.get("thang_xem") is not None and p.get("nam_xem") is None:
        raise PhongThuyError("THANG_INVALID", "thang_xem cần đi cùng nam_xem")
    the = p.get("the", "tu_dong")
    if the not in ("tu_dong", "co", "khong"):
        raise PhongThuyError("THE_INVALID", "the là tu_dong, co hoặc khong")
    toa = th["toa"]
    kiem = _kiem(toa)
    dung_the = the == "co" or (the == "tu_dong" and kiem["lech"] >= hk["nguong_the_do"])
    ha = _ban(van, toa["han"], False)
    b = _ban(van, toa["han"], True) if dung_the else ha
    sn, hn = b["cung_son"], b["cung_huong"]
    cung = []
    for g in LUO_PATH:
        n = LUO_NUM[g]
        cung.append({"cung": g, "vi": CUNG_VI[g], "phuong": CUNG_PHUONG[g], "so": n, "van": b["van_ban"][n],
                     "son": b["son_tinh"]["ban"][n], "huong": b["huong_tinh"]["ban"][n],
                     "la": "son" if n == sn else "huong" if n == hn else None})
    cach: list[dict[str, Any]] = []

    def add(rid: str, loai: str, giai: str) -> None:
        cach.append({**_hk_rule(hk, rid), "loai": loai, "giai": giai})

    vs = NINE_STAR[van - 1]
    if b["pham"] == "dao_son_dao_huong":
        add("dao_son_dao_huong", "tot", f"Sao {vs} (sao mạnh của vận {van}) của bàn sơn nằm sau lưng nhà, của bàn hướng nằm "
            "trước mặt nhà, đúng chỗ. Sách gọi là đáo sơn đáo hướng, cách đặt hướng tốt.")
    elif b["pham"] == "thuong_son_ha_thuy":
        add("ky_thuong_son", "ky", f"Sao {vs} của bàn sơn chạy ra trước mặt nhà, của bàn hướng chạy ra sau lưng: đổi chỗ "
            "cho nhau. Sách gọi là thượng sơn hạ thủy, cách đặt hướng kỵ nhất.")
    elif b["pham"] == "ha_thuy":
        add("dao_son_dao_huong", "ky", f"Cả hai sao {vs} đều nằm trước mặt nhà; sao của bàn sơn lẽ ra ở sau lưng. Sách ghi "
            "là phạm hạ thủy (犯下水).")
    elif b["pham"] == "thuong_son":
        add("dao_son_dao_huong", "ky", f"Cả hai sao {vs} đều nằm sau lưng nhà; sao của bàn hướng lẽ ra ở trước mặt. Sách "
            "ghi là phạm thượng sơn (犯上山).")
    for x in b["phuc_ngam"]:
        add("phuc_ngam", "ky", f"Bàn {'sơn' if x == 'son_tinh' else 'hướng'} có số 5 vào giữa và đi thuận, nên ô nào cũng "
            "gặp lại đúng số của mình. Sách gọi là phục ngâm, họa nặng hơn thượng sơn hạ thủy.")
    if b["phan_ngam"]:
        add("phan_ngam_5", "ky", "Vận 5 và nhà nằm trên trục Đông Bắc, Tây Nam: sách ghi phạm phản ngâm, kèm thượng sơn "
            "hạ thủy.")
    nt = b["nhap_tu"]
    if nt:
        tu = van_info.get("tu")
        nam_tu = tu + nt["sau"] if tu is not None else None
        when = f", tức khoảng năm {nam_tu}" if nam_tu else ""
        luc = (f"ngay trong vận {van} lúc xây" if not nt["sau"] else
               f"tới vận {nt['van']}{when} (sau {nt['sau']} năm tính từ đầu vận xây)")
        add("nhap_tu", "ghi", f"Bàn hướng có số {nt['van']} ở giữa, nên {luc}, sách nói nhà nhập tù, khí suy. Có cửa "
            "hoặc nước ở phương đối diện thì sách nói có thể không tù.")
        nt = {**nt, "nam": nam_tu}
    else:
        add("nhap_tu", "ghi", "Bàn hướng có số 5 ở giữa; sách nói số 5 vào giữa thì không nhập tù.")
    if dung_the:
        doi = [("sơn" if x == "son_tinh" else "hướng") for x in ("son_tinh", "huong_tinh") if b[x]["doi"]]
        add("the_quai", "ghi", (f"Hướng lệch {kiem['lech']}° khỏi giữa sơn, nên dùng sao thế. Bàn {' và '.join(doi)} "
                                "đổi số vào giữa." if doi else
                                f"Hướng lệch {kiem['lech']}° khỏi giữa sơn, nên xét sao thế; ở nhà này sao thế trùng số cũ, bàn không đổi."))
    if kiem["lech"] >= hk["nguong_the_do"] and kiem["loai"] != "kiem_duoc":
        add("kiem_sai", "ky", ("Hướng lệch sang sơn " + kiem["ke"]["vi"] + (" khác quái" if kiem["loai"] == "xuat_quai"
                               else " khác âm dương") + ". Sách gọi là " + ("ra khỏi quái (出卦)" if kiem["loai"] == "xuat_quai"
                               else "sai âm dương (差錯)") + " và dặn nên tránh."))
    # Thành môn: tính theo vận lúc xây; sách nói qua vận thì hết.
    tm = _thanh_mon(b)
    for x in tm:
        ten = f"{x['phuong']} (sơn {x['son']['vi']})" + (", thành môn chính" if x["chinh"] else "")
        if x["dung_duoc"]:
            add("thanh_mon_quyet", "ghi", f"Thành môn ở phương {ten}: vận {van} dùng được. Vận bàn ở cung đó là số {x['van_sao']}, "
                f"ứng sơn {x['theo']['vi']} thuộc âm, đặt vào giữa đi nghịch thì sao {vs} tới đúng phương này. Sách nói phương này "
                "có nước sáng hoặc chỗ trống đón khí thì mới tính, và chỉ tốt trong vận xây.")
        else:
            add("thanh_mon_quyet", "ghi", f"Thành môn ở phương {ten}: vận {van} không dùng được, vì số {x['van_sao']} của vận bàn "
                f"ứng sơn {x['theo']['vi']} thuộc dương.")
    cuc = _cuc(b, van)
    if cuc["hop_thap"]:
        add("hop_thap", "tot", "Ở cả tám phương, số vận bàn cộng số bàn " + " và bàn ".join(
            "sơn" if x == "son" else "hướng" for x in cuc["hop_thap"]) + " đều bằng 10. Sách gọi là toàn cục hợp thập, vận nào cũng tốt.")
    if cuc["tam_ban"]:
        add("tam_ban", "tot", "Ở cả chín ô, ba số hợp thành bộ 1-4-7, 2-5-8 hoặc 3-6-9. Sách gọi là toàn cục hợp tam ban, "
            "ngang với hợp thập." + (" Cục này cũng phạm phản ngâm, phục ngâm như sách ghi." if b["phuc_ngam"] or b["phan_ngam"] else ""))
    dk = cuc["da_kiep"]
    if dk:
        nhom = ", ".join(CUNG_PHUONG[g] for g in dk["cung"])
        if dk["khong_dung"]:
            add("da_kiep_tru", "ghi", f"Hai sao {vs} cùng tới trước mặt, nhóm {nhom} hợp thành bộ ba, nhưng cục này phạm phản ngâm, "
                "phục ngâm nên sách không dùng đả kiếp.")
        else:
            xem = CUNG_PHUONG[dk["xem"]]
            add("da_kiep", "tot" if dk["loai"] == "that" else "ghi",
                f"Hai sao {vs} cùng tới trước mặt, nhóm {nhom} hợp thành bộ ba: sách gọi là đả kiếp "
                + ("thật" if dk["loai"] == "that" else "giả") + f", tốt hay không còn tùy thế đất phía {xem}."
                + (f" Sách dặn cục này phải để trống phía {CUNG_PHUONG[dk['nen_trong']]}." if dk["nen_trong"] else ""))
            add("da_kiep_suc", "ghi", "Sách nói đả kiếp chỉ là cách dùng khi khó tìm đất, sức kém cách đáo sơn đáo hướng.")
    ln = None
    nam_xem = p.get("nam_xem")
    vx_info = van_of(nam_xem) if nam_xem is not None else None
    vx = vx_info["van"]["so"] if vx_info else van
    tp = _thuy_phap(b, vx, (nam_xem - vx_info["van"]["tu"]) if vx_info else 0)
    tp["theo"] = "nam_xem" if vx_info else "van_xay"
    sx = NINE_STAR[vx - 1]
    if tp["nuoc"]["giua"]:
        add("thuy_phap", "ghi", f"Vận {vx}: sao {sx} của bàn hướng nằm ở ô giữa, không có phương để đón nước.")
    else:
        add("thuy_phap", "ghi", f"Vận {vx}: sao {sx} của bàn hướng ở phía {tp['nuoc']['phuong']}, phía này hợp chỗ thấp, có nước; "
            "có nhà cao, đất cao chắn thì sách nói không tốt."
            + (f" Sao {sx} của bàn sơn ở phía {tp['cao']['phuong']}, phía này hợp đất cao, nhà đặc." if not tp["cao"]["giua"] else ""))
    if tp["nuoc_tuong_dac"] or tp["cao_tuong_dac"]:
        trung = [x for x, ok in ((f"phía hợp nước trùng phương linh thần ({tp['linh']['phuong']})", tp["nuoc_tuong_dac"]),
                                 (f"phía hợp đất cao trùng phương chính thần ({tp['chinh']['phuong']})", tp["cao_tuong_dac"])) if ok]
        add("thuy_phap_tuong_dac", "tot", f"Vận {vx}: " + " và ".join(trung)
            + ". Sách nói bàn sao hợp với linh thần, chính thần thì sức càng mạnh.")
    if tp["cung_nguyen"]:
        add("thuy_phap_dong_nguyen", "ghi", "Các phía " + ", ".join(f"{x['phuong']} (sao {x['sao']})" for x in tp["cung_nguyen"])
            + f" có sao của vận sau trong cùng nguyên; có nước ở đây sách nói cũng hợp.")
    if nam_xem is not None:
        ln = _luu_nien(b, nam_xem)
        nh, tt = ln["ngu_hoang"], ln["thai_tue"]
        if nh["toi_toa"]:
            add("ngu_hoang_tu_tao", "ky", f"Năm {ln['nam']} sao {ln['sao']} vào giữa, Ngũ Hoàng bay tới {nh['phuong']}, đúng phía "
                "sau lưng nhà này. Sách dặn năm như vậy kỵ xây, sửa.")
        elif nh["cung"] == "中":
            add("ngu_hoang_tu_tao", "ghi", f"Năm {ln['nam']} Ngũ Hoàng ở ô giữa, không tới phía sau lưng nhà này.")
        else:
            add("ngu_hoang_tu_tao", "ghi", f"Năm {ln['nam']} Ngũ Hoàng bay tới {nh['phuong']}, không phải phía sau lưng nhà này"
                + (" (nhưng là phía trước mặt)" if nh["toi_huong"] else "") + ".")
        add("thai_tue", "ghi",
            f"Năm {ln['nam']} là năm {tt['chi_vi']}, Thái Tuế ở phương {tt['phuong']}"
            + (", là phía sau lưng nhà này" if tt["o_toa"] else ", là phía trước mặt nhà này" if tt["o_huong"] else "")
            + ". Sách dặn xây sửa không phạm phương Thái Tuế.")
        if p.get("thang_xem") is not None:
            st = sao_thang(nam_xem, p["thang_xem"])
            ln["thang"] = st
            ngay = f" (từ {st['tiet']['tu'][:10]})" if st["tiet"]["tu"] else ""
            if st["ngu_hoang"] == "中":
                add("sao_thang_5", "ky", f"Tháng {st['thang']}{ngay} Ngũ Hoàng vào giữa: sách dặn cả tháng tám phương đều không nên "
                    "động thổ, xây sửa.")
            else:
                nhp = CUNG_PHUONG[st["ngu_hoang"]]
                lung = st["ngu_hoang"] == NUM_LUO[b["cung_son"]]
                add("sao_thang", "ky" if lung else "ghi", f"Tháng {st['thang']}{ngay} sao {st['sao']} vào giữa, Ngũ Hoàng tháng bay tới "
                    f"phía {nhp}" + (", đúng sau lưng nhà: tránh động thổ phía này trong tháng." if lung else "; tránh động thổ phía này trong tháng."))
    the_out = None
    if dung_the:
        the_out = {x: {k: b[x][k] for k in ("den", "vao", "di", "theo", "doi")} for x in ("son_tinh", "huong_tinh")}
    return {"ok": True, "schema": SCHEMA, "toa_huong": {k: th[k] for k in ("goi", "huong", "toa")},
            "van": van_info, "kiem": {**kiem, "dung_the": dung_the},
            "son_tinh": {k: ha["son_tinh"][k] for k in ("den", "vao", "di", "theo")},
            "huong_tinh": {k: ha["huong_tinh"][k] for k in ("den", "vao", "di", "theo")},
            "the_quai": the_out, "cung": cung, "pham": b["pham"], "nhap_tu": nt,
            "thanh_mon": tm, "luu_nien": ln, "cuc": cuc, "thuy_phap": tp,
            "cach": cach, "dem": {k: sum(1 for c in cach if c["loai"] == k) for k in ("tot", "ky", "ghi")},
            "ghi_chu": [
                "Theo Thẩm Thị Huyền Không Học (沈氏玄空學), một sách, một phái. Các sách trước không nói rõ cách lập bàn, "
                "nên KHK không đếm được đa số sách. Phép tính khớp bảng lập sẵn 216 dòng của chính sách.",
                "Vận lấy theo năm xây xong hoặc năm sửa lớn của căn nhà: sách ghi mỗi căn theo vận lúc xây, sửa (修造). "
                "Chung cư lấy năm tòa nhà xây xong. (Suy luận từ dữ liệu hiện có: sách không nói về chung cư, cũng không "
                "nói về năm dọn vào.)",
                "Hướng đo như ở bước 2. Lệch khỏi giữa sơn từ 3 độ thì dùng sao thế (phần phụ của 申聽禪 trong sách; "
                "Thẩm thị nói lệch ba bốn phân).",
                "Thành môn tính theo vận lúc xây và sơn cùng nguyên với hướng nhà. Thành môn chính: sách nêu ví dụ cho bốn "
                "hướng chính; bốn hướng góc KHK xét theo cùng phép hợp số Hà Đồ. (Suy luận từ dữ liệu hiện có.)",
                "Thành môn, linh thần chỉ có nghĩa khi phương đó thật sự có nước hoặc chỗ trống; KHK không nhìn được quanh nhà, "
                "người xem tự đối chiếu.",
                "Đáo sơn đáo hướng chỉ đúng khi sau lưng thật có chỗ cao, trước mặt thật có nước hoặc chỗ trống. Nước ở phía "
                "khác thì xem số bàn hướng của phía đó trong bảng: sách nói sao vượng bàn hướng phải tới chỗ có nước "
                "(quyển 3, 水里排龙要当元得令之星，排到三叉水口).",
                "KHK chỉ kể điều sách nói, không cộng điểm và không kết luận nhà tốt hay xấu."]}


LOAI_THE_DAT = {"cat": "Sách nói tốt", "hung": "Sách nói kỵ", "ghi": "Sách nói tùy lúc"}


TLB_NOTE = ("Phép chia theo Lỗ Ban Kinh quyển 1: thước dài 1 thước 4 tấc 4 phân thước thợ, 8 cung, mỗi cung 1 tấc 8 phân; "
            "bảy ví dụ của sách khớp cả bảy. Tên cung theo đa số sách (Sự Lâm Quảng Ký, Dương Trạch Thập Thư, Lỗ Ban Kinh).")
TLB_CM_NOTE = ("Đổi cm ra tấc theo độ dài thước thợ người dùng nhập. Sách không ghi thước thợ dài bao nhiêu cm. "
               "(Suy luận từ dữ liệu hiện có.)")


def _tlb_khoang(x: int, idx: int, ten: list[str], tot: list[bool], step: int) -> dict[str, Any]:
    """Khoảng (đơn vị 1/100 tấc) của cung chứa x, và khoảng cung tốt gần nhất phía dưới, phía trên."""
    lo = (x // step) * step

    def tim(start: int, d: int) -> dict[str, Any] | None:
        k = start
        for _ in range(9):
            if k < 0:
                return None
            if tot[(k // step) % 8]:
                return {"tu": k / 100, "den": (k + step) / 100, "cung": ten[(k // step) % 8]}
            k += d * step
        return None

    return {"hien_tai": {"tu": lo / 100, "den": (lo + step) / 100, "cung": ten[idx]},
            "tot_duoi": tim(lo - step, -1) if not tot[idx] else None,
            "tot_tren": tim(lo + step, 1) if not tot[idx] else None}


def thuoc_lo_ban_bang() -> dict[str, Any]:
    """Bảng tra Thước Lỗ Ban (không cần số đo): tám cung, mặt sau, chỗ sách lệch, các thước đang bán (nhãn tục lệ)."""
    d = load_thuoc_lo_ban()
    nguon = load_nguon()
    ten = lambda k: nguon[k]["vi"] if k in nguon else k  # noqa: E731
    return {"ok": True, "schema": SCHEMA,
            "do_dai": {"tong_tac": d["do_dai"][0]["tong_tac"], "cung_tac": d["do_dai"][0]["cung_tac"],
                       "han": d["do_dai"][0]["han"], "dich": d["do_dai"][0]["dich"], "nguon": ten("lbk")},
            "cung": [{k: c[k] for k in ("so", "han", "vi", "tot", "nghia", "lbk", "slqj")} for c in d["cung"]],
            "mat_sau": [{k: c[k] for k in ("so", "han", "vi")} for c in d["mat_sau"]["cung"]],
            "doi_chieu": d["doi_chieu"],
            "thuoc_nay": {"nhan": d["nhan_tuc_le"], "muc": d["thuoc_nay"]},
            "sach": [ten(k) for k in ("slqj", "lbk", "dttt")],
            "ghi_chu": [TLB_NOTE, "Ba sách không ghi một thước thợ dài bao nhiêu cm; muốn nhập cm thì cần độ dài thước thợ "
                        "đang dùng. (Suy luận từ dữ liệu hiện có.)"]}


def thuoc_lo_ban(p: Any) -> dict[str, Any]:
    """Thước Lỗ Ban theo sách. `p` là số tấc thước thợ, hoặc {"tac": 28} hoặc {"cm": 87.5, "thuoc_tho_cm": 31.2}.

    Trả cung mặt trước, mặt sau (dttt), sao của tấc (áp bạch), khoảng cung tốt gần nhất; nếu nhập cm thì kèm cung trên
    các thước đang bán (nhãn tục lệ, chưa có sách)."""
    d = load_thuoc_lo_ban()
    if isinstance(p, (int, float)) and not isinstance(p, bool):
        p = {"tac": p}
    if not isinstance(p, dict):
        raise PhongThuyError("TLB_INPUT", "Cần số tấc thước thợ, hoặc {\"cm\": …, \"thuoc_tho_cm\": …}.")
    cm = p.get("cm")
    tho = p.get("thuoc_tho_cm")
    try:
        if cm is not None:
            cm = float(cm)
            if tho is None:
                raise PhongThuyError("TLB_THUOC_THO", "Nhập cm thì cần độ dài một thước thợ (thuoc_tho_cm), vì sách không ghi.")
            tho = float(tho)
            if not 20 <= tho <= 40:
                raise PhongThuyError("TLB_THUOC_THO", "Độ dài thước thợ phải trong khoảng 20–40 cm.")
            tac = cm / tho * 10
        else:
            tac = float(p.get("tac"))
    except PhongThuyError:
        raise
    except (TypeError, ValueError):
        raise PhongThuyError("TLB_INPUT", "Số đo không hợp lệ.") from None
    if not 0 < tac <= 1000 or (cm is not None and not 0 < cm <= 5000):
        raise PhongThuyError("TLB_RANGE", "Số đo phải lớn hơn 0 và không quá 100 thước thợ (5.000 cm).")
    step = 180  # 1 tấc 8 phân, đơn vị 1/100 tấc để tránh sai số số thực
    x = round(tac * 100)
    idx = (x // step) % 8
    cung = d["cung"][idx]
    sau = d["mat_sau"]["cung"][idx]
    n_tac = -(-x // 100)  # tấc thứ mấy (làm tròn lên): 21 tấc là tấc thứ 21
    sao = d["ap_bach"]["sao_tac"][(n_tac - 1) % 10]
    ten = [c["vi"] for c in d["cung"]]
    tot = [c["tot"] for c in d["cung"]]
    kh = _tlb_khoang(x, idx, ten, tot, step)
    if cm is not None:
        for k in ("hien_tai", "tot_duoi", "tot_tren"):
            if kh[k]:
                kh[k]["tu_cm"] = round(kh[k]["tu"] * tho / 10, 1)
                kh[k]["den_cm"] = round(kh[k]["den"] * tho / 10, 1)
    out: dict[str, Any] = {
        "ok": True, "schema": SCHEMA, "tac": round(tac, 2),
        "cung": {"so": cung["so"], "han": cung["han"], "vi": cung["vi"], "tot": cung["tot"], "nghia": cung["nghia"],
                 "vi_tri_phan": round((x % step) / 10, 1)},
        "mat_sau": {"han": sau["han"], "vi": sau["vi"], "nguon": "dttt"},
        "ap_bach": {"tac_thu": n_tac, "sao": sao, "bach": "Bạch" in sao},
        "khoang": kh,
        "ghi_chu": [TLB_NOTE,
                    "Mặt sau theo Dương Trạch Thập Thư quyển 676: cùng độ dài, tốt xấu như mặt trước.",
                    "Áp bạch: tấc thứ 1, 6, 8 (tính trong mỗi thước) là sao Bạch, tốt (Sự Lâm Quảng Ký mục 飛白尺法, Lỗ Ban Kinh bài 曲尺詩)."],
    }
    if cm is not None:
        out["cm"] = cm
        out["thuoc_tho_cm"] = tho
        out["ghi_chu"].append(TLB_CM_NOTE)
        nay = []
        for t in d["thuoc_nay"]:
            n = len(t["cung"])
            r = cm % t["cm"]
            nay.append({"id": t["id"], "cm": t["cm"], "dung": t["dung"], "cung": t["cung"][min(int(r / (t["cm"] / n)), n - 1)]})
        out["thuoc_nay"] = {"nhan": d["nhan_tuc_le"], "muc": nay}
    return out


def the_dat(chon: Any = None) -> dict[str, Any]:
    """Bảng kiểm thế đất (dttt, 論宅外形第一). `chon` là các mục người dùng thấy đúng với nhà mình; chỉ đếm, không chấm điểm."""
    d = load_the_dat()
    chon = _ids(chon, [m["id"] for m in d["muc"]])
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


def the_nuoc(chon: Any = None) -> dict[str, Any]:
    """Bảng kiểm thế nước đồng bằng (Thủy Long Kinh quyển 671, Quản Thị quyển 663, Táng Kinh Dực quyển 670). Chỉ đếm."""
    d = load_the_nuoc()
    nguon = load_nguon()
    chon = _ids(chon, [m["id"] for m in d["muc"]])
    hit = [m for m in d["muc"] if m["id"] in set(chon)]
    return {"ok": True, "schema": SCHEMA, "loai": LOAI_THE_DAT,
            "nhom": [{"key": g["key"], "ten": g["ten"], "ghi": g.get("ghi")} for g in d["nhom"]],
            "muc": [{**{k: m[k] for k in ("id", "nhom", "loai", "han", "viec", "dich", "quyen", "muc_sach")},
                     "nguon": {"id": m["nguon"], "vi": nguon[m["nguon"]]["vi"]}} for m in d["muc"]],
            "chon": [m["id"] for m in hit], "dem": {k: sum(1 for m in hit if m["loai"] == k) for k in LOAI_THE_DAT},
            "ghi_chu": ["Câu sách theo Thủy Long Kinh quyển 671 (bài 自然水法 và lời các hình), thêm Quản Thị Địa Lý Chỉ Mông quyển 663 "
                        "và Táng Kinh Dực quyển 670; mỗi sách mới có một bản chép.",
                        "Thủy Long Kinh nói cho đất đồng bằng lấy nước làm mạch (平洋只以水為龍), chung cho nhà ở và mộ. KHK chỉ "
                        "dùng cho nhà ở và đã bỏ phần đoán về con trưởng, con út, đỗ đạt.",
                        "KHK chỉ đếm số câu sách khớp, không cộng thành điểm và không kết luận nhà tốt hay xấu."]}


GOC_BOI_MACH = {"duong": "Sách nói cho nhà ở", "am": "Sách nói cho mộ phần, KHK chỉ lấy phần nguyên lý", "chung": "Sách nói chung cho thế đất"}
_BM_KEYS = ("id", "nhom", "ten", "han", "dich", "goc", "ban", "muc_sach")


def _bm_item(m: dict, nguon: dict[str, dict]) -> dict[str, Any]:
    return {**{k: m[k] for k in _BM_KEYS}, "nguon": {"id": m["nguon"], "vi": nguon[m["nguon"]]["vi"], "han": nguon[m["nguon"]]["han"]},
            "the_dat": list((m.get("khi") or {}).get("the_dat") or []),
            "the_nuoc": list((m.get("khi") or {}).get("the_nuoc") or []),
            **({k: m[k] for k in ("quyen", "nay", "di_ban") if m.get(k)})}


def boi_mach(chon: Any = None, nuoc: Any = None) -> dict[str, Any]:
    """Bồi bổ và giữ mạch: câu sách về sửa thế đất, điều làm đứt mạch, khơi nước. `chon` là các mục thế đất đã bấm
    (mã ở the_dat.yaml); câu liên quan được đánh dấu `lien_quan`. Chỉ kể lời sách, không chấm, không hướng dẫn đặt mộ."""
    d = load_boi_mach()
    nguon = load_nguon()
    chon = set(_ids(chon, [m["id"] for m in load_the_dat()["muc"]]))
    nuoc = set(_ids(nuoc, [m["id"] for m in load_the_nuoc()["muc"]]))
    muc = []
    for m in d["muc"]:
        x = _bm_item(m, nguon)
        k = m.get("khi") or {}
        x["lien_quan"] = sorted(set(k.get("the_dat") or []) & chon) + sorted(set(k.get("the_nuoc") or []) & nuoc)
        muc.append(x)
    tt = d["truyen_thuyet"]
    return {"ok": True, "schema": SCHEMA, "goc": GOC_BOI_MACH,
            "nhom": [{k: g.get(k) for k in ("key", "ten", "ghi")} for g in d["nhom"]],
            "muc": muc, "dem_lien_quan": sum(1 for x in muc if x["lien_quan"]),
            "truyen_thuyet": {"nhan": tt["nhan"], "muc": [{k: v[k] for k in ("id", "ten", "han", "ke", "sach", "luu_y")} for v in tt["muc"]]},
            "ghi_chu": ["Câu sách lấy từ chín bộ sách cổ, phần lớn mới có một bản chép trên Wikisource; mục nào đã so hai bản thì ghi rõ.",
                        "Nhiều câu gốc là sách nói về mộ phần. KHK chỉ lấy phần nguyên lý dùng được cho đất ở, không chấm huyệt và không hướng dẫn đặt mộ.",
                        "Dòng \"Nhà ngày nay\" là cách hiểu của KHK. (Suy luận từ dữ liệu hiện có.)",
                        "Trấn yểm, khai mở long mạch: sách đã đọc không dạy cách làm, nên KHK chỉ ghi là truyền thuyết."]}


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


# Tám sao du niên (dttt thiên 3, mục 吉星三 凶星五); trùng bảng STAR của web/bat_trach.py (ca kiểm so hai bảng).
SAO = {
    "生": {"han": "生氣", "vi": "Sinh Khí", "cuu": "Tham Lang", "hanh": "木", "tot": True},
    "天": {"han": "天乙", "vi": "Thiên Ất", "cuu": "Cự Môn", "hanh": "土", "tot": True},
    "延": {"han": "延年", "vi": "Diên Niên", "cuu": "Vũ Khúc", "hanh": "金", "tot": True},
    "伏": {"han": "伏位", "vi": "Phục Vị", "cuu": "Phụ Bật", "hanh": "木", "tot": True},
    "禍": {"han": "禍害", "vi": "Họa Hại", "cuu": "Lộc Tồn", "hanh": "土", "tot": False},
    "六": {"han": "六煞", "vi": "Lục Sát", "cuu": "Văn Khúc", "hanh": "水", "tot": False},
    "五": {"han": "五鬼", "vi": "Ngũ Quỷ", "cuu": "Liêm Trinh", "hanh": "火", "tot": False},
    "絕": {"han": "絕命", "vi": "Tuyệt Mệnh", "cuu": "Phá Quân", "hanh": "金", "tot": False},
}
HANH_VI = {"木": "Mộc", "火": "Hỏa", "土": "Thổ", "金": "Kim", "水": "Thủy"}
SINH = {"木": "火", "火": "土", "土": "金", "金": "水", "水": "木"}
KHAC = {"木": "土", "土": "水", "水": "火", "火": "金", "金": "木"}


def quan_he(sao_hanh: str, cung_hanh: str) -> str:
    if sao_hanh == cung_hanh:
        return "ty_hoa"
    if SINH[sao_hanh] == cung_hanh:
        return "sao_sinh_cung"
    if SINH[cung_hanh] == sao_hanh:
        return "cung_sinh_sao"
    return "sao_khac_cung" if KHAC[sao_hanh] == cung_hanh else "cung_khac_sao"


def _ring(cung: str) -> dict[str, str]:
    """Sao du niên của tám phương cho người cung `cung`, đếm theo câu quyết trong bo_tri.yaml."""
    q = load_bo_tri()["cung"][cung]["quyet"]
    i = GUA8.index(cung)
    return {cung: "伏"} | {GUA8[(i + k + 1) % 8]: q[k + 1] for k in range(7)}


def _cung(v: Any, field: str = "cung") -> str:
    if not isinstance(v, str) or len(v) != 1 or v not in GUA8:
        raise PhongThuyError("CUNG_INVALID", f"{field} là một trong 乾 坎 艮 震 巽 離 坤 兌")
    return v


def ngu_hanh(cung: Any) -> dict[str, Any]:
    """Tám phương của người cung `cung`: sao gì, hành gì, rơi vào phương hành gì, sách 五行生剋訣 nói sao."""
    cung = _cung(cung)
    d = load_ngu_hanh()
    ca = {(c["sao"], c["cung"]): c for c in d["ca"]}
    rows = []
    for g, k in sorted(_ring(cung).items(), key=lambda x: "坎艮震巽離坤兌乾".index(x[0])):
        st, gh = SAO[k], d["hanh_cung"][g]
        row = {"cung": g, "vi": CUNG_VI[g], "phuong": CUNG_PHUONG[g], "hanh_cung": gh, "hanh_cung_vi": HANH_VI[gh],
               "sao": {"key": k, **st, "hanh_vi": HANH_VI[st["hanh"]]},
               "quan_he": quan_he(st["hanh"], gh), "quan_he_vi": d["quan_he"][quan_he(st["hanh"], gh)]}
        c = ca[(st["hanh"], gh)]
        if k == "伏":
            row["sach"] = None  # bài này không nói riêng cho Phục Vị
        else:
            row["sach"] = {"ket": c.get("theo_sao", {}).get(k, c["ket"]), "han": c["han"], "dich": c["dich"],
                           **({"han_them": c["han_them"]} if c.get("han_them") else {})}
        rows.append(row)
    return {"ok": True, "schema": SCHEMA, "cung": cung, "vi": CUNG_VI[cung], "hanh": d["hanh_cung"][cung],
            "nguon": {"id": d["nguon"], "quyen": d["quyen"], "muc": d["muc_sach"]}, "tong": d["tong"],
            "phuong": rows,
            "ghi_chu": ["Lời sách theo bài 五行生剋訣, dttt quyển 676; chỉ một sách, chưa đối chiếu sách thứ hai.",
                        "Bài này không nói riêng cho Phục Vị; KHK để trống, không tự suy ra."]}


def noi_hinh(chon: Any = None) -> dict[str, Any]:
    """Bảng kiểm trong nhà (dttt thiên 8). Chỉ đếm câu khớp, không chấm điểm."""
    d = load_noi_hinh()
    ids = [m["id"] for m in d["muc"]]
    chon = _ids(chon, ids)
    hit = [m for m in d["muc"] if m["id"] in set(chon)]
    return {"ok": True, "schema": SCHEMA,
            "nguon": {"id": d["nguon"], "quyen": d["quyen"], "muc": d["muc_sach"]},
            "loai": LOAI_THE_DAT,
            "nhom": [{"key": g["key"], "ten": g["ten"], "ghi": g.get("ghi")} for g in d["nhom"]],
            "muc": [{k: m[k] for k in ("id", "nhom", "loai", "han", "viec", "dich")} for m in d["muc"]],
            "chon": [m["id"] for m in hit], "dem": {k: sum(1 for m in hit if m["loai"] == k) for k in LOAI_THE_DAT},
            "ghi_chu": ["Câu sách theo dttt quyển 677, thiên 論宅內形第八; chỉ một sách, chưa đối chiếu sách thứ hai.",
                        "KHK chỉ đếm số câu sách khớp, không cộng thành điểm và không kết luận nhà tốt hay xấu."]}


def _ids(chon: Any, ids: list[str]) -> list[str]:
    if chon is None:
        return []
    if not isinstance(chon, list) or not all(isinstance(x, str) for x in chon):
        raise PhongThuyError("CHON_INVALID", "chon là danh sách mã mục")
    lost = sorted(set(chon) - set(ids))
    if lost:
        raise PhongThuyError("CHON_UNKNOWN", "mã mục không có: " + ", ".join(lost))
    return chon


def xem_nha(p: Any) -> dict[str, Any]:
    """Gộp các bước cho một căn nhà: người ở (cung mệnh), hướng nhà, chỗ đặt cửa, bếp, phòng ngủ, thế đất, trong nhà.

    Trả về danh sách điều sách nói, chia ba loại (hop: sách nói tốt, ky: sách nói kỵ, ghi: tùy lúc), cùng cách sửa có
    sách cho từng điều kỵ. Không cộng điểm, không kết luận nhà tốt hay xấu.
    """
    if not isinstance(p, dict):
        raise PhongThuyError("INPUT_INVALID", "đầu vào là một object")
    extra = set(p) - {"nguoi", "huong", "cua", "bep", "phong", "the_dat", "noi_hinh", "the_nuoc", "ban_cong", "lay"}
    if extra:
        raise PhongThuyError("FIELD_UNKNOWN", "trường không dùng: " + ", ".join(sorted(extra)))
    nguoi = p.get("nguoi")
    if not isinstance(nguoi, list) or not 1 <= len(nguoi) <= 2:
        raise PhongThuyError("NGUOI_INVALID", "nguoi là danh sách 1 hoặc 2 cung mệnh, người đầu là chủ nhà")
    nguoi = [_cung(x, "nguoi") for x in nguoi]
    lay = p.get("lay", "cua")
    if lay not in ("cua", "ban_cong"):
        raise PhongThuyError("LAY_INVALID", "lay là cua (theo cửa căn hộ) hoặc ban_cong")
    if lay == "ban_cong" and p.get("ban_cong") is None:
        raise PhongThuyError("BAN_CONG_INVALID", "lay ban_cong thì phải có độ ban_cong")
    if lay == "ban_cong" and p.get("cua") is not None:
        raise PhongThuyError("FIELD_UNKNOWN", "lay ban_cong thì không chọn cua: ban công thay cho cửa")
    # Chung cư: hướng chính là cửa căn hộ (như sách xét cửa) hoặc ban công (cách hiểu đời nay); hướng kia để đối chiếu.
    th = toa_huong(p["ban_cong"] if lay == "ban_cong" else p.get("huong"))
    alt = p.get("huong") if lay == "ban_cong" else p.get("ban_cong")
    bc = toa_huong(alt) if alt is not None else None
    huong_g, toa_g = th["huong"]["que"], th["toa"]["que"]
    cua = _cung(p["cua"], "cua") if p.get("cua") is not None else huong_g  # mặc định cửa ở mặt tiền
    bep = _cung(p["bep"], "bep") if p.get("bep") is not None else None
    phong = _cung(p["phong"], "phong") if p.get("phong") is not None else None
    td = the_dat(p.get("the_dat"))
    nh = noi_hinh(p.get("noi_hinh"))
    tw = the_nuoc(p.get("the_nuoc"))
    bt = load_bo_tri()
    nhh = {(c["sao"], c["cung"]): c for c in load_ngu_hanh()["ca"]}
    hanh_cung = load_ngu_hanh()["hanh_cung"]
    muc: list[dict[str, Any]] = []
    trig: dict[str, Any] = {"sao_xau": set(), "bep_tot": False, "khac_nhom": False,
                            "the_dat": set(td["chon"]), "noi_hinh": set(nh["chon"])}

    def at(cung: str, g: str, vai: str, cho: str) -> None:
        k = _ring(cung)[g]
        st = SAO[k]
        sach = nhh[(st["hanh"], hanh_cung[g])]
        ket_nh = None if k == "伏" else sach.get("theo_sao", {}).get(k, sach["ket"])
        good = st["tot"] if cho != "bep" else not st["tot"]  # bếp ngược lại: sách muốn bếp ở phương xấu
        # Tọa (lưng nhà) chỉ ghi lại: sách xét theo cửa và hướng nhà (mục trach), không xét riêng sao ở tọa.
        loai = "ghi" if cho == "toa" else "hop" if good else "ky"
        muc.append({"loai": loai, "nhom": "sao", "cho": cho, "vai": vai, "cung": g,
                    "phuong": CUNG_PHUONG[g], "sao": {"key": k, **st},
                    "ngu_hanh": {"quan_he": quan_he(st["hanh"], hanh_cung[g]), "ket": ket_nh}})
        if cho == "bep" and st["tot"]:
            trig["bep_tot"] = True
        elif cho != "bep" and not st["tot"] and vai == "chu":
            trig["sao_xau"].add({"cua": "cua", "phong": "o", "toa": "cao"}[cho])

    chu = nguoi[0]
    at(chu, cua, "chu", "cua")
    at(chu, toa_g, "chu", "toa")
    if bep:
        at(chu, bep, "chu", "bep")
    for i, c in enumerate(nguoi):
        if phong:
            at(c, phong, "chu" if i == 0 else "nguoi_2", "phong")
    if len(nguoi) == 2:
        nhom = [bt["cung"][c]["nhom"] for c in nguoi]
        if nhom[0] != nhom[1]:
            trig["khac_nhom"] = True
            vc = bt["vo_chong"][nhom[0]]
            muc.append({"loai": "ghi", "nhom": "vo_chong", "ten": vc["ten"], "han": vc["han"], "dich": vc["dich"]})
    # Hướng nhà mà sách dặn không nên ở (cho người chủ).
    tr = next(m for m in bt["cung"][chu]["muc"] if m["viec"] == "trach")
    if huong_g in (tr.get("ky") or []):
        muc.append({"loai": "ky", "nhom": "trach", "ten": f"Nhà mặt {CUNG_PHUONG[huong_g]}", "han": tr["han"],
                    "dich": tr["dich"]})
        trig["sao_xau"].add("cua")
    for src, r0 in (("the_dat", td), ("noi_hinh", nh), ("the_nuoc", tw)):
        rows, chosen = r0["muc"], set(r0["chon"])
        for m in rows:
            if m["id"] in chosen:
                muc.append({"loai": {"cat": "hop", "hung": "ky", "ghi": "ghi"}[m["loai"]], "nhom": src, "id": m["id"],
                            "ten": m["viec"], "han": m["han"], "dich": m["dich"]})
    sua = []

    def _why(k: dict) -> list[str]:
        why = []
        if set(k.get("sao_xau") or []) & trig["sao_xau"]:
            why.append("sao_xau")
        if k.get("bep_tot") and trig["bep_tot"]:
            why.append("bep_tot")
        if k.get("khac_nhom") and trig["khac_nhom"]:
            why.append("khac_nhom")
        for src in ("the_dat", "noi_hinh"):
            if set(k.get(src) or []) & trig[src]:
                why.append(src)
        return why

    def _khop(k: dict) -> dict[str, list[str]]:
        # Điều nào của căn nhà làm cách sửa này hiện ra: web dùng để xếp cách sửa ngay dưới điều kỵ của nó.
        out = {src: sorted(set(k.get(src) or []) & trig[src]) for src in ("sao_xau", "the_dat", "noi_hinh")}
        return {src: v for src, v in out.items() if v}

    for c in load_cai_tao()["muc"]:
        why = _why(c.get("khi") or {})
        if why:
            sua.append({**{x: c[x] for x in ("id", "ten", "han", "dich", "quyen", "muc_sach")},
                        **({"nay": c["nay"]} if c.get("nay") else {}), **({"loai": c["loai"]} if c.get("loai") else {}),
                        "vi_sao": why, "khop": _khop(c.get("khi") or {})})
    dem = {k: sum(1 for m in muc if m["loai"] == k) for k in ("hop", "ky", "ghi")}
    # Tục lệ: không tính vào dem, luôn kèm nhãn "chưa có sách"; mục khớp điều kỵ đã chọn đứng trước.
    tl = load_tuc_le()
    tuc = []
    for v in tl["muc"]:
        x = {k: v[k] for k in ("id", "ten", "han", "tuc", "sach", "luu_y")} | {"vi_sao": _why(v.get("khi") or {})}
        if v["id"] == "mau_menh":
            h0 = hanh_cung[chu]
            me = next(a for a, b in SINH.items() if b == h0)
            x["goi_y"] = (f"Cung {CUNG_VI[chu]} hành {HANH_VI[h0]}: tục chọn {tl['mau_hanh'][h0]} (hành {HANH_VI[h0]}) "
                          f"và {tl['mau_hanh'][me]} (hành {HANH_VI[me]} sinh {HANH_VI[h0]}).")
        tuc.append(x)
    tuc.sort(key=lambda x: not x["vi_sao"])
    ng = load_nguon()
    boi = []
    for m in load_boi_mach()["muc"]:
        k = m.get("khi") or {}
        why = [x for x, got in (("the_dat", trig["the_dat"]), ("the_nuoc", set(tw["chon"]))) if set(k.get(x) or []) & got]
        if why:
            boi.append({**_bm_item(m, ng), "vi_sao": why})
    doi_chieu = None
    if bc:
        g = bc["huong"]["que"]
        k = _ring(chu)[g]
        doi_chieu = {"la": "cua" if lay == "ban_cong" else "ban_cong", "goi": bc["goi"], "huong": bc["huong"],
                     "toa": bc["toa"], "cung": g, "phuong": CUNG_PHUONG[g], "sao": {"key": k, **SAO[k]},
                     "ghi": "Chỉ để đối chiếu, không tính vào số điều hợp, kỵ."}
    return {"ok": True, "schema": SCHEMA, "toa_huong": {k: th[k] for k in ("goi", "huong", "toa")},
            "nguoi": [{"cung": c, "vi": CUNG_VI[c], "nhom": bt["cung"][c]["nhom"]} for c in nguoi],
            "cua": cua, "bep": bep, "phong": phong, "muc": muc, "dem": dem, "cai_tao": sua, "boi_mach": boi,
            "tuc_le": {"nhan": tl["nhan"], "muc": tuc}, "lay": lay, "doi_chieu": doi_chieu,
            "ghi_chu": ["Xét theo Bát Trạch của Dương Trạch Thập Thư (dttt). Phái Huyền Không xét khác: xem phi tinh ở bước 4 (Thẩm Thị Huyền Không Học).",
                        "Cửa mặc định ở mặt tiền, tức cùng phương với hướng nhà; cửa ở chỗ khác thì chọn lại phương của cửa.",
                        *(["Đang tính theo ban công: coi ban công là chỗ đón nắng gió thay cho cửa. Sách không nói về chung cư; "
                           "đây là cách hiểu cho nhà ngày nay. (Suy luận từ dữ liệu hiện có.)"] if lay == "ban_cong" else []),
                        "Phương của cửa, bếp, phòng tính từ giữa nhà nhìn ra. (Suy luận từ dữ liệu hiện có: sách nói "
                        "\"宅東北\" mà không nói đứng ở đâu.)",
                        "KHK chỉ liệt kê điều sách nói, không cộng điểm và không kết luận nhà tốt hay xấu. Không thay "
                        "cho việc xem nhà thực tế, giấy tờ pháp lý và kết cấu."]}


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


def _validate_ngu_hanh_cai_tao(nguon: dict[str, dict]) -> list[str]:
    errs: list[str] = []
    d = load_ngu_hanh()
    pairs = {(c["sao"], c["cung"]) for c in d["ca"]}
    if len(d["ca"]) != 25 or pairs != {(a, b) for a in SINH for b in SINH}:
        errs.append("ngu_hanh: phải đủ 25 ca, mỗi cặp hành sao và hành phương một ca")
    for c in d["ca"]:
        if c["quan_he"] != quan_he(c["sao"], c["cung"]):
            errs.append(f"ngu_hanh: {c['sao']} vào {c['cung']} sai quan hệ")
        if c["ket"] not in ("tot", "xau", "tron_khong") or not c.get("han") or not c.get("dich"):
            errs.append(f"ngu_hanh: {c['sao']} vào {c['cung']} thiếu trường")
        for k, v in (c.get("theo_sao") or {}).items():
            if k not in SAO or SAO[k]["hanh"] != c["sao"] or v not in ("tot", "xau"):
                errs.append(f"ngu_hanh: {c['sao']} vào {c['cung']} theo_sao {k} sai")
    nh = load_noi_hinh()
    keys = {g["key"] for g in nh["nhom"]}
    seen: set[str] = set()
    for m in nh["muc"]:
        if m["id"] in seen or m["nhom"] not in keys or m["loai"] not in LOAI_THE_DAT or not all(m.get(k) for k in ("han", "viec", "dich")):
            errs.append(f"noi_hinh: mục {m['id']} trùng mã, thiếu trường hoặc sai nhóm")
        seen.add(m["id"])
    ct = load_cai_tao()
    td = {m["id"] for m in load_the_dat()["muc"]}
    for d0, name in ((ct, "cai_tao"), (nh, "noi_hinh"), (d, "ngu_hanh")):
        if d0["nguon"] not in nguon:
            errs.append(f"{name}: nguồn {d0['nguon']} không có trong nguon.yaml")
    for c in ct["muc"]:
        k = c.get("khi") or {}
        if not all(c.get(x) for x in ("id", "ten", "han", "dich", "quyen", "muc_sach")):
            errs.append(f"cai_tao: {c.get('id')} thiếu trường")
        if set(k) - {"sao_xau", "bep_tot", "khac_nhom", "the_dat", "noi_hinh"}:
            errs.append(f"cai_tao: {c['id']} khi có khóa lạ")
        if set(k.get("sao_xau") or []) - {"cua", "o", "cao"}:
            errs.append(f"cai_tao: {c['id']} sao_xau lạ")
        if set(k.get("the_dat") or []) - td or set(k.get("noi_hinh") or []) - seen:
            errs.append(f"cai_tao: {c['id']} trỏ tới mục không có")
        if c.get("loai") not in (None, "tran"):
            errs.append(f"cai_tao: {c['id']} loai lạ")
    tl = load_tuc_le()
    if "chưa có sách" not in tl.get("nhan", ""):
        errs.append("tuc_le: nhãn phải ghi chưa có sách")
    ids: set[str] = set()
    for v in tl["muc"]:
        k = v.get("khi") or {}
        if v.get("id") in ids or not all(v.get(x) for x in ("id", "ten", "han", "tuc", "sach", "luu_y")):
            errs.append(f"tuc_le: {v.get('id')} trùng mã hoặc thiếu trường")
        ids.add(v.get("id"))
        if set(k) - {"the_dat", "noi_hinh"} or set(k.get("the_dat") or []) - td or set(k.get("noi_hinh") or []) - seen:
            errs.append(f"tuc_le: {v['id']} khi sai")
    if "mau_menh" in ids and set(tl.get("mau_hanh") or {}) != set(SINH):
        errs.append("tuc_le: mau_hanh phải đủ năm hành")
    return errs


def _validate_boi_mach(nguon: dict[str, dict]) -> list[str]:
    errs: list[str] = []
    d = load_boi_mach()
    keys = {g["key"] for g in d["nhom"]}
    td = {m["id"] for m in load_the_dat()["muc"]}
    w = load_the_nuoc()
    tn = {m["id"] for m in w["muc"]}
    wk = {g["key"] for g in w["nhom"]}
    if len(tn) != len(w["muc"]):
        errs.append("the_nuoc: trùng mã")
    for m in w["muc"]:
        if (m.get("nhom") not in wk or m.get("loai") not in LOAI_THE_DAT or m.get("nguon") not in nguon
                or not all(m.get(k) for k in ("id", "han", "viec", "dich", "quyen", "muc_sach"))):
            errs.append(f"the_nuoc: mục {m.get('id')} thiếu trường hoặc sai nhóm, loại, nguồn")
    seen: set[str] = set()
    for m in d["muc"]:
        mid = m.get("id")
        if mid in seen or not all(m.get(k) for k in (*_BM_KEYS, "nguon")):
            errs.append(f"boi_mach: {mid} trùng mã hoặc thiếu trường")
            continue
        seen.add(mid)
        if m["nhom"] not in keys or m["goc"] not in GOC_BOI_MACH or m["ban"] not in (1, 2) or m["nguon"] not in nguon:
            errs.append(f"boi_mach: {mid} sai nhóm, gốc, số bản hoặc nguồn")
        if (set(m.get("khi") or {}) - {"the_dat", "the_nuoc"} or not set((m.get("khi") or {}).get("the_dat") or []) <= td
                or not set((m.get("khi") or {}).get("the_nuoc") or []) <= tn):
            errs.append(f"boi_mach: {mid} khi trỏ tới mục không có")
        if m["goc"] == "am" and m["nhom"] == "cach_boi" and not m.get("nay"):
            errs.append(f"boi_mach: {mid} gốc âm trạch phải có dòng nay nói cách hiểu cho đất ở")
    for k in keys:
        if not any(m.get("nhom") == k for m in d["muc"]):
            errs.append(f"boi_mach: nhóm {k} không có mục")
    tt = d["truyen_thuyet"]
    if "chưa có sách" not in tt["nhan"]:
        errs.append("boi_mach: nhãn truyền thuyết phải ghi chưa có sách")
    for v in tt["muc"]:
        if not all(v.get(k) for k in ("id", "ten", "han", "ke", "sach", "luu_y")):
            errs.append(f"boi_mach: truyền thuyết {v.get('id')} thiếu trường")
    return errs


def _validate_huyen_khong(nguon: dict[str, dict]) -> list[str]:
    errs: list[str] = []
    hk = load_huyen_khong()
    if hk["nguon"] not in nguon:
        errs.append(f"huyen_khong: nguồn {hk['nguon']} không có trong nguon.yaml")
    pal, loc, duong, the_sao = _hk_tables()
    nl = hk["nguyen_long"]
    seen = "".join(nl[x][y] for x in ("thien", "nhan", "dia") for y in ("am", "duong"))
    if sorted(seen) != sorted(s["han"] for s in load_son()):
        errs.append("huyen_khong: nguyen_long phải chia đủ 24 sơn, mỗi sơn một lần")
    for x, pos in (("dia", 0), ("thien", 1), ("nhan", 2)):
        if set(nl[x]["am"] + nl[x]["duong"]) != {chars[pos] for chars in pal.values()}:
            errs.append(f"huyen_khong: {x} nguyên phải là sơn thứ {pos + 1} của mỗi cung")
    if set(the_sao) != set(loc) or any(v not in (1, 2, 6, 7, 9) for v in the_sao.values()):
        errs.append("huyen_khong: the_quai_sao phải đủ 24 sơn, sao là 1, 2, 6, 7, 9")
    # Sách: 24 sơn có 13 chữ dùng được sao thế (sao thế khác số cung của chính sơn đó), 11 chữ không.
    if sum(1 for c, v in the_sao.items() if v != loc[c][0]) != 13:
        errs.append("huyen_khong: số sơn có sao thế khác số cung phải là 13 (論起星)")
    ids = {r["id"] for r in hk["quy_tac"]}
    for need in ("van_20", "van_ban", "phi_tinh", "dao_son_dao_huong", "ky_thuong_son", "nhap_tu", "phuc_ngam",
                 "phan_ngam_5", "the_quai", "kiem_sai", "nguong_do", "thanh_mon", "thanh_mon_quyet", "thanh_mon_chinh",
                 "thanh_mon_han", "linh_chinh", "linh_chinh_5", "linh_chinh_5_q5", "ngu_hoang_tu_tao", "thai_tue",
                 "thuy_phap", "thuy_phap_dong_nguyen", "thuy_phap_tuong_dac", "thuy_phap_sai", "da_kiep", "da_kiep_dung",
                 "da_kiep_suc", "da_kiep_tru", "hop_thap", "tam_ban", "sao_thang", "sao_thang_5"):
        if need not in ids:
            errs.append(f"huyen_khong: thiếu quy tắc {need}")
    for r in hk["quy_tac"]:
        if not all(r.get(k) for k in ("id", "ten", "han", "dich", "quyen", "muc")):
            errs.append(f"huyen_khong: quy tắc {r.get('id')} thiếu trường")
        if r.get("nguon", hk["nguon"]) not in nguon:
            errs.append(f"huyen_khong: quy tắc {r.get('id')} có nguồn lạ")
    for x in hk.get("da_kiep_nen_trong", []) + hk.get("da_kiep_khong_dung", []):
        if x["son"] not in loc or not 1 <= x["van"] <= 9:
            errs.append(f"huyen_khong: cục đả kiếp lạ {x}")
    return errs


def _validate_thuoc_lo_ban(nguon: dict[str, dict]) -> list[str]:
    errs: list[str] = []
    d = load_thuoc_lo_ban()
    if [c["so"] for c in d["cung"]] != list(range(1, 9)) or len(d["mat_sau"]["cung"]) != 8:
        errs.append("thuoc_lo_ban: phải có 8 cung mặt trước, 8 cung mặt sau")
    if [c["han"] for c in d["cung"]] != list("財病離義官劫害吉"):
        errs.append("thuoc_lo_ban: thứ tự cung khác 財病離義官劫害吉")
    if sum(1 for c in d["cung"] if c["tot"]) != 4:
        errs.append("thuoc_lo_ban: phải có 4 cung tốt")
    for c in d["cung"]:
        if not all(c.get(k) for k in ("vi", "lbk", "slqj", "nghia", "sao")):
            errs.append(f"thuoc_lo_ban: cung {c.get('han')} thiếu trường")
    for x in d["do_dai"] + d["cach_dung"] + d["ap_bach"]["cau"] + d["thuoc_khac"] + d["doi_chieu"]:
        if x.get("nguon", "slqj") not in nguon:
            errs.append(f"thuoc_lo_ban: nguồn {x.get('nguon')} không có trong nguon.yaml")
    if "chưa có sách" not in d["nhan_tuc_le"]:
        errs.append("thuoc_lo_ban: nhãn thước ngày nay phải ghi chưa có sách")
    for t in d["thuoc_nay"]:
        if not all(t.get(k) for k in ("id", "cm", "dung", "cung", "so_sach")):
            errs.append(f"thuoc_lo_ban: thước {t.get('id')} thiếu trường")
    for ex in d["vi_du"]["lbk"]["muc"]:
        if thuoc_lo_ban(ex["tac"])["cung"]["so"] != ex["cung"]:
            errs.append(f"thuoc_lo_ban: ví dụ lbk {ex['tac']} tấc không ra cung {ex['cung']}")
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
    errs += _validate_ngu_hanh_cai_tao(nguon)
    errs += _validate_huyen_khong(nguon)
    errs += _validate_boi_mach(nguon)
    errs += _validate_thuoc_lo_ban(nguon)
    for need in ("tnk", "dttt", "tnnc", "xkbf", "yhj", "tttkh", "pvl", "tas", "htk", "qtdl", "bst", "tbk", "tkd", "tlk", "slqj", "lbk"):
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
    p.add_argument("--ngu-hanh", help="cung mệnh: ngũ hành sao và phương")
    p.add_argument("--the-nuoc", nargs="?", const="", help="bảng kiểm thế nước đồng bằng; kèm các mã mục, cách nhau bằng dấu phẩy")
    p.add_argument("--boi-mach", nargs="?", const="", help="bồi bổ, giữ mạch; kèm các mã mục thế đất đã chọn, cách nhau bằng dấu phẩy")
    p.add_argument("--xem-nha", help="JSON: nguoi, huong, cua, bep, phong, the_dat, noi_hinh, the_nuoc, ban_cong")
    p.add_argument("--thuoc-lo-ban", help='số tấc thước thợ (28) hoặc JSON {"cm": 87.5, "thuoc_tho_cm": 31.2}')
    p.add_argument("--phi-tinh", help='JSON: {"huong": 172, "nam": 2015} hoặc {"huong": 172, "van": 8}; "the": tu_dong|co|khong; "nam_xem": năm muốn xem sao năm')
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
        if a.the_nuoc is not None:
            r = the_nuoc([x for x in a.the_nuoc.split(",") if x])
            print(json.dumps({k: r[k] for k in ("ok", "chon", "dem", "ghi_chu")}, ensure_ascii=False, indent=1))
            return 0
        if a.boi_mach is not None:
            print(json.dumps(boi_mach([x for x in a.boi_mach.split(",") if x]), ensure_ascii=False, indent=1))
            return 0
        if a.ngu_hanh is not None:
            print(json.dumps(ngu_hanh(a.ngu_hanh), ensure_ascii=False, indent=1))
            return 0
        if a.xem_nha is not None:
            print(json.dumps(xem_nha(json.loads(a.xem_nha)), ensure_ascii=False, indent=1))
            return 0
        if a.thuoc_lo_ban is not None:
            v = a.thuoc_lo_ban.strip()
            print(json.dumps(thuoc_lo_ban(json.loads(v) if v.startswith("{") else float(v)), ensure_ascii=False, indent=1))
            return 0
        if a.phi_tinh is not None:
            print(json.dumps(phi_tinh(json.loads(a.phi_tinh)), ensure_ascii=False, indent=1))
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
