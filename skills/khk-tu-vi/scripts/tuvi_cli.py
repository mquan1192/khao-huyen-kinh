#!/usr/bin/env python3
"""KHK Tử Vi CLI — deterministic natal chart via the sealed Khảo Huyền Kinh engine.

The model must NOT compute a chart by hand. It writes an input JSON, runs this
script, and interprets only what the output contains.

    python skills/khk-tu-vi/scripts/tuvi_cli.py --input in.json --output out.json

Design rules (KHK doctrine):
- Calls the existing Run4304-4554 Ziwei operators; no engine star rule is re-implemented here.
  Minor stars the sealed engine does not have are placed by `sao_phu.py`, each tagged with its
  source tier and the verse it follows.
- Never silently fills a missing fact: missing birth time / sex / late-Zi choice -> error
  with `ask_user` questions.
- Every convention used is reported in `ruleset`; every profile/provenance caveat in
  `warnings`. Output is TRADITIONAL_RULE only: no empirical or predictive claim.
- Never writes bytecode into `artifact/` (sealed by checksums).
"""
from __future__ import annotations

import sys

sys.dont_write_bytecode = True  # artifact/ is checksum-sealed; never touch its __pycache__

import argparse
import hashlib
import json
import os
import re
from datetime import datetime
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import vn_lunar  # noqa: E402
import quanshu_brightness as qb  # noqa: E402
import sao_phu as sp  # noqa: E402

SCHEMA = "KHK_TUVI_CLI_V1"
RELEASE = "V0.26.0-RC1"
ENGINE_RUN = 42854
DEFAULT_ENGINE = HERE.parents[2] / "artifact" / "ENGINE"
ZIWEI_RUNS = (4554, 4504, 4454, 4404, 4354, 4304)
ENGINE_MODULES = (
    "CURRENT_RUN4304/ZIWEI/ziwei_core.py",
    "CURRENT_RUN4354/ZIWEI/ziwei_birth_input.py",
    "CURRENT_RUN4404/ZIWEI/ziwei_natal_core.py",
    "CURRENT_RUN4454/ZIWEI/ziwei_auxiliary.py",
    "CURRENT_RUN4504/ZIWEI/ziwei_dynamic.py",
    "CURRENT_RUN4554/ZIWEI/natal_chart_engine.py",
    "CURRENT_RUN6404/ZIWEI/auxiliary_hardened.py",
)

BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
BRANCH_VI = dict(zip(BRANCHES, ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"]))
STEM_VI = dict(zip("甲乙丙丁戊己庚辛壬癸", ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"]))
PALACE_VI = {
    "命": "Mệnh", "兄弟": "Huynh Đệ", "妻妾": "Phu Thê", "子女": "Tử Tức", "財帛": "Tài Bạch", "疾厄": "Tật Ách",
    "遷移": "Thiên Di", "奴僕": "Nô Bộc", "官祿": "Quan Lộc", "田宅": "Điền Trạch", "福德": "Phúc Đức", "父母": "Phụ Mẫu",
}
STAR_VI = {
    "紫微": "Tử Vi", "天機": "Thiên Cơ", "太陽": "Thái Dương", "武曲": "Vũ Khúc", "天同": "Thiên Đồng", "廉貞": "Liêm Trinh",
    "天府": "Thiên Phủ", "太陰": "Thái Âm", "貪狼": "Tham Lang", "巨門": "Cự Môn", "天相": "Thiên Tướng", "天梁": "Thiên Lương",
    "七殺": "Thất Sát", "破軍": "Phá Quân",
    "文昌": "Văn Xương", "文曲": "Văn Khúc", "左輔": "Tả Phù", "右弼": "Hữu Bật", "天馬": "Thiên Mã", "祿存": "Lộc Tồn",
    "擎羊": "Kình Dương", "陀羅": "Đà La", "地劫": "Địa Kiếp", "天空": "Địa Không (Thiên Không — Toàn Thư)",
    "天刑": "Thiên Hình", "天姚": "Thiên Diêu", "龍池": "Long Trì", "鳳閣": "Phượng Các", "台輔": "Thai Phụ",
    "封誥": "Phong Cáo", "紅鸞": "Hồng Loan", "天喜": "Thiên Hỷ",
    "天魁": "Thiên Khôi", "天鉞": "Thiên Việt", "火星": "Hỏa Tinh", "鈴星": "Linh Tinh",
}
SIHUA_VI = {"化祿": "Hóa Lộc", "化權": "Hóa Quyền", "化科": "Hóa Khoa", "化忌": "Hóa Kỵ"}
CHANGSHENG_VI = {
    "長生": "Tràng Sinh", "沐浴": "Mộc Dục", "冠帶": "Quan Đới", "臨官": "Lâm Quan", "帝旺": "Đế Vượng", "衰": "Suy",
    "病": "Bệnh", "死": "Tử", "墓": "Mộ", "絕": "Tuyệt", "胎": "Thai", "養": "Dưỡng",
}
BUREAU_VI = {2: "Thủy nhị cục", 3: "Mộc tam cục", 4: "Kim tứ cục", 5: "Thổ ngũ cục", 6: "Hỏa lục cục"}
NAYIN_VI = {"金": "Kim", "木": "Mộc", "水": "Thủy", "火": "Hỏa", "土": "Thổ"}
# Dị bản Khôi Việt (bản chép Toàn Thư: 「甲戊庚牛羊，乙己鼠猴乡，六辛逢虎马，壬癸兔蛇藏，丙丁猪狗位」).
KHOI_VIET_VARIANTS = {
    "丙": "bản khác chép Hợi, Dậu (丙丁猪鸡, bài Thiên Ất quý nhân phổ biến; phần mềm iztro), thay cho Hợi, Tuất của bản chép Toàn Thư",
    "丁": "bản khác chép Hợi, Dậu (丙丁猪鸡, bài Thiên Ất quý nhân phổ biến; phần mềm iztro), thay cho Hợi, Tuất của bản chép Toàn Thư",
    "辛": "bản khác xếp ngược lại: Khôi ở Ngọ, Việt ở Dần (phần mềm iztro), thay cho Khôi ở Dần, Việt ở Ngọ khi đọc bài ca theo thứ tự",
    "庚": "bản khác chép Ngọ, Dần (Tân Biên, theo Nhật Nguyệt), thay cho Sửu, Mùi của Toàn Thư",
}
# Dị bản tứ hóa chỉ để ghi chú, không dùng để tính (KHK giữ Toàn Thư làm mặc định).
TU_HOA_VARIANTS = {
    "庚": "bản khác chép: Đồng Khoa, Âm Kỵ (sách Việt, Nhật Nguyệt); Phủ Khoa, Đồng Kỵ (Trung Châu); Đồng Khoa, Tướng Kỵ",
    "壬": "bản khác chép: Tả Phù Khoa thay cho Thiên Phủ Khoa (iztro, Nhật Nguyệt, đa số phần mềm Việt)",
    "辛": "bản khác chép: Thiên Lương Quyền thay cho Thái Dương Quyền (bản điện tử của Tân Biên, chưa so với bản in)",
}
SEX_MAP = {"nam": "M", "male": "M", "m": "M", "nữ": "F", "nu": "F", "female": "F", "f": "F"}


class InputError(Exception):
    def __init__(self, code: str, message: str, ask_user: list[str] | None = None):
        super().__init__(message)
        self.code, self.message, self.ask_user = code, message, ask_user or []


# --------------------------------------------------------------------------- engine

def _sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def load_engine(engine_dir: Path) -> dict[str, Any]:
    """Verify the imported operator files against the Run42854 checksum file, then import."""
    sums_file = engine_dir / "META" / f"CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256"
    if not sums_file.is_file():
        raise InputError("ENGINE_NOT_FOUND", f"missing {sums_file}; set KHK_ENGINE_DIR to artifact/ENGINE")
    expected = {}
    for line in sums_file.read_text(encoding="utf-8-sig").splitlines():
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?\./(.+)$", line.strip())
        if m:
            expected[m.group(2)] = m.group(1).lower()
    for rel in ENGINE_MODULES:
        p = engine_dir / rel
        if rel not in expected or not p.is_file() or _sha256(p) != expected[rel]:
            raise InputError("BOOT_INTEGRITY_FAIL_ENGINE", f"engine operator checksum mismatch: {rel}")
    for run in reversed(ZIWEI_RUNS):
        path = str(engine_dir / f"CURRENT_RUN{run}" / "ZIWEI")
        if path not in sys.path:
            sys.path.insert(0, path)
    import natal_chart_engine as nce  # noqa: E402
    import ziwei_birth_input as zbi  # noqa: E402
    import ziwei_core as zc  # noqa: E402
    import ziwei_dynamic as zd  # noqa: E402
    import ziwei_auxiliary as za  # noqa: E402
    import importlib.util
    spec = importlib.util.spec_from_file_location("khk_ziwei_aux_hardened",
                                                  engine_dir / "CURRENT_RUN6404/ZIWEI/auxiliary_hardened.py")
    aux_h = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(aux_h)  # type: ignore[union-attr]
    return {"nce": nce, "zbi": zbi, "zc": zc, "zd": zd, "za": za, "aux_h": aux_h, "verified_modules": list(ENGINE_MODULES)}


# --------------------------------------------------------------------------- lưu ý của engine

# Engine niêm phong (artifact/ENGINE) ghi lưu ý bằng tiếng Anh. Ở đây chỉ đổi lời sang tiếng Việt và gắn mã,
# không thêm bớt ý. Câu nào engine sinh ra mà chưa có trong bảng thì giữ nguyên văn, gắn mã ENGINE_NOTE.
ENGINE_NOTE_VI = {
    "rule reproduced from digital transcription; physical scan not yet collated":
        "MENH_THAN_BAN_CHEP: cách đặt ô Mệnh và ô Thân lấy theo bản chép điện tử của Toàn Thư, chưa so với bản in",
    "palace direction follows transcription phrase 男女俱從逆轉":
        "CUNG_NGHICH: 12 ô xếp theo chiều nghịch (ngược kim đồng hồ), theo câu 「男女俱從逆轉」 trong bản chép",
    "Nayin table reproduced from transmitted Quanshu transcription":
        "NAP_AM_BAN_CHEP: bảng nạp âm dùng để tìm Cục lấy theo bản chép Toàn Thư đang lưu truyền",
    "digital-transcription reconstruction; physical scan not yet collated":
        "TU_VI_DUNG_LAI: bảng đặt sao Tử Vi theo ngày sinh được dựng lại từ bản chép điện tử, chưa so với bản in",
    "木三局 table contains a known raw-transcription defect; executable row uses cross-checked reconstruction":
        "MOC_TAM_CUC_SUA: bảng Mộc tam cục trong bản chép có chỗ chép sai; hàng dùng để tính đã được dựng lại và so chéo",
    "relative offsets reproduce the Quanshu 安南北斗諸星訣 digital transcription":
        "CHINH_TINH_BAN_CHEP: các sao chính cách nhau mấy ô là theo bài 「安南北斗諸星訣」 trong bản chép Toàn Thư",
    "Quanshu digital transcription: 寅/申 share palace; remaining placements mirror in paired palaces":
        "THIEN_PHU_DOI_XUNG: theo bản chép Toàn Thư, Tử Vi và Thiên Phủ ở chung một ô khi ở Dần hoặc Thân; ở các ô khác, hai sao đối xứng nhau từng cặp",
    "digital transcription; physical scan not yet collated":
        "PHU_TINH_BAN_CHEP: sao phụ và tứ hóa đặt theo bản chép điện tử, chưa so với bản in",
    "digital transcription; not physical-scan verified":
        "PHU_TINH_BAN_CHEP: sao phụ và tứ hóa đặt theo bản chép điện tử, chưa so với bản in",
    "庚 row is witness-conflicted: 日武陰同 / 日武同陰 / 日武同相":
        "TU_HOA_CANH: tứ hóa của năm Canh mỗi bản chép một khác (日武陰同, 日武同陰, 日武同相)",
    "庚 row is witness-conflicted; this profile explicitly selects 日武陰同":
        "TU_HOA_CANH: tứ hóa của năm Canh mỗi bản chép một khác; KHK chọn 日武陰同 (Thái Dương, Vũ Khúc, Thái Âm, Thiên Đồng)",
    "壬 row has a Quanji comparison lead conflict; this profile explicitly selects 梁紫府武":
        "TU_HOA_NHAM: tứ hóa của năm Nhâm khác với bản Toàn Tập; KHK chọn 梁紫府武 (Thiên Lương, Tử Vi, Thiên Phủ, Vũ Khúc)",
    "primary verse gives paired locations; star-to-branch order is not promoted here":
        "KHOI_VIET_CAP_CUNG: câu sách gốc chỉ cho biết hai ô có Khôi, Việt, chưa nói sao nào ở ô nào",
    "ordered mapping comes from a secondary practitioner explanation, not scan-collated primary text":
        "KHOI_VIET_THU_CAP: sao nào ở ô nào trong cặp Khôi, Việt là theo lời giải của người đời sau, không phải nguyên văn đã so với bản in",
    "primary transcription gives two starts but does not by itself formalize birth-hour advancement":
        "HOA_LINH_CUNG_KHOI: bản chép gốc chỉ cho hai ô bắt đầu của Hỏa, Linh, không nói cách đếm theo giờ sinh",
    "hour advancement is a modern/secondary interpretive profile":
        "HOA_LINH_THU_CAP: cách đếm Hỏa, Linh theo giờ sinh là cách hiểu của người đời sau",
    "source transcription specifies direction/adjacent palace; age-span convention is not silently inferred":
        "DAI_HAN_CHIEU: bản chép chỉ nói đại hạn đi theo chiều nào, sang ô kề nào; KHK không tự suy thêm mỗi hạn gồm những tuổi nào",
    "bureau-number start age is a common later operational profile; not asserted here as scan-collated Quanshu wording":
        "DAI_HAN_KHOI_TUOI: lấy số Cục làm tuổi bắt đầu đại hạn là cách người đời sau thường dùng; KHK không khẳng định đó là nguyên văn Toàn Thư",
    "age-1 stepping is an explicit computational indexing profile layered on the source start/direction rule":
        "TIEU_HAN_DEM: tiểu hạn mỗi tuổi đi một ô là cách đếm khi tính; ô bắt đầu và chiều đi thì theo sách",
    "age-indexed 大限/小限 use explicitly named operational profiles":
        "HAN_THEO_TUOI: đại hạn, tiểu hạn (大限, 小限) tính theo tuổi bằng cách tính thông dụng, có nêu tên rõ; không phải nguyên văn sách",
    "流月/流日/流時 intentionally unresolved pending witness/profile collation":
        "LUU_NGUYET_CHUA_AN: vận tháng, vận ngày, vận giờ (lưu nguyệt, lưu nhật, lưu thời: 流月, 流日, 流時) chưa tính, còn chờ so thêm các bản sách",
    "leap-month handling not established for these month-dependent auxiliary operators":
        "THANG_NHUAN_PHU_TINH: sinh tháng nhuận: chưa có quy tắc cho các sao phụ đặt theo tháng, nên KHK chưa đặt",
    "leap month: month-dependent auxiliary stars left unresolved; 身命 following-month rule is not generalized":
        "THANG_NHUAN_PHU_TINH: sinh tháng nhuận: các sao phụ đặt theo tháng chưa đặt; quy tắc tính Mệnh, Thân theo tháng sau không tự áp sang các sao này",
    "calendar state is not RESOLVED; natal computation must remain blocked/preliminary":
        "LICH_CHUA_CHOT: chưa xác định chắc ngày âm lịch, nên lá số mới là bản sơ bộ",
    "Ziwei day-boundary profile unresolved; do not silently import BaZi convention":
        "RANH_NGAY_TU_VI: Tử Vi chưa định ngày mới bắt đầu từ lúc nào trong giờ Tý; KHK không tự lấy quy ước của Bát Tự",
    "birth-time uncertainty requires sensitivity analysis across affected double-hours":
        "GIO_SINH_CHUA_CHAC: giờ sinh chưa chắc, cần xem cả các giờ kề bên",
}
_CODED = re.compile(r"^[A-Z][A-Z0-9_]{2,}: ")


def note_vi(w: str) -> str:
    """Lưu ý của engine sang tiếng Việt; lưu ý KHK tự viết (đã có mã ở đầu) giữ nguyên."""
    if _CODED.match(w):
        return w
    return ENGINE_NOTE_VI.get(w) or f"ENGINE_NOTE: {w}"


# --------------------------------------------------------------------------- input

def _parse_datetime(raw: str) -> tuple[int, int, int, int, int]:
    m = re.match(r"^\s*(\d{4})-(\d{1,2})-(\d{1,2})[ T](\d{1,2}):(\d{2})\s*$", str(raw or ""))
    if not m:
        raise InputError(
            "INVALID_BIRTH_TIME",
            "birth_time phải có dạng 'YYYY-MM-DD HH:MM' (giờ địa phương nơi sinh)",
            ["Anh/chị sinh ngày nào (ghi rõ dương lịch hay âm lịch), lúc mấy giờ mấy phút?"],
        )
    y, mo, d, h, mi = map(int, m.groups())
    if not (0 <= h <= 23 and 0 <= mi <= 59):
        raise InputError("INVALID_BIRTH_TIME", "giờ phải từ 0 đến 23, phút từ 0 đến 59")
    return y, mo, d, h, mi


# KA-01: cùng khoảng múi giờ Bát Tự nhận (khk_lich.to_utc: -12…14); ngoài khoảng này engine ném ValueError (500).
UTC_OFFSET_MIN, UTC_OFFSET_MAX = -12.0, 14.0


def _utc_offset(raw: Any) -> float:
    try:
        off = float(7 if raw is None else raw)
    except (TypeError, ValueError):
        off = float("nan")
    if isinstance(raw, bool) or not UTC_OFFSET_MIN <= off <= UTC_OFFSET_MAX:  # nan cũng rơi vào đây
        raise InputError(
            "UTC_OFFSET_INVALID",
            f"múi giờ (utc_offset) phải là số từ {UTC_OFFSET_MIN:g} đến +{UTC_OFFSET_MAX:g}, ví dụ 7 cho giờ Việt Nam",
            ["Lúc sinh, nơi sinh dùng múi giờ UTC+ mấy? (Việt Nam hiện nay là 7)"],
        )
    return off


def normalize(raw: dict[str, Any]) -> dict[str, Any]:
    if not isinstance(raw, dict):
        raise InputError("INVALID_INPUT", "đầu vào phải là một đối tượng JSON")
    if not raw.get("birth_time"):
        raise InputError(
            "MISSING_BIRTH_TIME", "thiếu ngày giờ sinh (birth_time); không tự điền thay",
            ["Ngày giờ sinh (dương lịch hoặc âm lịch) là gì? Nếu không nhớ chính xác giờ, cho em khoảng giờ."],
        )
    sex_raw = str(raw.get("gender", "")).strip().lower()
    if sex_raw not in SEX_MAP:
        raise InputError("MISSING_GENDER", "thiếu giới tính (gender: nam/nữ); giới tính định chiều đại hạn",
                         ["Giới tính khi sinh là nam hay nữ? (ảnh hưởng chiều đại hạn)"])
    cal = str(raw.get("calendar_type", "")).strip().lower()
    if cal not in {"solar", "lunar"}:
        raise InputError("MISSING_CALENDAR_TYPE", "calendar_type phải là 'solar' (dương lịch) hoặc 'lunar' (âm lịch)",
                         ["Ngày sinh anh/chị đưa là dương lịch hay âm lịch?"])
    y, mo, d, h, mi = _parse_datetime(raw["birth_time"])
    is_leap = bool(raw.get("is_leap_month", False))
    if cal == "solar" and is_leap:
        raise InputError("INVALID_INPUT", "is_leap_month (tháng nhuận) chỉ dùng khi nhập ngày âm lịch")
    if cal == "solar":
        # KA-01: ngày dương phải có thật (30/02 trước đây lọt vào engine và trả 500).
        try:
            datetime(y, mo, d)
        except ValueError:
            raise InputError(
                "INVALID_BIRTH_TIME",
                f"ngày dương lịch {d:02d}/{mo:02d}/{y:04d} không có trong lịch",
                ["Anh/chị kiểm lại ngày sinh dương lịch giúp em (tháng 2 chỉ có 28 hoặc 29 ngày; "
                 "tháng 4, 6, 9, 11 có 30 ngày)."],
            )

    late_zi = raw.get("late_zi_rule")
    if h == 23 and late_zi not in {"next_day", "same_day"}:
        raise InputError(
            "LATE_ZI_RULE_REQUIRED",
            "sinh từ 23:00 tới 23:59: sách Tử Vi chưa nói rõ ngày mới bắt đầu lúc nào, nên cần chọn tính sang hôm sau (next_day) hoặc giữ ngày cũ (same_day)",
            ["Sinh sau 23 giờ: anh/chị muốn tính sang ngày hôm sau (phổ biến) hay vẫn giữ ngày cũ? "
             "Nếu đã quen dùng một phần mềm/thầy nào thì theo cách đó."],
        )
    utc_offset = _utc_offset(raw.get("utc_offset"))
    query_year = raw.get("query_year")
    if query_year is not None:
        try:
            query_year = int(query_year)
        except (TypeError, ValueError):
            raise InputError("INVALID_INPUT", "query_year (năm xem) phải là số nguyên, tính theo năm âm lịch")
    return {
        "calendar_type": cal, "y": y, "mo": mo, "d": d, "h": h, "mi": mi, "is_leap_month": is_leap,
        "sex": SEX_MAP[sex_raw], "late_zi_rule": late_zi if h == 23 else None,
        "utc_offset": utc_offset, "query_year": query_year,
        "birth_time_uncertainty_minutes": int(raw.get("birth_time_uncertainty_minutes", 0) or 0),
        "secondary_aux_profiles": _secondary_flag(raw.get("secondary_aux_profiles", False)),
        "vn_stars": _secondary_flag(raw.get("vn_stars", False), "vn_stars"),
    }


def _secondary_flag(v: Any, name: str = "secondary_aux_profiles") -> bool:
    if not isinstance(v, bool):
        raise InputError("INVALID_INPUT", f"{name} phải là true hoặc false")
    return v


def resolve_calendar(n: dict[str, Any]) -> dict[str, Any]:
    """Return solar date (after late-Zi rule) and resolved lunar date."""
    out_of_range = not vn_lunar.MIN_YEAR <= n["y"] <= vn_lunar.MAX_YEAR
    if n["calendar_type"] == "lunar" and out_of_range:
        # User-supplied lunar state outside the computable range: transport it as-is, never convert.
        if n["late_zi_rule"] == "next_day":
            raise InputError(
                "CALENDAR_HISTORICAL_BLOCKED",
                "sinh sau 23 giờ tính sang hôm sau cần cộng ngày, mà năm này nằm ngoài phạm vi lịch đã kiểm chứng",
                ["Ngoài phạm vi lịch kiểm chứng em không tự cộng ngày được. Anh/chị cho em ngày âm lịch "
                 "đã tính sẵn sau khi sang ngày (hoặc chọn giữ ngày cũ)?"],
            )
        if not 1 <= n["mo"] <= 12 or not 1 <= n["d"] <= 30:
            raise InputError("INVALID_LUNAR_DATE", "tháng âm lịch phải từ 1 đến 12, ngày từ 1 đến 30")
        return {"solar": None, "lunar": vn_lunar.LunarDate(n["y"], n["mo"], n["d"], n["is_leap_month"]),
                "late_zi_applied": False, "unverified_lunar": True}
    try:
        if n["calendar_type"] == "solar":
            sd, sm, sy = n["d"], n["mo"], n["y"]
        else:
            sd, sm, sy = vn_lunar.lunar_to_solar(n["d"], n["mo"], n["y"], n["is_leap_month"])
        late_zi_applied = n["late_zi_rule"] == "next_day"
        if late_zi_applied:
            sd, sm, sy = vn_lunar.add_days(sd, sm, sy, 1)
        lunar = vn_lunar.solar_to_lunar(sd, sm, sy)
    except vn_lunar.CalendarRangeError as exc:
        raise InputError(
            "CALENDAR_HISTORICAL_BLOCKED", str(exc),
            ["Năm sinh nằm ngoài phạm vi lịch đã kiểm chứng. Anh/chị có lá số hoặc ngày âm lịch "
             "đã được xác nhận từ nguồn khác không?"],
        )
    except ValueError as exc:
        raise InputError("INVALID_LUNAR_DATE", str(exc),
                         ["Ngày âm lịch này không tồn tại (hoặc năm đó không có tháng nhuận đó). Anh/chị kiểm tra lại giúp em?"])
    return {"solar": (sy, sm, sd), "lunar": lunar, "late_zi_applied": late_zi_applied, "unverified_lunar": False}


# --------------------------------------------------------------------------- chart

def _star(name: str, sihua_by_star: dict[str, str], branch: str, profile: str | None = None) -> dict[str, Any]:
    out: dict[str, Any] = {"han": name, "vi": STAR_VI.get(name, name)}
    if name in sihua_by_star:
        out["sihua"] = SIHUA_VI[sihua_by_star[name]]
    b = qb.brightness(name, branch)
    if b:
        out["brightness"] = {"han": b["han"], "vi": b["vi"], "rank": b["rank"]}
    if profile:
        out["profile"] = profile
    return out


# Lưu niên tứ hóa: Toàn Thư không có bài riêng, nhưng an lưu Lộc, lưu Dương, lưu Đà bằng chính bảng sinh niên theo
# can năm xem ("假如己丑流年流禄在午、流羊在未、流陀在巳", quyển 2) và nói tới "流年昌曲", "流年禄". KHK làm theo
# cách thông dụng (cùng iztro): lấy bảng tứ hóa sinh niên của KHK (Toàn Thư quyển 2) áp cho can năm xem.
LUU_NIEN_SIHUA_BASIS = {
    "rule_type": "COMMON_PRACTICE_BY_ANALOGY",
    "table": "bảng tứ hóa sinh niên của KHK (紫微斗數全書 quyển 2), áp cho can năm xem",
    "source": "紫微斗數全書 卷二 安流禄流羊流陀诀: 假如己丑流年流禄在午、流羊在未、流陀在巳 (an sao lưu theo can năm xem)",
    "note": "Toàn Thư không có bài an lưu niên tứ hóa riêng; đây là cách thông dụng của các phái về sau",
}


def _luu_nien_sihua(za: Any, q_stem: str, palaces: list[dict[str, Any]]) -> dict[str, Any]:
    where = {s["han"]: p for p in palaces for s in p["main_stars"] + p["aux_stars"]}
    items = []
    for kind, star in za.sihua(q_stem).value.items():
        p = where.get(star)
        items.append({"type": SIHUA_VI[kind], "star_han": star, "star_vi": STAR_VI.get(star, star),
                      "branch": p["branch"] if p else None, "palace_vi": p["name_vi"] if p else None})
    return {"stem": q_stem, "stem_vi": STEM_VI[q_stem], "items": items, "basis": LUU_NIEN_SIHUA_BASIS}


LUU_NIEN_SAO_VI = {"tang_mon": "Tang Môn", "dieu_khach": "Điếu Khách", "bach_ho": "Bạch Hổ", "quan_phu": "Quan Phù",
                   "thien_duc": "Thiên Đức", "nguyet_duc": "Nguyệt Đức"}


def _luu_nien_sao(q_branch: str, palace_by_branch: dict[str, str]) -> dict[str, Any]:
    ln = sp.luu_nien(q_branch)
    out: dict[str, Any] = {k: {"vi": vi, "branch": ln[k], "branch_vi": BRANCH_VI[ln[k]], "palace_vi": palace_by_branch[ln[k]]}
                           for k, vi in LUU_NIEN_SAO_VI.items()}
    out["tier"], out["note"] = ln["tier"], ln["nguyet_duc_note"]
    return out


def build(raw: dict[str, Any], engine_dir: Path) -> dict[str, Any]:
    n = normalize(raw)
    eng = load_engine(engine_dir)
    zbi, nce, zc, zd = eng["zbi"], eng["nce"], eng["zc"], eng["zd"]
    cal = resolve_calendar(n)
    lunar = cal["lunar"]
    unverified = cal["unverified_lunar"]
    sy, sm, sd = cal["solar"] or (n["y"], n["mo"], n["d"])
    hour_branch = BRANCHES[((n["h"] + 1) // 2) % 12]

    sign = "+" if n["utc_offset"] >= 0 else "-"
    off_h, off_m = divmod(int(round(abs(n["utc_offset"]) * 60)), 60)
    civil = f"{n['y']:04d}-{n['mo']:02d}-{n['d']:02d}T{n['h']:02d}:{n['mi']:02d}:00{sign}{off_h:02d}:{off_m:02d}"
    if n["calendar_type"] == "lunar" and not unverified:
        civil = f"{sy:04d}-{sm:02d}-{sd:02d}T{n['h']:02d}:{n['mi']:02d}:00{sign}{off_h:02d}:{off_m:02d}"

    birth = zbi.ZiweiBirthInput(
        civil_datetime=civil,
        timezone_name=f"UTC{sign}{off_h:02d}:{off_m:02d}",
        calendar_resolution=zbi.CalendarResolution(
            "RESOLVED", vn_lunar.PROFILE_ID, "VN",
            "computed: modern VN lunisolar calendar UTC+7 (1968-2100)" if n["calendar_type"] == "solar"
            else "user-supplied lunar date, NOT cross-checked (outside verified calendar range)" if unverified
            else "user-supplied lunar date, cross-checked against VN UTC+7 calendar",
        ),
        lunar_state=zbi.LunarState(lunar.year_stem, lunar.year_branch, lunar.month, lunar.day,
                                   lunar.is_leap, "QUANSHU_FOLLOWING_MONTH"),
        hour_state=zbi.HourState(hour_branch, "DOUBLE_HOUR_ZI_23_00", True),
        sex_profile_input=n["sex"],
        day_boundary_profile_id=("LATE_ZI_NEXT_DAY" if n["late_zi_rule"] == "next_day"
                                 else "LATE_ZI_SAME_DAY" if n["late_zi_rule"] == "same_day"
                                 else "NOT_APPLICABLE_NOT_23H"),
        uncertainty_minutes=n["birth_time_uncertainty_minutes"],
    )
    natal = nce.build_natal_chart(birth)
    s = natal.value
    warnings = list(natal.warnings)

    ming = s["命身"]["命"]
    shen = s["命身"]["身"]
    bureau = s["五行局"]["bureau"]
    aux = s["輔曜神煞四化"]["resolved"]
    sihua = aux.get("四化", {})
    sihua_by_star = {star: kind for kind, star in sihua.items()}
    changsheng = aux.get("長生十二神", {})
    cs_by_branch = {b: stage for stage, b in changsheng.items()}
    aux_by_branch: dict[str, list[str]] = {b: [] for b in BRANCHES}
    for name, b in aux.items():
        if isinstance(b, str) and b in aux_by_branch:
            aux_by_branch[b].append(name)

    # Khôi Việt, Hỏa Linh: engine Run6404 chỉ có cặp cung theo nguyên văn Toàn Thư (chưa định sao nào ở đâu).
    aux_h = eng["aux_h"]
    kui = aux_h.tiankui_tianyue_pair(lunar.year_stem)
    huo = aux_h.huoling_start_pair(lunar.year_branch)
    pair_info = {
        "khoi_viet": {"unordered_pair": list(kui.value["unordered_pair"]), "profile": kui.profile_id,
                      "status": kui.status, "placed": False},
        "hoa_linh": {"unordered_start_pair": list(huo.value["unordered_start_pair"]), "profile": huo.profile_id,
                     "status": huo.status, "placed": False},
    }
    warnings.extend(kui.warnings + huo.warnings)
    secondary_profile_by_star: dict[str, str] = {}
    if n["secondary_aux_profiles"]:
        ko = aux_h.tiankui_tianyue_ordered(lunar.year_stem, allow_secondary=True)
        ho = aux_h.huoling_hour_advanced(lunar.year_branch, hour_branch, allow_secondary=True)
        for res, key in ((ko, "khoi_viet"), (ho, "hoa_linh")):
            for star, b in res.value.items():
                aux_by_branch[b].append(star)
                secondary_profile_by_star[star] = res.profile_id
            pair_info[key].update({"placed": True, "placed_profile": res.profile_id, "placed_status": res.status,
                                   "positions": dict(res.value)})
            warnings.extend(res.warnings)
        warnings.append("SECONDARY_AUX_PROFILE_ENABLED: Khôi, Việt, Hỏa, Linh được đặt theo cách của người đời sau "
                        "(tùy chọn đang bật); đây không phải nguyên văn Toàn Thư")

    # Tạp diệu, vòng Bác Sĩ, Tuần Triệt, Mệnh chủ, Thân chủ: ngoài engine, có nhãn nguồn từng sao.
    minor = sp.place(year_stem=lunar.year_stem, year_branch=lunar.year_branch, lunar_day=lunar.day,
                     is_leap=lunar.is_leap, sex=n["sex"], ming=ming, palace_branch=dict(s["十二宮"]), aux=aux,
                     vn=n["vn_stars"], lunar_month=lunar.month, hour_branch=hour_branch, shen=shen)
    minor_by_branch: dict[str, list[dict[str, Any]]] = {b: [] for b in BRANCHES}
    for st in minor["stars"]:
        minor_by_branch[st["branch"]].append({k: st[k] for k in ("id", "han", "vi", "group", "tier", "note") if k in st})
    if n["vn_stars"]:
        warnings.append("VN_STARS_ENABLED: các sao có dấu ᵛ đặt theo sách Việt (Tân Biên); Toàn Thư không có "
                        "bài đặt các sao này. Khi luận, tách riêng sao theo từng sách")
    if minor["unresolved"]:
        warnings.append("MINOR_STARS_UNRESOLVED: chưa đặt được các sao sau. " + "; ".join(f"{u['vi']}: {u['reason']}" for u in minor["unresolved"]))

    decadal = zd.common_bureau_decadal_limits(ming, bureau=bureau, sex=n["sex"], year_stem=lunar.year_stem)
    warnings.extend(decadal.warnings)
    dai_han_by_branch = {span["palace"]: span for span in decadal.value}

    palaces = []
    for name_han, b in s["十二宮"].items():
        gz = zc.palace_ganzhi(lunar.year_stem, b)
        span = dai_han_by_branch.get(b)
        palaces.append({
            "name_vi": PALACE_VI[name_han], "name_han": name_han,
            "branch": b, "branch_vi": BRANCH_VI[b],
            "can_chi": gz, "can_chi_vi": f"{STEM_VI[gz[0]]} {BRANCH_VI[gz[1]]}",
            "is_than": b == shen,
            "main_stars": [_star(x, sihua_by_star, b) for x in s["十四主星"]["by_palace"][b]],
            "aux_stars": [_star(x, sihua_by_star, b, secondary_profile_by_star.get(x)) for x in aux_by_branch[b]],
            "minor_stars": minor_by_branch[b],
            "tuan": b in minor["tuan"], "triet": b in minor["triet"],
            "trang_sinh": CHANGSHENG_VI.get(cs_by_branch.get(b, ""), None),
            "dai_han": {"age_start": span["age_start"], "age_end": span["age_end"]} if span else None,
        })

    # Tam phương tứ chính: đối cung (±6) và hai cung tam hợp (±4), computed so the model never derives it.
    name_by_branch = {p["branch"]: p["name_vi"] for p in palaces}
    for p in palaces:
        i = BRANCHES.index(p["branch"])
        p["tam_phuong_tu_chinh"] = {
            "doi_cung": name_by_branch[BRANCHES[(i + 6) % 12]],
            "tam_hop": [name_by_branch[BRANCHES[(i + 4) % 12]], name_by_branch[BRANCHES[(i - 4) % 12]]],
        }

    chart = {
        "menh": {"branch": ming, "branch_vi": BRANCH_VI[ming]},
        "than": {"branch": shen, "branch_vi": BRANCH_VI[shen],
                 "palace_vi": next(p["name_vi"] for p in palaces if p["branch"] == shen)},
        "cuc": {"bureau": bureau, "name_vi": BUREAU_VI[bureau],
                "nayin_vi": NAYIN_VI[s["五行局"]["nayin_element"]], "menh_can_chi": s["五行局"]["palace_ganzhi"]},
        "menh_chu": minor["menh_chu"], "than_chu": minor["than_chu"],
        "tuan_triet": {"tuan": minor["tuan"], "tuan_vi": [BRANCH_VI[b] for b in minor["tuan"]],
                       "triet": minor["triet"], "triet_vi": [BRANCH_VI[b] for b in minor["triet"]]},
        "year_sihua": [{"type": SIHUA_VI[k], "star_han": v, "star_vi": STAR_VI.get(v, v)} for k, v in sihua.items()],
        "palaces": palaces,
        "aux_status": s["輔曜神煞四化"]["status"],
        "khoi_viet_hoa_linh": pair_info,
        "brightness_profile": {"profile": qb.PROFILE_ID, **qb.SOURCE,
                               "scale": "7 bậc: Miếu, Vượng, Đắc địa, Lợi ích, Bình hòa, Bất đắc địa, Hãm"},
        "aux_unresolved": s["輔曜神煞四化"].get("unresolved", []),
        "minor_star_profile": {"profile": sp.PROFILE_ID, "vn_stars": n["vn_stars"],
                               "tiers": {k: v for k, v in sp.SOURCES.items() if k == "TOAN_THU" or n["vn_stars"]},
                               "verses": sp.VERSES,
                               "unresolved": minor["unresolved"]},
    }

    # Self-check: structural invariants only (no reinterpretation of the engine).
    stars = s["十四主星"]["stars"]
    zi_i, tf_i = BRANCHES.index(s["十四主星"]["ziwei_branch"]), BRANCHES.index(s["十四主星"]["tianfu_branch"])
    self_check = {
        "fourteen_main_stars": len(stars) == 14,
        "twelve_distinct_palaces": len(set(s["十二宮"].values())) == 12,
        "ziwei_tianfu_mirror_axis_yin_shen": (zi_i + tf_i) % 12 == 4,
        "menh_is_first_palace": s["十二宮"]["命"] == ming,
    }
    if not all(self_check.values()):
        raise InputError("SELF_CHECK_FAILED", f"kết quả của engine không qua bước tự kiểm cấu trúc: {self_check}")

    horoscope = None
    if n["query_year"] is not None:
        qy = n["query_year"]
        q_stem, q_branch = "甲乙丙丁戊己庚辛壬癸"[(qy - 4) % 10], BRANCHES[(qy - 4) % 12]
        nominal_age = qy - lunar.year + 1
        if nominal_age < 1:
            raise InputError("INVALID_INPUT", "năm xem (query_year) trước năm sinh")
        try:
            dyn = zd.dynamic_state(
                ming_branch=ming, bureau=bureau, sex=n["sex"], birth_year_stem=lunar.year_stem,
                birth_year_branch=lunar.year_branch, current_year_stem=q_stem, current_year_branch=q_branch,
                birth_lunar_month=lunar.month, birth_hour_branch=hour_branch,
                nominal_age=nominal_age if nominal_age >= bureau else None,
            )
        except ValueError as exc:
            raise InputError("INVALID_INPUT", f"lớp tính hạn không nhận đầu vào này: {exc}")
        warnings.extend(dyn.warnings)
        d = dyn.value
        by_branch = {p["branch"]: p["name_vi"] for p in palaces}
        horoscope = {
            "query_lunar_year": qy, "year_can_chi_vi": f"{STEM_VI[q_stem]} {BRANCH_VI[q_branch]}",
            "nominal_age_tuoi_mu": nominal_age,
            "dai_han": ({**d["大限_common_profile"], "palace_vi": by_branch[d["大限_common_profile"]["palace"]]}
                        if "大限_common_profile" in d else {"status": "BEFORE_FIRST_DAI_HAN"}),
            "tieu_han": ({"branch": d["小限_nominal_age_profile"]["palace"],
                          "palace_vi": by_branch[d["小限_nominal_age_profile"]["palace"]]}
                         if "小限_nominal_age_profile" in d else None),
            "luu_nien": {"thai_tue": q_branch, "thai_tue_palace_vi": by_branch[q_branch],
                         "luu_loc_ton": d["流年"]["流祿"], "luu_kinh_duong": d["流年"]["流羊"],
                         "luu_da_la": d["流年"]["流陀"]},
            "luu_nien_sao": _luu_nien_sao(q_branch, by_branch),
            "dau_quan": {"branch": d["斗君"]["斗君"], "palace_vi": by_branch[d["斗君"]["斗君"]]},
            "luu_nguyet_nhat_thoi": "UNRESOLVED_PROFILE (KHK chưa có nguồn đủ chứng)",
            "luu_nien_sihua": _luu_nien_sihua(eng["za"], q_stem, palaces),
        }
        if q_stem in TU_HOA_VARIANTS:
            warnings.append(f"TU_HOA_VARIANT_LUU_NIEN: năm xem can {STEM_VI[q_stem]}: các sách chép tứ hóa khác nhau; tứ hóa lưu niên "
                            f"ở đây dùng bảng Toàn Thư; {TU_HOA_VARIANTS[q_stem]}")

    # Hour-boundary sensitivity: within 15' of an odd hour boundary, flag the neighbour branch.
    if n["mi"] >= 45 and n["h"] % 2 == 0 or n["mi"] <= 15 and n["h"] % 2 == 1 or n["birth_time_uncertainty_minutes"]:
        warnings.append("HOUR_BOUNDARY_SENSITIVE: giờ sinh sát ranh giữa hai giờ, hoặc chưa chắc; "
                        "nên xem thêm lá số của giờ kề bên và so sánh trước khi kết luận")
    kv = KHOI_VIET_VARIANTS.get(lunar.year_stem)
    if kv:
        warnings.append(f"KHOI_VIET_VARIANT: năm can {STEM_VI[lunar.year_stem]}: {kv}. KHK giữ cặp ô theo bản chép Toàn Thư")
    variant = TU_HOA_VARIANTS.get(lunar.year_stem)
    if variant:
        warnings.append(f"TU_HOA_VARIANT: năm can {STEM_VI[lunar.year_stem]} thì các sách chép tứ hóa khác nhau. KHK dùng Toàn Thư; {variant}. "
                        "Khi so với sách hoặc phần mềm khác, cần nói rõ đang theo bản nào")
    if n["utc_offset"] != 7:
        warnings.append("NON_VN_TIMEZONE: ngày âm lịch tính theo lịch Việt Nam (UTC+7); sinh ở nơi khác múi giờ thì có thể lệch ngày")
    if unverified:
        warnings.append("UNVERIFIED_LUNAR_INPUT: ngày âm lịch do người xem tự nhập, nằm ngoài khoảng lịch KHK kiểm được; "
                        "KHK không tự đối chiếu được ngày này")
    warnings.append("TRUE_SOLAR_TIME_NOT_APPLIED: dùng giờ đồng hồ nơi sinh, chưa chỉnh theo giờ Mặt Trời thực")

    return {
        "ok": True, "schema": SCHEMA, "release": RELEASE, "engine_run": ENGINE_RUN,
        "normalized_input": {k: n[k] for k in ("calendar_type", "is_leap_month", "sex", "late_zi_rule",
                                               "utc_offset", "query_year", "birth_time_uncertainty_minutes")}
        | {"birth_time": f"{n['y']:04d}-{n['mo']:02d}-{n['d']:02d} {n['h']:02d}:{n['mi']:02d}"},
        "calendar": {
            "solar_date_used": None if unverified else f"{sy:04d}-{sm:02d}-{sd:02d}",
            "lunar": {"year": lunar.year, "year_can_chi_vi": f"{STEM_VI[lunar.year_stem]} {BRANCH_VI[lunar.year_branch]}",
                      "month": lunar.month, "day": lunar.day, "is_leap_month": lunar.is_leap},
            "hour_branch": hour_branch, "hour_branch_vi": BRANCH_VI[hour_branch],
            "late_zi_applied": cal["late_zi_applied"],
        },
        "ruleset": {
            "calendar": vn_lunar.PROFILE_ID,
            "hour_boundary": "DOUBLE_HOUR_ZI_23_00",
            "day_boundary": birth.day_boundary_profile_id,
            "leap_month": "QUANSHU_FOLLOWING_MONTH (Mệnh/Thân); sao phụ theo tháng để UNRESOLVED nếu tháng nhuận",
            "engine_profiles": s["profiles"],
            "dai_han": decadal.profile_id,
        },
        "chart": chart,
        "horoscope": horoscope,
        "self_check": self_check,
        "epistemic": {"class": "TRADITIONAL_RULE", "empirical_claim": False, "predictive_claim": False,
                      "scan_verified": False},
        "engine_integrity": {"verified_modules": eng["verified_modules"], "checksum_file": f"CHECKSUMS_FULL_RUN{ENGINE_RUN}.sha256"},
        "warnings": list(dict.fromkeys(note_vi(w) for w in warnings)),
    }


def run(raw: dict[str, Any], engine_dir: Path | None = None) -> dict[str, Any]:
    engine_dir = Path(engine_dir or os.environ.get("KHK_ENGINE_DIR") or DEFAULT_ENGINE)
    try:
        return build(raw, engine_dir)
    except InputError as exc:
        return {"ok": False, "schema": SCHEMA, "error": {"code": exc.code, "message": exc.message},
                "ask_user": exc.ask_user}
    except RuntimeError as exc:  # engine fail-closed blocks
        return {"ok": False, "schema": SCHEMA, "error": {"code": "ENGINE_BLOCKED", "message": str(exc)}, "ask_user": []}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--input", required=True, help="input JSON path ('-' = stdin)")
    ap.add_argument("--output", help="output JSON path (default: stdout)")
    ap.add_argument("--engine-dir", help="path to artifact/ENGINE (default: repo-relative)")
    a = ap.parse_args(argv)
    try:
        text = sys.stdin.read() if a.input == "-" else Path(a.input).read_text(encoding="utf-8")
        raw = json.loads(text)
    except (OSError, json.JSONDecodeError) as exc:
        result = {"ok": False, "schema": SCHEMA, "error": {"code": "INVALID_INPUT", "message": str(exc)}, "ask_user": []}
    else:
        result = run(raw, Path(a.engine_dir) if a.engine_dir else None)
    out = json.dumps(result, ensure_ascii=False, indent=2)
    if a.output:
        Path(a.output).parent.mkdir(parents=True, exist_ok=True)
        Path(a.output).write_text(out + "\n", encoding="utf-8")
    else:
        print(out)
    return 0 if result.get("ok") else 2


if __name__ == "__main__":
    raise SystemExit(main())
