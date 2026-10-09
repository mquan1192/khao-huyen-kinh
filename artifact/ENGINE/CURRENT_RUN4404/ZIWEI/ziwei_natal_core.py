"""Khảo Huyền Kinh — Ziwei natal main-star construction candidate, Run4355-4404.

Epistemic scope
---------------
This module reproduces a *profiled traditional construction rule*. It does not
claim astronomical identity or empirical predictive validity.

The executable seed table is reconstructed from the accessible Quanshu digital
transcription, with a separately recorded 木三局 transcription defect cross-
checked against later/secondary tables. Physical-scan collation remains open.
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Dict, Mapping, Tuple

BRANCHES = ("子","丑","寅","卯","辰","巳","午","未","申","酉","戌","亥")
BUREAUS = {2:"水二局",3:"木三局",4:"金四局",5:"土五局",6:"火六局"}

# Day -> Ziwei branch. 150 cells, one branch per lunar day and bureau.
# Executable profile is a reconstruction/cross-check, NOT a scan-verified table.
ZIWEI_SEED_TABLE: Mapping[int, Tuple[str, ...]] = {
    2: ("丑","寅","寅","卯","卯","辰","辰","巳","巳","午","午","未","未","申","申","酉","酉","戌","戌","亥","亥","子","子","丑","丑","寅","寅","卯","卯","辰"),
    3: ("辰","丑","寅","巳","寅","卯","午","卯","辰","未","辰","巳","申","巳","午","酉","午","未","戌","未","申","亥","申","酉","子","酉","戌","丑","戌","亥"),
    4: ("亥","辰","丑","寅","子","巳","寅","卯","丑","午","卯","辰","寅","未","辰","巳","卯","申","巳","午","辰","酉","午","未","巳","戌","未","申","午","亥"),
    5: ("午","亥","辰","丑","寅","未","子","巳","寅","卯","申","丑","午","卯","辰","酉","寅","未","辰","巳","戌","卯","申","巳","午","亥","辰","酉","午","未"),
    6: ("酉","午","亥","辰","丑","寅","戌","未","子","巳","寅","卯","亥","申","丑","午","卯","辰","子","酉","寅","未","辰","巳","丑","戌","卯","申","巳","午"),
}

# Raw transcription issue retained rather than silently overwritten.
RAW_TRANSCRIPTION_ISSUES = {
    (3, 5): {
        "wikisource_diagram_reading": "寅 cell visually transcribed as 初三、初九, duplicating day 9",
        "structural_issue": "day 5 absent while day 9 also appears in 辰; impossible as a complete day-to-palace table",
        "reconstructed_reading": "寅",
        "crosscheck": "later/secondary tables independently give 木三局 初五=寅",
        "status": "RECONSTRUCTED_NOT_SCAN_VERIFIED",
    }
}

TIANFU_FROM_ZIWEI = {
    "子":"辰", "丑":"卯", "寅":"寅", "卯":"丑", "辰":"子", "巳":"亥",
    "午":"戌", "未":"酉", "申":"申", "酉":"未", "戌":"午", "亥":"巳",
}

NORTH_CHAIN = (("紫微",0),("天機",-1),("太陽",-3),("武曲",-4),("天同",-5),("廉貞",-8))
SOUTH_CHAIN = (("天府",0),("太陰",1),("貪狼",2),("巨門",3),("天相",4),("天梁",5),("七殺",6),("破軍",10))

PROFILE_ID = "QUANSHU_TRANSCRIPTION_RECONSTRUCTED_CROSSCHECK_V1"
RAW_PROFILE_ID = "QUANSHU_WIKISOURCE_RAW_TABLE_V1"

@dataclass(frozen=True)
class ConstructionResult:
    value: object
    profile_id: str
    epistemic_class: str = "TRADITIONAL_RULE"
    scan_verified: bool = False
    warnings: Tuple[str, ...] = ()


def _branch_offset(branch: str, delta: int) -> str:
    if branch not in BRANCHES:
        raise ValueError(f"invalid branch: {branch}")
    return BRANCHES[(BRANCHES.index(branch) + delta) % 12]


def ziwei_seed(bureau: int, lunar_day: int, *, profile: str = PROFILE_ID) -> ConstructionResult:
    if bureau not in BUREAUS:
        raise ValueError("bureau must be one of 2,3,4,5,6")
    if not 1 <= lunar_day <= 30:
        raise ValueError("lunar_day must be 1..30")
    if profile == RAW_PROFILE_ID:
        if (bureau, lunar_day) in RAW_TRANSCRIPTION_ISSUES:
            raise RuntimeError("raw transcription is ambiguous for this cell; select an explicit reconstructed profile")
        raise RuntimeError("raw table profile is archival/non-executable; use reconstructed profile explicitly")
    if profile != PROFILE_ID:
        raise ValueError(f"unsupported seed profile: {profile}")
    warnings = ["digital-transcription reconstruction; physical scan not yet collated"]
    if bureau == 3:
        warnings.append("木三局 table contains a known raw-transcription defect; executable row uses cross-checked reconstruction")
    return ConstructionResult(
        {"bureau": bureau, "bureau_name": BUREAUS[bureau], "lunar_day": lunar_day, "紫微": ZIWEI_SEED_TABLE[bureau][lunar_day-1]},
        PROFILE_ID,
        warnings=tuple(warnings),
    )


def tianfu_from_ziwei(ziwei_branch: str, *, profile: str = PROFILE_ID) -> ConstructionResult:
    if profile != PROFILE_ID:
        raise ValueError("unsupported profile")
    if ziwei_branch not in TIANFU_FROM_ZIWEI:
        raise ValueError("invalid Ziwei branch")
    warnings=("Quanshu digital transcription: 寅/申 share palace; remaining placements mirror in paired palaces",)
    return ConstructionResult({"紫微": ziwei_branch, "天府": TIANFU_FROM_ZIWEI[ziwei_branch]}, profile, warnings=warnings)


def fourteen_main_stars(ziwei_branch: str, *, profile: str = PROFILE_ID) -> ConstructionResult:
    if profile != PROFILE_ID:
        raise ValueError("unsupported profile")
    tf = tianfu_from_ziwei(ziwei_branch, profile=profile).value["天府"]
    stars: Dict[str,str] = {}
    for star,off in NORTH_CHAIN:
        stars[star] = _branch_offset(ziwei_branch, off)
    for star,off in SOUTH_CHAIN:
        stars[star] = _branch_offset(tf, off)
    by_palace: Dict[str,Tuple[str,...]] = {}
    for branch in BRANCHES:
        by_palace[branch] = tuple(star for star,b in stars.items() if b == branch)
    if len(stars) != 14:
        raise AssertionError("fourteen-main-star invariant broken")
    return ConstructionResult(
        {"ziwei_branch": ziwei_branch, "tianfu_branch": tf, "stars": stars, "by_palace": by_palace},
        profile,
        warnings=("relative offsets reproduce the Quanshu 安南北斗諸星訣 digital transcription",),
    )


def main_stars_from_bureau_day(bureau: int, lunar_day: int, *, profile: str = PROFILE_ID) -> ConstructionResult:
    seed = ziwei_seed(bureau, lunar_day, profile=profile)
    result = fourteen_main_stars(seed.value["紫微"], profile=profile)
    return ConstructionResult(
        {"seed": seed.value, **result.value},
        profile,
        warnings=tuple(dict.fromkeys(seed.warnings + result.warnings)),
    )
