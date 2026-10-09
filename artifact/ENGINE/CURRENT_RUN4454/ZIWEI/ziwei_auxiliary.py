"""Ziwei auxiliary-star construction profiles — Run4405-4454 candidate.

Only operators whose accessible source transcription is explicit enough to
formalize are implemented. Ambiguous mappings remain absent/blocked.
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Dict, Tuple

BRANCHES=("子","丑","寅","卯","辰","巳","午","未","申","酉","戌","亥")
STEMS=("甲","乙","丙","丁","戊","己","庚","辛","壬","癸")
PROFILE_ID="QUANSHU_WIKISOURCE_TRANSCRIPTION_AUX_V1"

SIHUA_QUANSHU={
    "甲":("廉貞","破軍","武曲","太陽"),
    "乙":("天機","天梁","紫微","太陰"),
    "丙":("天同","天機","文昌","廉貞"),
    "丁":("太陰","天同","天機","巨門"),
    "戊":("貪狼","太陰","右弼","天機"),
    "己":("武曲","貪狼","天梁","文曲"),
    "庚":("太陽","武曲","太陰","天同"),
    "辛":("巨門","太陽","文曲","文昌"),
    "壬":("天梁","紫微","天府","武曲"),
    "癸":("破軍","巨門","太陰","貪狼"),
}
SIHUA_ALTERNATIVES={
    "QUANSHU_WENGUANGTANG_SECONDARY": {"庚":("太陽","武曲","天同","太陰")},
    "QUANSHU_SHIDIAN_SUSPECT": {"庚":("太陽","武曲","天同","天相")},
    "QUANJI_MODERN_COMPARISON_LEAD": {"壬":("天梁","紫微","左輔","武曲")},
}
LU_CUN={"甲":"寅","乙":"卯","丙":"巳","丁":"午","戊":"巳","己":"午","庚":"申","辛":"酉","壬":"亥","癸":"子"}
TIANMA_BY_TRINE={
    frozenset(("寅","午","戌")):"申",
    frozenset(("申","子","辰")):"寅",
    frozenset(("巳","酉","丑")):"亥",
    frozenset(("亥","卯","未")):"巳",
}
CHANGSHENG_START={2:"申",3:"亥",4:"巳",5:"申",6:"寅"}
CHANGSHENG_STAGES=("長生","沐浴","冠帶","臨官","帝旺","衰","病","死","墓","絕","胎","養")

@dataclass(frozen=True)
class AuxResult:
    value: object
    profile_id: str=PROFILE_ID
    epistemic_class: str="TRADITIONAL_RULE"
    scan_verified: bool=False
    warnings: Tuple[str,...]=("digital transcription; physical scan not yet collated",)


def _i(branch:str)->int:
    if branch not in BRANCHES: raise ValueError("invalid branch")
    return BRANCHES.index(branch)

def _shift(branch:str,n:int)->str:
    return BRANCHES[(_i(branch)+n)%12]

def _month(month:int)->int:
    if not 1<=month<=12: raise ValueError("lunar month must be 1..12")
    return month


def wenchang_wenqu(hour_branch:str)->AuxResult:
    h=_i(hour_branch)
    return AuxResult({"文昌":_shift("戌",-h),"文曲":_shift("辰",h)})


def zuofu_youbi(lunar_month:int)->AuxResult:
    m=_month(lunar_month)-1
    return AuxResult({"左輔":_shift("辰",m),"右弼":_shift("戌",-m)})


def tianma(year_branch:str)->AuxResult:
    for group,dest in TIANMA_BY_TRINE.items():
        if year_branch in group: return AuxResult({"天馬":dest})
    raise ValueError("invalid year branch")


def lucun_yang_tuo(year_stem:str)->AuxResult:
    if year_stem not in LU_CUN: raise ValueError("invalid year stem")
    lu=LU_CUN[year_stem]
    return AuxResult({"祿存":lu,"擎羊":_shift(lu,1),"陀羅":_shift(lu,-1)})


def dikong_dijie(hour_branch:str)->AuxResult:
    h=_i(hour_branch)
    return AuxResult({"地劫":_shift("亥",h),"天空":_shift("亥",-h)})


def tianxing_tianyao(lunar_month:int)->AuxResult:
    m=_month(lunar_month)-1
    return AuxResult({"天刑":_shift("酉",m),"天姚":_shift("丑",m)})


def longchi_fengge(year_branch:str)->AuxResult:
    y=_i(year_branch)
    return AuxResult({"龍池":_shift("辰",y),"鳳閣":_shift("戌",-y)})


def taifu_fenggao(hour_branch:str)->AuxResult:
    h=_i(hour_branch)
    return AuxResult({"台輔":_shift("午",h),"封誥":_shift("寅",h)})


def hongluan_tianxi(year_branch:str)->AuxResult:
    y=_i(year_branch)
    hong=_shift("卯",-y)
    return AuxResult({"紅鸞":hong,"天喜":_shift(hong,6)})


def changsheng_cycle(bureau:int, *, sex:str)->AuxResult:
    if bureau not in CHANGSHENG_START: raise ValueError("invalid bureau")
    if sex not in {"M","F"}: raise ValueError("sex must be M or F for this historical profile")
    direction=1 if sex=="M" else -1
    start=CHANGSHENG_START[bureau]
    return AuxResult({stage:_shift(start,direction*i) for i,stage in enumerate(CHANGSHENG_STAGES)})


def sihua(year_stem:str, *, profile:str="QUANSHU_WIKISOURCE_CURRENT", allow_unverified:bool=False)->AuxResult:
    if year_stem not in STEMS: raise ValueError("invalid year stem")
    if profile=="QUANSHU_WIKISOURCE_CURRENT":
        row=SIHUA_QUANSHU[year_stem]
        warnings=["digital transcription; physical scan not yet collated"]
        if year_stem=="庚": warnings.append("庚 row is witness-conflicted; this profile explicitly selects 日武陰同")
        if year_stem=="壬": warnings.append("壬 row has a Quanji comparison lead conflict; this profile explicitly selects 梁紫府武")
        return AuxResult(dict(zip(("化祿","化權","化科","化忌"),row)),profile,warnings=tuple(warnings))
    if profile in SIHUA_ALTERNATIVES:
        if not allow_unverified: raise RuntimeError("alternative Sihua profile blocked unless allow_unverified=True")
        row=SIHUA_ALTERNATIVES[profile].get(year_stem,SIHUA_QUANSHU[year_stem])
        return AuxResult(dict(zip(("化祿","化權","化科","化忌"),row)),profile,warnings=("unverified/conflicted alternative profile",))
    raise ValueError("unknown Sihua profile")


def auxiliary_snapshot(*, year_stem:str, year_branch:str, lunar_month:int, hour_branch:str, bureau:int, sex:str, sihua_profile:str="QUANSHU_WIKISOURCE_CURRENT")->AuxResult:
    parts={}
    for fn,args in (
        (wenchang_wenqu,(hour_branch,)),
        (zuofu_youbi,(lunar_month,)),
        (tianma,(year_branch,)),
        (lucun_yang_tuo,(year_stem,)),
        (dikong_dijie,(hour_branch,)),
        (tianxing_tianyao,(lunar_month,)),
        (longchi_fengge,(year_branch,)),
        (taifu_fenggao,(hour_branch,)),
        (hongluan_tianxi,(year_branch,)),
    ):
        parts.update(fn(*args).value)
    parts["四化"]=sihua(year_stem,profile=sihua_profile).value
    parts["長生十二神"]=changsheng_cycle(bureau,sex=sex).value
    return AuxResult(parts,profile_id=f"{PROFILE_ID}+{sihua_profile}")
