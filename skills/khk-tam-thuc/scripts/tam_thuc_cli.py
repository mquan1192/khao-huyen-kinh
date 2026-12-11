#!/usr/bin/env python3
"""KHK Tam Thức CLI: phần Kỳ Môn Độn Giáp, Thái Ất, Thất Chính Tứ Dư mà engine KHK đã chạy được.

    echo '{"system":"qimen","time":"2026-11-22 09:30"}' | python skills/khk-tam-thuc/scripts/tam_thuc_cli.py --input -
    echo '{"system":"taiyi","year":2026}'                | python skills/khk-tam-thuc/scripts/tam_thuc_cli.py --input -
    echo '{"system":"qizheng","time":"2026-11-22 09:30","luoji_profile":"TANG_SONG_MING"}' | python skills/khk-tam-thuc/scripts/tam_thuc_cli.py --input -

Nguyên tắc KHK:
- Chỉ gọi operator engine (QIMEN Run9604/13254/13304, TAIYI Run16654/20054, QIZHENG Run17004), kiểm checksum.
- Phần engine tự đánh dấu chưa sẵn sàng (thiên bàn Kỳ Môn, thiên mục Thái Ất, tọa độ Thất Chính) thì trả
  trạng thái chặn, không tự bù bằng bảng ngoài.
- Không phán cát hung; không ghi bytecode vào artifact/.
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import argparse
import hashlib
import importlib.util
import json
import os
import re
from bisect import bisect_right
from datetime import datetime, timedelta, timezone
from functools import lru_cache
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
sys.path.insert(0, str(REPO / "skills" / "khk-lich" / "scripts"))
import khk_lich as L  # noqa: E402
import khk_taiyi as T  # noqa: E402
import khk_qimen as Q  # noqa: E402
import khk_qimen_ju as J  # noqa: E402
import khk_qizheng as Z  # noqa: E402

SCHEMA = "KHK_TAM_THUC_CLI_V1"
ENGINE_RUN = 42854
DEFAULT_ENGINE = REPO / "artifact" / "ENGINE"
ENGINE_MODULES = {
    "qimen_core": "CURRENT_RUN9604/QIMEN/qimen_core.py",
    "qimen_router": "CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py",
    "qimen_gate": "CURRENT_RUN13304/QIMEN/qimen_boundary_gate_c22.py",
    "taiyi_annual": "CURRENT_RUN16654/TAIYI/annual_palace_c33.py",
    "taiyi_release": "CURRENT_RUN20054/TAIYI/release_closure_v1.py",
    "qizheng_gate": "CURRENT_RUN17004/QIZHENG/ziqi_absolute_gate_c34.py",
}
PALACE_VI = {1: "Khảm 1", 2: "Khôn 2", 3: "Chấn 3", 4: "Tốn 4", 5: "Trung 5", 6: "Càn 6", 7: "Đoài 7", 8: "Cấn 8", 9: "Ly 9"}
PALACE_HAN = {1: "坎", 2: "坤", 3: "震", 4: "巽", 5: "中", 6: "乾", 7: "兌", 8: "艮", 9: "離"}
YUAN_VI = {"UPPER": "Thượng nguyên", "MIDDLE": "Trung nguyên", "LOWER": "Hạ nguyên"}
DUN_VI = {"YANG": "Dương độn", "YIN": "Âm độn"}
ARRANGEMENTS = {"CHAOJIE": "CHAOJIE (超神接氣置閏)", "CHAIBU": "CHAIBU (拆補)"}


class TamThucError(Exception):
    def __init__(self, code: str, message: str, ask_user: list[str] | None = None):
        super().__init__(message)
        self.code, self.message, self.ask_user = code, message, ask_user or []


@lru_cache(maxsize=2)
def load_engine(engine_dir: str | None = None) -> dict[str, Any]:
    ed = Path(engine_dir or os.environ.get("KHK_ENGINE_DIR") or DEFAULT_ENGINE)
    sums = ed / "META" / f"CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256"
    if not sums.is_file():
        raise TamThucError("ENGINE_NOT_FOUND", f"thiếu {sums}")
    expected = {}
    for line in sums.read_text(encoding="utf-8-sig").splitlines():
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?\./(.+)$", line.strip())
        if m:
            expected[m.group(2)] = m.group(1).lower()
    mods = {}
    for key, rel in ENGINE_MODULES.items():
        p = ed / rel
        if rel not in expected or not p.is_file() or hashlib.sha256(p.read_bytes()).hexdigest() != expected[rel]:
            raise TamThucError("BOOT_INTEGRITY_FAIL_ENGINE", f"checksum operator engine không khớp: {rel}")
        spec = importlib.util.spec_from_file_location(f"khk_tamthuc_{key}", p)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)  # type: ignore[union-attr]
        mods[key] = mod
    return mods


# --------------------------------------------------------------------------- Kỳ Môn

def _current_term(utc: datetime) -> L.SolarTerm:
    terms = L.all_terms()
    i = bisect_right([t.utc for t in terms], utc)
    if i == 0:
        raise TamThucError("YEAR_OUT_OF_RANGE", "ngoài bảng tiết khí")
    return terms[i - 1]


def qimen(raw: dict[str, Any], eng: dict[str, Any]) -> dict[str, Any]:
    t = raw.get("time")
    if not t:
        raise TamThucError("TIME_REQUIRED", "cần thời điểm lập cục",
                           ["Anh/chị muốn lập cục Kỳ Môn cho thời điểm nào (ngày giờ dương lịch, giờ đồng hồ)?"])
    try:
        local = datetime.strptime(str(t), "%Y-%m-%d %H:%M")
        fp = L.four_pillars(local, raw.get("utc_offset"), raw.get("late_zi_rule"))
    except L.LichError as exc:
        ask = {"LATE_ZI_RULE_REQUIRED": ["Giờ từ 23:00 tới 23:59: tính sang ngày hôm sau (next_day) hay giữ ngày cũ (same_day)?"],
               "UTC_OFFSET_REQUIRED": ["Ở múi giờ nào (UTC+7, UTC+8…)?"]}.get(exc.code, [])
        raise TamThucError(exc.code, str(exc), ask)
    except ValueError:
        raise TamThucError("TIME_INVALID", "time phải dạng YYYY-MM-DD HH:MM")
    profile = raw.get("profile", "CHAOJIE")
    if profile not in ARRANGEMENTS:
        raise TamThucError("PROFILE_BLOCKED", "profile chỉ nhận CHAOJIE (siêu thần tiếp khí đặt nhuận, 超神接氣置閏) hoặc CHAIBU (sách bổ, 拆補)")
    min_days = raw.get("zhirun_min_days", J.ZHIRUN_MIN_DAYS)
    if isinstance(min_days, bool) or not isinstance(min_days, int) or not (8 <= min_days <= 10):
        raise TamThucError("ZHIRUN_MIN_DAYS_INVALID", "zhirun_min_days phải là số nguyên 8, 9 hoặc 10")
    utc, offset = L.to_utc(local, fp["input"]["utc_offset"])
    term = _current_term(utc)
    # Phù đầu: ngày Giáp hoặc Kỷ gần nhất (kể cả hôm nay) theo trụ ngày đã dùng.
    day_idx = fp["pillars"]["day"]["index60"]
    back = day_idx % 5
    futou_idx = day_idx - back
    futou = L._ganzhi(futou_idx)
    day_civil = (local + timedelta(days=1)).date() if (local.hour == 23 and raw.get("late_zi_rule") == "next_day") else local.date()
    futou_date = day_civil - timedelta(days=back)
    futou_time = datetime(futou_date.year, futou_date.month, futou_date.day, tzinfo=timezone(timedelta(hours=offset)))
    try:
        block = J.block_for(day_civil, L.all_terms(), offset, min_days)
    except ValueError:
        if profile == "CHAOJIE":
            raise TamThucError("YEAR_OUT_OF_RANGE", "ngoài bảng khối siêu tiếp")
        block = None

    def _route(tm):
        x = eng["qimen_router"].route(solar_term_name=tm.name_han, solar_term_time=tm.utc,
                                      futou_time=futou_time.astimezone(timezone.utc), futou_branch=futou["branch"])
        if not eng["qimen_gate"].validate_output(x):
            raise TamThucError("QIMEN_GATE_BLOCKED", f"engine chặn: {x.get('status')}")
        return x

    current_term = term
    by_profile = {"CHAIBU": _route(current_term)}
    if block:
        by_profile["CHAOJIE"] = _route(block["term"])
        if by_profile["CHAOJIE"]["yuan"] != block["yuan"]:
            raise TamThucError("QIMEN_YUAN_MISMATCH", "nguyên theo khối 15 ngày không khớp chi của phù đầu")
    # Ngưỡng đặt nhuận 8, 9, 10 ngày chỉ đáng nhắc khi chúng cho tiết khác nhau ở đúng ngày này.
    threshold_matters = False
    if block and profile == "CHAOJIE":
        for md in (8, 9, 10):
            if md != min_days and J.block_for(day_civil, L.all_terms(), offset, md)["term"].name_han != block["term"].name_han:
                threshold_matters = True
    r = by_profile[profile]
    if profile == "CHAOJIE":
        term, relation = block["term"], block["kind"]
        basis = f"tiết {term.name_vi}, {J.KIND_SHORT_VI[relation]}"
    else:
        relation, basis = r["relation"], f"tiết {term.name_vi}"
    other_key = "CHAIBU" if profile == "CHAOJIE" else "CHAOJIE"
    other = None
    if other_key in by_profile:
        o = by_profile[other_key]
        o_term = current_term if other_key == "CHAIBU" else block["term"]
        other = {"profile": other_key, "arrangement": ARRANGEMENTS[other_key], "dun": o["dun"], "yuan": o["yuan"], "ju": o["ju"],
                 "solar_term": {"han": o_term.name_han, "vi": o_term.name_vi},
                 "summary_vi": f"{DUN_VI[o['dun']]} {o['ju']} cục, {YUAN_VI[o['yuan']]} (tiết {o_term.name_vi})",
                 "same_ju": (o["dun"], o["ju"]) == (r["dun"], r["ju"])}
    core = eng["qimen_core"]
    plate = core.earth_plate(r["dun"], r["ju"])
    try:
        pl = Q.plates(r["dun"], r["ju"], fp["pillars"]["hour"]["index60"], plate, core.STARS, core.DOORS)
    except Q.QimenError as exc:
        raise TamThucError(exc.code, exc.message)
    return {
        "system": "qimen", "profile": r["profile"], "arrangement_profile": profile, "arrangement": ARRANGEMENTS[profile],
        "time": {"local": fp["input"]["local"], "utc_offset": offset, "hour_ganzhi": fp["pillars"]["hour"]["han"],
                 "day_ganzhi": fp["pillars"]["day"]["han"], "month_ganzhi": fp["pillars"]["month"]["han"],
                 "year_ganzhi": fp["pillars"]["year"]["han"]},
        "solar_term": {"han": term.name_han, "vi": term.name_vi, "local": term.to_dict(offset)["local"]},
        "solar_term_current": {"han": current_term.name_han, "vi": current_term.name_vi, "local": current_term.to_dict(offset)["local"]},
        "futou": {"ganzhi": futou["han"], "date": futou_date.isoformat(), "relation": relation},
        "ju_block": ({"start": block["block_start"].isoformat(), "kind": block["kind"], "kind_vi": J.KIND_VI[block["kind"]],
                      "lead_days": block["lead_days"], "zhirun_min_days": min_days} if profile == "CHAOJIE" else None),
        "other_arrangement": other, "zhirun_threshold_matters": threshold_matters,
        "dun": r["dun"], "dun_vi": DUN_VI[r["dun"]], "yuan": r["yuan"], "yuan_vi": YUAN_VI[r["yuan"]], "ju": r["ju"],
        "summary_vi": f"{DUN_VI[r['dun']]} {r['ju']} cục, {YUAN_VI[r['yuan']]} ({basis})",
        "earth_plate": [{"palace": p, "palace_han": PALACE_HAN[p], "palace_vi": PALACE_VI[p], "stem": plate[p]}
                        for p in sorted(plate)],
        "xun": pl["xun"], "xun_yi": pl["xun_yi"],
        "zhifu": pl["zhifu"], "zhishi": pl["zhishi"],
        "palaces": [{**x, "palace_han": PALACE_HAN[x["palace"]], "palace_vi": PALACE_VI[x["palace"]],
                     **({"stars_vi": [Q.STAR_VI[t] for t in x["stars"]], "door_vi": Q.DOOR_VI[x["door"]],
                         "spirit_vi": Q.SPIRIT_VI[x["spirit"]]} if x["palace"] != 5 else {})}
                    for x in pl["palaces"]],
        "three_dun": pl["three_dun"], "star_fuyin": pl["star_fuyin"], "star_fanyin": pl["star_fanyin"],
        "not_computed": {"geju_verdicts": "NOT_IMPLEMENTED",
                         "yinpan_feigong_variants": "NOT_IMPLEMENTED"},
        "warnings": ["QIMEN_ZHUANPAN: thiên bàn, sao, cửa, thần xếp theo phép chuyển bàn (轉盤) của 煙波釣叟歌 và ví dụ trong 遁甲演義; "
                     "cung 5 gửi Khôn 2. Phái 飛盤 hay 陰盤 sẽ ra bàn khác",
                     "SPIRITS_CONVENTION: ba tên 螣蛇 白虎 玄武 (Đằng Xà, Bạch Hổ, Huyền Vũ) lấy theo 欽定協紀辨方書 卷35 và 遁甲演義 卷3; "
                     "sách khác gọi vị thứ năm, thứ sáu là 勾陳 朱雀 (奇門遁甲統宗; 協紀 ghi là 一説)",
                     "PATTERNS_NAMED_ONLY: chỉ gọi tên cách theo 煙波釣叟歌 (can trên can), không nói tốt xấu",
                     ("CHAOJIE_ARRANGEMENT: cục tính theo phép siêu thần, tiếp khí, đặt nhuận (超神接氣置閏) trong 遁甲演義 卷一: cứ 15 ngày dùng trọn "
                      "một tiết khí, tính từ ngày Giáp Tý, Kỷ Mão, Giáp Ngọ hoặc Kỷ Dậu; chỉ lặp lại tiết ở Mang Chủng và Đại Tuyết"
                      if profile == "CHAOJIE" else
                      "CHAIBU_ARRANGEMENT: cục tính theo phép sách bổ (拆補): lấy tiết khí đang hành, còn nguyên thì theo ngày Giáp hoặc Kỷ gần nhất")]
        + ([f"ARRANGEMENT_VARIANT: tính theo phép {'sách bổ (拆補)' if other_key == 'CHAIBU' else 'siêu thần, tiếp khí, đặt nhuận (超神接氣置閏)'} "
            f"thì giờ này là {other['summary_vi']}, khác với cục ở trên"] if other and not other["same_ju"] else [])
        + (["ZHIRUN_THRESHOLD: ngày này nằm trong đoạn mà cách đếm ngày đặt nhuận làm đổi kết quả. KHK đặt nhuận khi Mang Chủng hoặc Đại Tuyết "
            "tới sau ngày mở khối từ 8 ngày, theo ví dụ năm 丙戌 trong 遁甲演義; đếm 9 hoặc 10 ngày thì ra tiết khác"] if threshold_matters else []),
    }


# --------------------------------------------------------------------------- Thái Ất

def _taiyi_view(c: dict) -> dict:
    gv = lambda g: {"han": g, "vi": T.GOD_VI[g]}
    pv = lambda n: {"palace": n, "han": T.PALACE_HAN[n], "vi": T.PALACE_VI[n]}
    return {
        "ju": c["ju"], "dun": c["dun"], "taiyi": pv(c["taiyi_palace"]),
        "wenchang_tianmu": gv(c["tianmu"]), "shiji_kemu": gv(c["shiji"]), "jishen": c["jishen"],
        "host": {"suan": c["host_suan"], "big_general": pv(c["host_generals"]["big"]),
                 "deputy_general": pv(c["host_generals"]["deputy"])},
        "guest": {"suan": c["guest_suan"], "big_general": pv(c["guest_generals"]["big"]),
                  "deputy_general": pv(c["guest_generals"]["deputy"])},
    }


def taiyi(raw: dict[str, Any], eng: dict[str, Any]) -> dict[str, Any]:
    year, acc = raw.get("year"), raw.get("accumulated_years")
    if year is None and acc is None:
        raise TamThucError("YEAR_REQUIRED", "Thái Ất 歲計 cần năm cần xem",
                           ["Anh/chị muốn xem Thái Ất cho năm nào (năm can chi, tính từ Lập Xuân)?"])
    try:
        if year is not None:
            if not isinstance(year, int) or isinstance(year, bool):
                raise TamThucError("YEAR_INVALID", "year phải là số nguyên")
            c = T.year_chart(year)
            source = "JINJING_EPOCH_724"
        else:
            if not isinstance(acc, int) or isinstance(acc, bool) or acc <= 0:
                raise TamThucError("ACCUMULATED_YEARS_INVALID", "accumulated_years phải là số nguyên dương")
            c = T.year_chart(acc - T.EPOCH_ACCUMULATED + T.EPOCH_YEAR)
            source = "USER_DECLARED"
    except T.TaiyiError as exc:
        raise TamThucError(exc.code, exc.message)
    a = eng["taiyi_annual"].annual_taiyi(c["accumulated_years"])
    j = eng["taiyi_annual"].jishen(c["accumulated_years"])
    if a["palace"] != c["taiyi_palace"] or j["branch"] != c["jishen"]:
        raise TamThucError("TAIYI_ENGINE_MISMATCH", "cung Thái Ất / Kế thần lệch với operator engine")
    rel = c["relations"]
    return {
        "system": "taiyi", "method": "SUIJI (歲計)", "profile": c["profile"], "engine_profile": a["profile"],
        "year": c["year"], "year_ganzhi": c["year_ganzhi"], "accumulated_years": c["accumulated_years"],
        "accumulated_source": source,
        "ji": c["ji"], "year_in_palace": c["year_in_palace"], "role": c["role"], "role_vi": T.ROLES_VI[c["role"]],
        "hexin": c["hexin"], "door": {"han": c["door"] + "門", "vi": T.DOOR_VI[c["door"]], "year_in_door": c["year_in_door"]},
        **_taiyi_view(c),
        "relations": rel,
        "summary_vi": (f"Năm {c['year']} ({c['year_ganzhi']}): tích niên {c['accumulated_years']:,}, {c['ju']} cục dương, "
                       f"Thái Ất ở {T.PALACE_VI[c['taiyi_palace']]} năm thứ {c['year_in_palace']} ({T.ROLES_VI[c['role']]}), "
                       f"Văn Xương {T.GOD_VI[c['tianmu']]}, Thủy Kích {T.GOD_VI[c['shiji']]}, "
                       f"chủ toán {c['host_suan']}, khách toán {c['guest_suan']}"),
        "not_computed": {"po_ji_direction": "AMBIGUOUS_IN_SOURCE", "monthly_daily_hourly_ji": "NOT_IMPLEMENTED"},
        "warnings": [
            "TAIYI_EPOCH_JINJING: tích niên (số năm cộng dồn) theo Thái Ất Kim Kính Thức Kinh (太乙金鏡式經) quyển 1: 1.937.281 năm tính tới năm 724 (năm Khai Nguyên thứ 12 đời Đường, Giáp Tý). "
            "Sách khác, như Thái Ất Thống Tông Bảo Giám (太乙統宗寶鑑), dùng gốc khác nên ra cục khác",
            "TAIYI_YEAR_BOUNDARY: năm tính theo can chi Thái Tuế; ngày nằm giữa Đông chí và Lập Xuân thì cần xác nhận thuộc năm nào",
            "GENERALS_RULE: cách tính Tham tướng 參將 (lấy Đại tướng 大將 nhân 3, giữ hàng đơn vị) và cách đổi toán 算 20, 30, 40 thành cung 2, 3, 4 là suy ra từ ví dụ trong sách; sách không viết thành công thức",
            "PO_JI_NOT_COMPUTED: Bách 迫 và Kích 擊 (xét thần đứng liền trước, liền sau) chưa tính, vì sách không nói rõ chiều nào là 'trước' trên vòng 16 thần",
            "TAIYI_SCALE: Thái Ất là phép xem việc lớn theo năm (vận nước); sách không dùng cho việc riêng hằng ngày",
        ],
    }


# --------------------------------------------------------------------------- Thất Chính

def qizheng(raw: dict[str, Any], eng: dict[str, Any]) -> dict[str, Any]:
    t = raw.get("time")
    if not t:
        raise TamThucError("TIME_REQUIRED", "cần thời điểm",
                           ["Anh/chị muốn xem vị trí Thất Chính Tứ Dư lúc nào (ngày giờ dương lịch, giờ đồng hồ)?"])
    # Mặc định TANG_SONG_MING: sách luận Thất Chính (果老星宗, 星平會海…) đều từ Minh trở về trước, dùng quy ước này;
    # quy ước Thanh của 湯若望 là quy ước lịch pháp. Đổi được bằng luoji_profile.
    prof = raw.get("luoji_profile") or Z.DEFAULT_LUOJI_PROFILE
    if prof not in Z.LUOJI_PROFILES:
        raise TamThucError("LUOJI_PROFILE_INVALID", "luoji_profile là TANG_SONG_MING hoặc QING_SHIXIAN")
    try:
        local = datetime.strptime(str(t), "%Y-%m-%d %H:%M")
        offset = raw.get("utc_offset")
        if offset is None:
            if local.year < 1976:
                raise TamThucError("UTC_OFFSET_REQUIRED", "trước 1976 cần khai múi giờ", ["Ở múi giờ nào (UTC+7, UTC+8…)?"])
            offset = 7
        utc = local.replace(tzinfo=timezone(timedelta(hours=float(offset))))
        c = Z.chart(utc, prof)
    except ValueError:
        raise TamThucError("TIME_INVALID", "time phải dạng YYYY-MM-DD HH:MM")
    except Z.QizhengError as exc:
        raise TamThucError(exc.code, exc.message)
    st = eng["qizheng_gate"].current_state()
    return {
        "system": "qizheng", "time": {"local": local.strftime("%Y-%m-%d %H:%M"), "utc_offset": offset,
                                      "utc": utc.astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%MZ")},
        "frame": {"zodiac": "TROPICAL_APPARENT_ECLIPTIC_OF_DATE", "ci_profile": "TROPICAL_XINGJI_FROM_WINTER_SOLSTICE",
                  "cung_sach_profile": "SIDEREAL_SHOUSHI_HUANGDAO_XIUDU_1281_PRECESSED",
                  "mansion_profile": "MING_QING_JUXING_ECLIPTIC_LONGITUDE_OF_DATE", "ephemeris": "JPL_DE440S_DAILY_TABLE",
                  "nodes_apogee": "MEEUS_MEAN"},
        **c,
        "engine_state": st,
        "not_computed": {"ziqi": "BLOCKED_NO_VERIFIED_EPOCH", "ming_gong_houses": "NOT_IN_LOADED_SOURCE",
                         "readings": "NOT_IMPLEMENTED"},
        "warnings": [
            "CUNG_SACH: cung theo sách (cung_sach) tính theo độ của hai mươi tám tú như 張果星宗, 星學大成, 星命總括 chép (số gốc là bảng "
            "Thụ Thời lịch trong 元史 卷五十四), ranh gắn với sao nên nay lệch khoảng 14° so với cách chia đều mười hai thứ từ Đông chí (ci); "
            "sao sát ranh dưới 0,8° (near_boundary) thì các sách chép tròn độ có thể xếp sang cung bên cạnh",
            "QIZHENG_PROFILE_SPECIFIC: đây là một hệ tọa độ cụ thể do KHK chọn (ghi ở mục frame), không phải 'Thất Chính truyền thống' nói chung; "
            "phần luận của Thất Chính thì KHK vẫn chưa mở",
            f"LUOJI_PROFILE: {prof}{' (mặc định)' if not raw.get('luoji_profile') else ''}. 羅睺/計都 (La Hầu, Kế Đô) có hai cách gọi ngược nhau; "
            "KHK mặc định theo cách gọi Tống–Minh vì sách luận Thất Chính dùng cách này; cách gọi đời Thanh (QING_SHIXIAN) đổi chỗ hai tên",
            "ZIQI_BLOCKED: 紫氣 (Tử Khí) chưa tính, vì chưa có điểm gốc kiểm chứng được",
            "MANSION_ORDER: theo sao mốc (距星) thời Minh–Thanh, kinh độ sao mốc của tú Sâm (參宿三) nhỏ hơn của tú Chủy (觜宿二), nên ở ngày này Sâm đứng trước Chủy; KHK xếp theo kinh độ",
            "CI_BOUNDARY: thứ Tinh Kỷ (星紀) bắt đầu ở Đông chí (cách chia 12 cung theo tiết khí, tức kiểu nhiệt đới). Hệ đời Hán đặt Đông chí ở giữa Tinh Kỷ",
            "APOGEE_MODEL: 月孛 (Nguyệt Bột) tính theo điểm Mặt Trăng xa Trái Đất nhất, lấy trung bình theo công thức Meeus; có thể lệch tới khoảng 0,13° so với mô hình khác",
        ],
    }


SYSTEMS = {"qimen": qimen, "taiyi": taiyi, "qizheng": qizheng}


def run(raw: dict[str, Any], engine_dir: str | None = None) -> dict[str, Any]:
    try:
        if not isinstance(raw, dict) or raw.get("system") not in SYSTEMS:
            raise TamThucError("SYSTEM_REQUIRED", "system là qimen, taiyi hoặc qizheng",
                               ["Anh/chị muốn xem Kỳ Môn, Thái Ất hay Thất Chính?"])
        out = SYSTEMS[raw["system"]](raw, load_engine(engine_dir))
        return {"ok": True, "schema": SCHEMA, **out,
                "boundaries": {"rule_type": "TRADITIONAL_RULE", "auto_verdict": False, "predictive_claim": False,
                               "empirical_claim": False}}
    except TamThucError as exc:
        return {"ok": False, "schema": SCHEMA, "error": {"code": exc.code, "message": exc.message}, "ask_user": exc.ask_user}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", required=True)
    ap.add_argument("--output")
    ap.add_argument("--engine-dir")
    a = ap.parse_args(argv)
    try:
        text = sys.stdin.read() if a.input == "-" else Path(a.input).read_text(encoding="utf-8")
        result = run(json.loads(text), a.engine_dir)
    except (OSError, ValueError) as exc:
        result = {"ok": False, "schema": SCHEMA, "error": {"code": "INVALID_INPUT", "message": str(exc)}, "ask_user": []}
    out = json.dumps(result, ensure_ascii=False, indent=2)
    if a.output:
        Path(a.output).parent.mkdir(parents=True, exist_ok=True)
        Path(a.output).write_text(out + "\n", encoding="utf-8")
    else:
        print(out)
    return 0 if result.get("ok") else 2


if __name__ == "__main__":
    sys.exit(main())
