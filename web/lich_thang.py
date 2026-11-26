"""Lịch vạn niên dạng lịch tháng: mỗi ngày có dương lịch, âm lịch, can chi, nạp âm, tiết khí, trực, thần hoàng đạo
hay hắc đạo của ngày, giờ hoàng đạo, thần sát trong ngày và ngày kỵ dân gian.

Mô-đun này không tự đặt quy tắc mới, chỉ gom từ các phần đã có của KHK:
- âm lịch, can chi ngày, nguyệt kiến, trực và thần sát trong ngày: CLI Trạch Nhật (engine KHK, Hiệp Kỷ Biện Phương Thư).
  Engine cần một "việc" mới chạy, nhưng các thần sát của ngày không phụ thuộc việc (có ca kiểm), nên gọi với ANY_ACTION
  và bỏ hết phần nghi, kỵ, xếp hạng theo việc;
- can chi năm, tháng (đổi theo tiết, xét lúc 12:00 như engine) và 24 tiết khí: khk-lich (bảng JPL DE440s);
- nạp âm của ngày: bo_sung.nap_am (Tam Mệnh Thông Hội);
- thần hoàng đạo, hắc đạo của NGÀY: cùng 12 thần với giờ hoàng đạo, khởi theo nguyệt kiến (SOURCE bên dưới);
- âm lịch trước 1968: vn_lunar.solar_to_lunar_pre1968 (tính ở UTC+8), có cảnh báo;
- sao trực ngày (nhị thập bát tú) và tuổi xung đủ can chi: SOURCE_TU, SOURCE_XUNG bên dưới.

Không có dữ liệu cá nhân. Không phán ngày tốt xấu cho việc nào: muốn chọn ngày cho một việc thì dùng /api/xem-ngay.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import threading
from datetime import date, datetime, timedelta
from typing import Any, Callable

import han_viet as V
import khk_api as A
import xem_ngay as X

sys.path.insert(0, str(A.SKILLS / "khk-lich" / "scripts"))
sys.path.insert(0, str(A.SKILLS / "khk-bat-tu" / "scripts"))
import bo_sung as BS  # noqa: E402
import khk_lich as K  # noqa: E402

vn_lunar = X.vn_lunar

SCHEMA = "KHK_LICH_THANG_V1"
MIN_YEAR, MAX_YEAR = 1901, 2100  # khoảng engine Trạch Nhật chạy được (bảng tiết khí JPL)
UTC_OFFSET = 7.0
ANY_ACTION = "出行"
TRUC = "建除滿平定執破危成收開閉"
STEMS = "甲乙丙丁戊己庚辛壬癸"
CACHE_MAX = 36

# Nguyên văn quy tắc thần hoàng đạo, hắc đạo (欽定協紀辨方書 卷七 義例五 "黄道黒道", bản Tứ Khố trên Wikisource).
SOURCE = {
    "work": "欽定協紀辨方書", "section": "卷七 義例五 · 黄道黒道",
    "names": "神樞經曰青龍明堂金匱天德玉堂司命皆月内天黄道之神也 … 天刑朱雀白虎天牢元武勾陳者月中黑道也",
    "rule": "其法則寅申青龍起子卯酉起寅辰戌起辰巳亥起午子午起申丑未起戌順行十二辰"
            "月起日則建寅之月子日為青龍丑日為明堂日起時則子日申時起青龍酉時為明堂依次順數",
    "alias": "查天德黄道又名天對明星又名寳光 … 故取名寳光以别於天德云",
}

# Nhị thập bát tú trực ngày: 28 sao luân phiên mỗi ngày một sao, không đứt quãng; thất chính lặp 7 ngày
# (角木 亢金 氐土 房日 心月 尾火 箕水 …), nên ngày Chủ nhật (七政屬日) luôn là Phòng, Hư, Mão hoặc Tinh, đúng câu
# "密日者乃房虚星昴四宿七政屬日". Mốc: 1/1/2000 (ordinal 730120) là sao Vị. Hiệp Kỷ chép phép này để bác bỏ khi chọn
# ngày, nên KHK chỉ ghi sao của ngày để đối chiếu với lịch in, không tính vào việc chọn ngày.
TU = "角亢氐房心尾箕斗牛女虛危室壁奎婁胃昴畢觜參井鬼柳星張翼軫"
TU_VI = ("Giác", "Cang", "Đê", "Phòng", "Tâm", "Vĩ", "Cơ", "Đẩu", "Ngưu", "Nữ", "Hư", "Nguy", "Thất", "Bích",
         "Khuê", "Lâu", "Vị", "Mão", "Tất", "Chủy", "Sâm", "Tỉnh", "Quỷ", "Liễu", "Tinh", "Trương", "Dực", "Chẩn")
CHINH = "木金土日月火水"
CHINH_VI = ("Mộc", "Kim", "Thổ", "Nhật", "Nguyệt", "Hỏa", "Thủy")
SOURCE_TU = {
    "work": "欽定協紀辨方書", "section": "卷三十六 辨譌 · 伏斷日宻日裁衣日",
    "text": "伏斷日宻日裁衣日皆以值宿起算查二十八宿選擇之法來自西域 … 密日者乃房虚星昴四宿七政屬日 … "
            "且西域二十八宿分屬七政其日各有宜忌與中國風俗逈然不同 … 並不可從",
    "use": "chỉ ghi sao trực ngày để đối chiếu lịch in; Hiệp Kỷ không dùng để chọn ngày nên KHK không tính vào "
           "Chọn ngày và không chép nghi kỵ của từng sao",
}

# Tuổi xung (Hiệp Kỷ quyển 33): chi ngày xung chi năm sinh; thêm can ngày khắc can năm sinh là thiên khắc địa xung,
# cùng can là thiên tỷ địa xung; nạp âm ngày khắc nạp âm năm sinh mà chi xung thì sách lập bảng riêng (甲子忌戊午 …).
SOURCE_XUNG = {
    "work": "欽定協紀辨方書", "section": "卷三十三 用事 · 論本命",
    "text": "本命地支切忌四柱地支衝之若又天干尅命干者名天尅地衝最凶 … 今選擇家通忌天尅地衝年月日時如甲子忌庚午之類"
            "並忌天比地衝年月日時如甲子忌甲午之類 … 又忌日納音尅化命納音而地支相衝者 … 具表扵後",
}
STEM_EL = "木木火火土土金金水水"
EL_KHAC = {"木": "土", "火": "金", "土": "水", "金": "木", "水": "火"}
NAP_KHAC = {"Kim": "Mộc", "Mộc": "Thổ", "Thổ": "Thủy", "Thủy": "Hỏa", "Hỏa": "Kim"}
XUNG_KIND_VI = {"天剋地衝": "Thiên khắc địa xung", "天比地衝": "Thiên tỷ địa xung", "納音剋": "Nạp âm khắc"}
YEARS_BACK = 99


def tu_of(d: date) -> dict[str, Any]:
    i = (d.toordinal() + 24) % 28
    c = i % 7
    return {"han": TU[i], "vi": TU_VI[i], "index": i + 1, "chinh": {"han": CHINH[c], "vi": CHINH_VI[c]}}


def xung_ages(day_gz: str, year: int) -> list[dict[str, Any]]:
    """Năm tuổi có chi bị chi ngày xung (năm can chi), kèm loại theo quyển 33 và các năm sinh trong 0–99 tuổi."""
    xb = X.CHI[(X.CHI.index(day_gz[1]) + 6) % 12]
    ds, nap = day_gz[0], BS.nap_am(day_gz)["element"]
    out = []
    for s in STEMS[STEMS.index(ds) % 2::2]:
        gz = s + xb
        kinds = []
        if s == ds:
            kinds.append("天比地衝")
        elif EL_KHAC[STEM_EL[STEMS.index(ds)]] == STEM_EL[STEMS.index(s)]:
            kinds.append("天剋地衝")
        if NAP_KHAC[nap] == BS.nap_am(gz)["element"]:
            kinds.append("納音剋")
        first = year - YEARS_BACK
        y0 = first + (BS.cycle_index(gz) - (first - 4)) % 60
        out.append({"ganzhi": gz, "vi": V.read(gz), "kinds": kinds, "kinds_vi": [XUNG_KIND_VI[k] for k in kinds],
                    "years": list(range(y0, year + 1, 60))})
    return out


_cache: dict[tuple[int, int], dict[str, Any]] = {}
_lock = threading.Lock()


def day_god(month_branch: str, day_branch: str) -> str:
    """Thần của ngày: "月起日", cùng phép với giờ ("日起時"), chỉ đổi chi ngày thành nguyệt kiến."""
    return X.hour_gods(month_branch)[day_branch]


def truc_of(month_branch: str, day_branch: str) -> str:
    """Thập nhị trực: "從月建上起建 … 如正月建寅則寅日起建順行十二辰" (Hiệp Kỷ quyển 4, 建除十二神)."""
    return TRUC[(X.CHI.index(day_branch) - X.CHI.index(month_branch)) % 12]


def _int(payload: dict[str, Any], key: str, lo: int, hi: int) -> int:
    v = payload.get(key)
    if isinstance(v, bool) or not isinstance(v, int) or not lo <= v <= hi:
        raise A.ApiError(422, f"{key.upper()}_INVALID", f"{key} là số nguyên trong khoảng {lo}–{hi}")
    return v


def _terms(year: int) -> list[tuple[datetime, Any]]:
    out = []
    for y in (year - 1, year, year + 1):
        out += [(t.local(UTC_OFFSET).replace(tzinfo=None), t) for t in K.terms_in_year(y)]
    return sorted(out, key=lambda x: x[0])


def _lunar(row: dict[str, Any], d: date) -> tuple[dict[str, Any], bool]:
    if row.get("lunar"):
        return dict(row["lunar"]), False
    ld = vn_lunar.solar_to_lunar_pre1968(d.day, d.month, d.year)
    return {"day": ld.day, "month": ld.month, "is_leap": ld.is_leap, "year": ld.year}, True


def _gz(han: str) -> dict[str, str]:
    return {"han": han, "vi": V.read(han)}


def _build(year: int, month: int, run: Callable[..., dict[str, Any]]) -> dict[str, Any]:
    first = date(year, month, 1)
    last = (date(year + (month == 12), month % 12 + 1, 1)) - timedelta(days=1)
    tn = run("trach-nhat", {"action": ANY_ACTION, "start_date": first.isoformat(), "end_date": last.isoformat(),
                             "people": [], "top_n": 400, "include_rejected_rows": True})
    if not tn.get("ok"):
        err = tn.get("error") or {}
        raise A.ApiError(422, err.get("code", "CLI_ERROR"), f"Trạch Nhật: {err.get('message', 'không tính được')}")
    rows = {r["date"]: r for r in tn["strict_candidates"] + tn["review_required"] + tn.get("rejected_rows", [])}
    terms = _terms(year)
    days, warnings, pre1968 = [], [], False
    for n in range((last - first).days + 1):
        d = first + timedelta(days=n)
        iso = d.isoformat()
        row = rows.get(iso)
        if row is None:
            raise A.ApiError(500, "CALENDAR_INCOMPLETE", f"phần chọn ngày không trả ngày {iso}")
        pil = K.four_pillars(datetime(d.year, d.month, d.day, 12, 0), UTC_OFFSET)["pillars"]
        if pil["day"]["han"] != row["day_ganzhi"]:
            raise A.ApiError(500, "CALENDAR_MISMATCH", f"can chi ngày {iso} lệch giữa lịch tiết khí và phần chọn ngày")
        mb, db = row["solar_month"]["branch"], row["day_ganzhi"][1]
        if pil["month"]["branch"] != mb:
            warnings.append(f"MONTH_BOUNDARY: ngày {iso} là ngày giao tiết: phần chọn ngày lấy tháng {mb}, còn lịch tiết khí lúc 12:00 là tháng "
                            f"{pil['month']['branch']}; trực và thần của ngày tính theo phần chọn ngày")
        lunar, old = _lunar(row, d)
        pre1968 = pre1968 or old
        lgz = STEMS[(lunar["year"] - 4) % 10] + X.year_branch(lunar["year"])
        lunar.update(year_ganzhi=lgz, year_vi=V.read(lgz))
        factors = row.get("active_factors") or []
        truc = next((f[0] for f in factors if len(f) == 2 and f[1] == "日" and f[0] in TRUC), None)
        than = day_god(mb, db)
        nap = BS.nap_am(row["day_ganzhi"])
        start, end = datetime(d.year, d.month, d.day), datetime(d.year, d.month, d.day) + timedelta(days=1)
        today = [(t, x) for t, x in terms if start <= t < end]
        cur = [(t, x) for t, x in terms if t < end][-1]
        nxt = [(t, x) for t, x in terms if t >= end][0]
        xung = X.CHI[(X.CHI.index(db) + 6) % 12]
        # Ngày giao tiết sau 12:00: engine còn tính theo tháng cũ. Lịch in thông dụng tính cả ngày theo tháng mới
        # ("每月交節則疊兩值日"), nên ghi kèm cách tính đó ở "alt" để người xem đối chiếu.
        alt = None
        if today and today[0][1].is_jie:
            nb = K.four_pillars(datetime(d.year, d.month, d.day, 22, 59), UTC_OFFSET)["pillars"]["month"]["branch"]
            if nb != mb:
                at, ag = truc_of(nb, db), day_god(nb, db)
                alt = {"month_branch": nb, "truc": {"han": at, "vi": V.CHAR[at]},
                       "than": {"han": ag, "vi": V.read(ag), "hoang_dao": ag in X.HOANG_DAO_GOOD}}
        days.append({
            "date": iso, "weekday": row["weekday"], "lunar": lunar,
            "ganzhi": {"day": _gz(row["day_ganzhi"]), "month": {"han": pil["month"]["han"], "vi": pil["month"]["vi"]},
                       "year": {"han": pil["year"]["han"], "vi": pil["year"]["vi"]}},
            "nap_am": {"han": nap["han"], "vi": nap["vi"], "element": nap["element"]},
            "month_branch": mb,
            "truc": {"han": truc, "vi": V.CHAR[truc]} if truc else None,
            "than": {"han": than, "vi": V.read(than), "hoang_dao": than in X.HOANG_DAO_GOOD},
            "term": ({"han": today[0][1].name_han, "vi": today[0][1].name_vi, "time": today[0][0].strftime("%H:%M"),
                      "is_jie": today[0][1].is_jie} if today else None),
            "tiet": {"current": {"han": cur[1].name_han, "vi": cur[1].name_vi, "since": cur[0].strftime("%Y-%m-%d")},
                     "next": {"han": nxt[1].name_han, "vi": nxt[1].name_vi, "at": nxt[0].strftime("%Y-%m-%d")}},
            "alt": alt,
            "xung": {"branch": xung, "vi": X.CHI_VI[X.CHI.index(xung)], "ages": xung_ages(row["day_ganzhi"], year)},
            "tu": tu_of(d),
            "folk": X.folk_day(lunar),
            "factors": V.read_all([f for f in factors if not (len(f) == 2 and f[1] == "日"
                                                              and f[0] in TRUC + STEMS + X.CHI)]),
        })
    if pre1968:
        warnings.append("LUNAR_PRE1968_UTC8: âm lịch trước năm 1968 tính theo múi giờ UTC+8, như lịch in ở Việt Nam thời đó; "
                        "chưa so từng ngày với lịch in")
    months = []
    for x in days:
        key = (x["lunar"]["year"], x["lunar"]["month"], x["lunar"]["is_leap"])
        if not months or months[-1]["key"] != key:
            months.append({"key": key, "month": key[1], "is_leap": key[2], "year": key[0],
                           "year_vi": x["lunar"]["year_vi"], "from": x["date"]})
    for m in months:
        del m["key"]
    return {
        "ok": True, "schema": SCHEMA, "year": year, "month": month, "utc_offset": UTC_OFFSET,
        "range": [first.isoformat(), last.isoformat()], "limits": {"min_year": MIN_YEAR, "max_year": MAX_YEAR},
        "days": days, "lunar_months": months,
        "terms": [{"han": x["term"]["han"], "vi": x["term"]["vi"], "date": x["date"], "time": x["term"]["time"],
                   "is_jie": x["term"]["is_jie"]} for x in days if x["term"]],
        "hoang_dao": {b: X.hoang_dao_hours(b) for b in X.CHI},
        "ruleset": {
            "calendar": f"{K.PROFILE_ID}; âm lịch {vn_lunar.PRE1968_PROFILE_ID if pre1968 else vn_lunar.PROFILE_ID}",
            "ganzhi": "can chi năm đổi ở Lập Xuân, tháng đổi ở 12 tiết, xét lúc 12:00 của ngày (như engine Trạch Nhật)",
            "day_factors": f"{tn['ruleset'].get('engine_profile', '')} (trực, thần sát trong ngày)",
            "nap_am": BS.PROFILE_ID,
            "hoang_dao": SOURCE,
            "truc": "欽定協紀辨方書 卷四 建除十二神: 每月交節則疊兩值日其法從月建上起建 … 如正月建寅則寅日起建順行十二辰",
            "jie_day": "ngày giao tiết: nguyệt kiến xét lúc 12:00 (engine); nếu tiết rơi sau 12:00 thì 'alt' ghi trực và "
                       "thần ngày theo tháng mới, như lịch in tính cả ngày giao tiết vào tháng mới",
            "tu": SOURCE_TU,
            "xung": dict(SOURCE_XUNG, years=f"năm sinh theo năm can chi (đổi ở Tết âm lịch hoặc Lập Xuân), "
                                             f"liệt kê các năm từ {year - YEARS_BACK} đến {year}"),
            "folk": "Tam Nương ngày âm 3·7·13·18·22·27; Nguyệt Kỵ ngày âm 5·14·23 (tục dân gian Việt)",
        },
        "boundaries": {"rule_type": "TRADITIONAL_RULE", "predictive_claim": False, "personal_data": False,
                       "folk_rule_type": "FOLK_CUSTOM",
                       "note": "Chỉ an theo sách cho từng ngày, không chọn ngày cho việc nào."},
        "warnings": warnings,
    }


def build(payload: Any, run: Callable[..., dict[str, Any]]) -> dict[str, Any]:
    if not isinstance(payload, dict):
        raise A.ApiError(400, "INPUT_NOT_OBJECT", "thân yêu cầu phải là một JSON object")
    year, month = _int(payload, "year", MIN_YEAR, MAX_YEAR), _int(payload, "month", 1, 12)
    with _lock:
        hit = _cache.get((year, month))
    if hit:
        return hit
    out = _build(year, month, run)
    with _lock:
        if len(_cache) >= CACHE_MAX:
            _cache.pop(next(iter(_cache)))
        _cache[(year, month)] = out
    return out
