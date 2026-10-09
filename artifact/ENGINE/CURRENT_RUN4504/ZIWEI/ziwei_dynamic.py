"""Ziwei dynamic-layer substrate — Run4455-4504 candidate.

NATAL and DYNAMIC states are deliberately separated. Historical transcription
rules and later/common operational conventions are separate profiles.
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Mapping, Tuple

BRANCHES=("子","丑","寅","卯","辰","巳","午","未","申","酉","戌","亥")
YANG_STEMS=set("甲丙戊庚壬")
YIN_STEMS=set("乙丁己辛癸")
LU_CUN={"甲":"寅","乙":"卯","丙":"巳","丁":"午","戊":"巳","己":"午","庚":"申","辛":"酉","壬":"亥","癸":"子"}
MINOR_START={
    frozenset(("寅","午","戌")):"辰",
    frozenset(("申","子","辰")):"戌",
    frozenset(("巳","酉","丑")):"未",
    frozenset(("亥","卯","未")):"丑",
}

@dataclass(frozen=True)
class DynamicResult:
    value: object
    profile_id: str
    epistemic_class: str="TRADITIONAL_RULE"
    scan_verified: bool=False
    warnings: Tuple[str,...]=()


def _i(b:str)->int:
    if b not in BRANCHES: raise ValueError("invalid branch")
    return BRANCHES.index(b)

def _s(b:str,n:int)->str: return BRANCHES[(_i(b)+n)%12]


def quanshu_major_limit_direction(ming_branch:str, *, sex:str, year_stem:str)->DynamicResult:
    """Directly reproduce the transcription's direction/adjacent-palace statement.

    It does NOT choose the first decadal age span; that is a separate profile.
    """
    if sex not in {"M","F"}: raise ValueError("sex must be M or F")
    if year_stem not in YANG_STEMS|YIN_STEMS: raise ValueError("invalid year stem")
    yang=year_stem in YANG_STEMS
    forward=(sex=="M" and yang) or (sex=="F" and not yang)
    # Under the branch convention used by the natal twelve-palace engine,
    # father palace is +1 from Ming and sibling palace is -1.
    adjacent=_s(ming_branch,1 if forward else -1)
    return DynamicResult(
        {"direction":"順" if forward else "逆","adjacent_limit_palace":adjacent,
         "source_phrase_role":"命前一宮=父母" if forward else "命後一宮=兄弟"},
        "QUANSHU_WIKISOURCE_MAJOR_LIMIT_DIRECTION_V1",
        warnings=("source transcription specifies direction/adjacent palace; age-span convention is not silently inferred",),
    )


def common_bureau_decadal_limits(ming_branch:str, *, bureau:int, sex:str, year_stem:str, count:int=12)->DynamicResult:
    """Common later operational profile: first 10-year span starts at bureau age in Ming palace.

    Kept separate from the direct Quanshu direction transcription.
    """
    if bureau not in {2,3,4,5,6}: raise ValueError("invalid bureau")
    if count<1: raise ValueError("count must be positive")
    direction=quanshu_major_limit_direction(ming_branch,sex=sex,year_stem=year_stem).value["direction"]
    step=1 if direction=="順" else -1
    spans=[]
    for k in range(count):
        start=bureau+10*k
        spans.append({"index":k,"age_start":start,"age_end":start+9,"palace":_s(ming_branch,step*k)})
    return DynamicResult(
        tuple(spans),"COMMON_BUREAU_AGE_DECADAL_PROFILE_V1",
        warnings=("bureau-number start age is a common later operational profile; not asserted here as scan-collated Quanshu wording",),
    )


def major_limit_at_age(ming_branch:str, *, bureau:int, sex:str, year_stem:str, nominal_age:int)->DynamicResult:
    if nominal_age < bureau: raise ValueError("nominal_age precedes first decadal span in this profile")
    spans=common_bureau_decadal_limits(ming_branch,bureau=bureau,sex=sex,year_stem=year_stem)
    for span in spans.value:
        if span["age_start"]<=nominal_age<=span["age_end"]:
            return DynamicResult(span,spans.profile_id,warnings=spans.warnings)
    raise ValueError("age outside generated decadal range")


def minor_limit_start(year_branch:str, *, sex:str)->DynamicResult:
    if sex not in {"M","F"}: raise ValueError("sex must be M or F")
    for group,start in MINOR_START.items():
        if year_branch in group:
            return DynamicResult({"start":start,"direction":"順" if sex=="M" else "逆"},"QUANSHU_WIKISOURCE_MINOR_LIMIT_V1")
    raise ValueError("invalid year branch")


def minor_limit_at_nominal_age(year_branch:str, *, sex:str, nominal_age:int)->DynamicResult:
    if nominal_age<1: raise ValueError("nominal_age must be >=1")
    base=minor_limit_start(year_branch,sex=sex)
    step=1 if base.value["direction"]=="順" else -1
    return DynamicResult(
        {**base.value,"nominal_age":nominal_age,"palace":_s(base.value["start"],step*(nominal_age-1))},
        "QUANSHU_MINOR_START_PLUS_NOMINAL_AGE_INDEX_V1",
        warnings=("age-1 stepping is an explicit computational indexing profile layered on the source start/direction rule",),
    )


def annual_doujun(current_year_branch:str, *, birth_lunar_month:int, birth_hour_branch:str)->DynamicResult:
    if not 1<=birth_lunar_month<=12: raise ValueError("birth_lunar_month must be 1..12")
    h=_i(birth_hour_branch)
    # At annual Tai Sui palace set 正月, reverse to birth month; then set 子 and forward to birth hour.
    month_palace=_s(current_year_branch,-(birth_lunar_month-1))
    doujun=_s(month_palace,h)
    return DynamicResult(
        {"current_year_taisui":current_year_branch,"birth_month_anchor":month_palace,"斗君":doujun},
        "QUANSHU_WIKISOURCE_DOUJUN_V1",
    )


def annual_lucun_yang_tuo(current_year_stem:str)->DynamicResult:
    if current_year_stem not in LU_CUN: raise ValueError("invalid current year stem")
    lu=LU_CUN[current_year_stem]
    return DynamicResult({"流祿":lu,"流羊":_s(lu,1),"流陀":_s(lu,-1)},"QUANSHU_WIKISOURCE_FLOW_LUYANGTUO_V1")


def dynamic_state(*, ming_branch:str, bureau:int, sex:str, birth_year_stem:str, birth_year_branch:str,
                  current_year_stem:str, current_year_branch:str, birth_lunar_month:int, birth_hour_branch:str,
                  nominal_age:int|None=None)->DynamicResult:
    state={
        "namespace":"DYNAMIC",
        "大限_direction":quanshu_major_limit_direction(ming_branch,sex=sex,year_stem=birth_year_stem).value,
        "小限_start":minor_limit_start(birth_year_branch,sex=sex).value,
        "流年":{"太歲":current_year_branch,**annual_lucun_yang_tuo(current_year_stem).value},
        "斗君":annual_doujun(current_year_branch,birth_lunar_month=birth_lunar_month,birth_hour_branch=birth_hour_branch).value,
        "流月":{"status":"UNRESOLVED_PROFILE"},
        "流日":{"status":"UNRESOLVED_PROFILE"},
        "流時":{"status":"UNRESOLVED_PROFILE"},
    }
    warnings=["流月/流日/流時 intentionally unresolved pending witness/profile collation"]
    if nominal_age is not None:
        state["大限_common_profile"]=major_limit_at_age(ming_branch,bureau=bureau,sex=sex,year_stem=birth_year_stem,nominal_age=nominal_age).value
        state["小限_nominal_age_profile"]=minor_limit_at_nominal_age(birth_year_branch,sex=sex,nominal_age=nominal_age).value
        warnings.append("age-indexed 大限/小限 use explicitly named operational profiles")
    return DynamicResult(state,"ZIWEI_DYNAMIC_STATE_V1",warnings=tuple(warnings))
