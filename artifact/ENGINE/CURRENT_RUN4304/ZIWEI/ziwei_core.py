"""Khảo Huyền Kinh — Ziwei computational substrate (candidate, Run 4255-4304).

This module intentionally implements only source-profile operators that can be
represented without silently resolving witness conflicts. It is NOT a predictive
or interpretive engine.
"""
from dataclasses import dataclass
from typing import Dict, List, Tuple

BRANCHES = ["子","丑","寅","卯","辰","巳","午","未","申","酉","戌","亥"]
STEMS = ["甲","乙","丙","丁","戊","己","庚","辛","壬","癸"]
PALACE_LABELS = ["命","兄弟","妻妾","子女","財帛","疾厄","遷移","奴僕","官祿","田宅","福德","父母"]
HOURS = BRANCHES

FIVE_TIGER_YIN_STEM = {
    "甲":"丙", "己":"丙",
    "乙":"戊", "庚":"戊",
    "丙":"庚", "辛":"庚",
    "丁":"壬", "壬":"壬",
    "戊":"甲", "癸":"甲",
}

# 30 Na-yin pairs, each pair covering two consecutive sexagenary terms.
NAYIN_PAIRS = [
    ("甲子","乙丑","金"),("丙寅","丁卯","火"),("戊辰","己巳","木"),("庚午","辛未","土"),("壬申","癸酉","金"),
    ("甲戌","乙亥","火"),("丙子","丁丑","水"),("戊寅","己卯","土"),("庚辰","辛巳","金"),("壬午","癸未","木"),
    ("甲申","乙酉","水"),("丙戌","丁亥","土"),("戊子","己丑","火"),("庚寅","辛卯","木"),("壬辰","癸巳","水"),
    ("甲午","乙未","金"),("丙申","丁酉","火"),("戊戌","己亥","木"),("庚子","辛丑","土"),("壬寅","癸卯","金"),
    ("甲辰","乙巳","火"),("丙午","丁未","水"),("戊申","己酉","土"),("庚戌","辛亥","金"),("壬子","癸丑","木"),
    ("甲寅","乙卯","水"),("丙辰","丁巳","土"),("戊午","己未","火"),("庚申","辛酉","木"),("壬戌","癸亥","水"),
]
NAYIN_ELEMENT = {gz: elem for a,b,elem in NAYIN_PAIRS for gz in (a,b)}
BUREAU_NUMBER = {"水":2,"木":3,"金":4,"土":5,"火":6}

SIHUA_QUANSHU_WIKISOURCE = {
    "甲": ("廉貞","破軍","武曲","太陽"),
    "乙": ("天機","天梁","紫微","太陰"),
    "丙": ("天同","天機","文昌","廉貞"),
    "丁": ("太陰","天同","天機","巨門"),
    "戊": ("貪狼","太陰","右弼","天機"),
    "己": ("武曲","貪狼","天梁","文曲"),
    "庚": ("太陽","武曲","太陰","天同"),
    "辛": ("巨門","太陽","文曲","文昌"),
    "壬": ("天梁","紫微","天府","武曲"),
    "癸": ("破軍","巨門","太陰","貪狼"),
}

UNVERIFIED_SIHUA_OVERRIDES = {
    # Secondary facsimile-publisher collation claim for older 文光堂 reading.
    "QUANSHU_WENGUANGTANG_SECONDARY": {"庚": ("太陽","武曲","天同","太陰")},
    # Shidian digital transcription; suspicious and requires scan collation.
    "QUANSHU_SHIDIAN_TRANSCRIPTION": {"庚": ("太陽","武曲","天同","天相")},
}

@dataclass(frozen=True)
class ProfileResult:
    value: object
    profile_id: str
    scan_verified: bool
    warnings: Tuple[str, ...] = ()


def _idx(branch: str) -> int:
    if branch not in BRANCHES:
        raise ValueError(f"invalid branch: {branch}")
    return BRANCHES.index(branch)


def effective_month(month: int, is_leap: bool, profile: str = "QUANSHU_FOLLOWING_MONTH") -> int:
    if not 1 <= month <= 12:
        raise ValueError("lunar month must be 1..12")
    if not is_leap:
        return month
    if profile != "QUANSHU_FOLLOWING_MONTH":
        raise ValueError(f"unsupported leap-month profile: {profile}")
    # Quanshu transcription: leap month is treated as the following month for Ming/Shen.
    return (month % 12) + 1


def ming_shen_palaces(lunar_month: int, hour_branch: str, *, is_leap: bool=False,
                       profile: str="QUANSHU_WIKISOURCE_TRANSCRIPTION") -> ProfileResult:
    if profile != "QUANSHU_WIKISOURCE_TRANSCRIPTION":
        raise ValueError("only provisional Quanshu transcription profile is executable")
    m = effective_month(lunar_month, is_leap)
    anchor = (_idx("寅") + (m - 1)) % 12
    h = _idx(hour_branch)  # 子=0, 丑=1, ...
    ming = BRANCHES[(anchor - h) % 12]
    shen = BRANCHES[(anchor + h) % 12]
    return ProfileResult(
        value={"命": ming, "身": shen, "effective_month": m},
        profile_id=profile,
        scan_verified=False,
        warnings=("rule reproduced from digital transcription; physical scan not yet collated",),
    )


def twelve_palaces(ming_branch: str, *, profile: str="QUANSHU_WIKISOURCE_TRANSCRIPTION") -> ProfileResult:
    if profile != "QUANSHU_WIKISOURCE_TRANSCRIPTION":
        raise ValueError("unsupported profile")
    start = _idx(ming_branch)
    mapping = {label: BRANCHES[(start - i) % 12] for i, label in enumerate(PALACE_LABELS)}
    return ProfileResult(mapping, profile, False, ("palace direction follows transcription phrase 男女俱從逆轉",))


def palace_ganzhi(year_stem: str, palace_branch: str) -> str:
    if year_stem not in STEMS:
        raise ValueError("invalid year stem")
    yin_stem = FIVE_TIGER_YIN_STEM[year_stem]
    # Month branch progression from 寅 through 丑; stems advance in the same direction.
    offset = (_idx(palace_branch) - _idx("寅")) % 12
    stem = STEMS[(STEMS.index(yin_stem) + offset) % 10]
    return stem + palace_branch


def five_element_bureau(year_stem: str, ming_branch: str,
                        *, profile: str="QUANSHU_WIKISOURCE_TRANSCRIPTION") -> ProfileResult:
    gz = palace_ganzhi(year_stem, ming_branch)
    elem = NAYIN_ELEMENT[gz]
    return ProfileResult(
        {"palace_ganzhi": gz, "nayin_element": elem, "bureau": BUREAU_NUMBER[elem]},
        profile, False,
        ("Nayin table reproduced from transmitted Quanshu transcription",),
    )


def sihua(year_stem: str, *, profile: str="QUANSHU_WIKISOURCE_TRANSCRIPTION",
          allow_unverified: bool=False) -> ProfileResult:
    if year_stem not in STEMS:
        raise ValueError("invalid year stem")
    if profile == "QUANSHU_WIKISOURCE_TRANSCRIPTION":
        row = SIHUA_QUANSHU_WIKISOURCE[year_stem]
        warnings = ["digital transcription; not physical-scan verified"]
        if year_stem == "庚":
            warnings.append("庚 row is witness-conflicted: 日武陰同 / 日武同陰 / 日武同相")
        return ProfileResult(dict(zip(("祿","權","科","忌"), row)), profile, False, tuple(warnings))
    if profile in UNVERIFIED_SIHUA_OVERRIDES:
        if not allow_unverified:
            raise RuntimeError("profile is blocked unless allow_unverified=True")
        row = list(SIHUA_QUANSHU_WIKISOURCE[year_stem])
        if year_stem in UNVERIFIED_SIHUA_OVERRIDES[profile]:
            row = list(UNVERIFIED_SIHUA_OVERRIDES[profile][year_stem])
        return ProfileResult(dict(zip(("祿","權","科","忌"), row)), profile, False,
                             ("UNVERIFIED COLLATION PROFILE; do not use as witness-stable default",))
    raise ValueError(f"unknown Sihua profile: {profile}")


def wenchang_wenqu(hour_branch: str) -> Dict[str, str]:
    h = _idx(hour_branch)
    return {"文昌": BRANCHES[(_idx("戌") - h) % 12], "文曲": BRANCHES[(_idx("辰") + h) % 12]}



def zuofu_youbi(lunar_month: int) -> Dict[str, str]:
    if not 1 <= lunar_month <= 12:
        raise ValueError("lunar month must be 1..12")
    k = lunar_month - 1
    return {"左輔": BRANCHES[(_idx("辰") + k) % 12], "右弼": BRANCHES[(_idx("戌") - k) % 12]}


def lucun(year_stem: str) -> str:
    table = {"甲":"寅","乙":"卯","丙":"巳","丁":"午","戊":"巳","己":"午","庚":"申","辛":"酉","壬":"亥","癸":"子"}
    try:
        return table[year_stem]
    except KeyError:
        raise ValueError("invalid year stem")


def qingyang_tuoluo(year_stem: str) -> Dict[str, str]:
    lu = lucun(year_stem)
    i = _idx(lu)
    return {"祿存": lu, "擎羊": BRANCHES[(i + 1) % 12], "陀羅": BRANCHES[(i - 1) % 12]}


def tianma(year_branch: str) -> str:
    groups = {
        frozenset(("寅","午","戌")): "申",
        frozenset(("申","子","辰")): "寅",
        frozenset(("巳","酉","丑")): "亥",
        frozenset(("亥","卯","未")): "巳",
    }
    for group, dest in groups.items():
        if year_branch in group:
            return dest
    raise ValueError("invalid year branch")


def major_limit_direction(ming_branch: str, *, sex: str, year_yang: bool) -> Dict[str, str]:
    """Direction and first palace only; starting age is intentionally separate."""
    if sex not in {"M","F"}:
        raise ValueError("sex must be M or F for this historical profile")
    forward = (sex == "M" and year_yang) or (sex == "F" and not year_yang)
    i = _idx(ming_branch)
    # Source phrases '命前一宮=父母' and '命後一宮=兄弟' correspond to reverse/forward
    # relative to our branch index convention used by twelve_palaces.
    first = BRANCHES[(i - 1) % 12] if forward else BRANCHES[(i + 1) % 12]
    return {"direction": "順" if forward else "逆", "first_limit_palace": first}


def minor_limit_start(year_branch: str, *, sex: str) -> Dict[str, str]:
    if sex not in {"M","F"}:
        raise ValueError("sex must be M or F")
    start = t = None
    if year_branch in {"寅","午","戌"}: start = "辰"
    elif year_branch in {"申","子","辰"}: start = "戌"
    elif year_branch in {"巳","酉","丑"}: start = "未"
    elif year_branch in {"亥","卯","未"}: start = "丑"
    else: raise ValueError("invalid year branch")
    return {"start": start, "direction": "順" if sex == "M" else "逆"}
