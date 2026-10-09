"""End-to-end Ziwei natal construction envelope — Run4505-4554 candidate."""
from __future__ import annotations
from dataclasses import dataclass
from typing import Mapping, Tuple

# Imported from prior immutable candidate layers at runtime.
from ziwei_birth_input import current_core_arguments
from ziwei_core import ming_shen_palaces, twelve_palaces, five_element_bureau
from ziwei_natal_core import main_stars_from_bureau_day
from ziwei_auxiliary import auxiliary_snapshot, wenchang_wenqu, tianma, lucun_yang_tuo, dikong_dijie, longchi_fengge, taifu_fenggao, hongluan_tianxi, sihua, changsheng_cycle

NATAL_PROFILE_ID="ZIWEI_NATAL_ENVELOPE_PHASEB_V1"

@dataclass(frozen=True)
class NatalChartResult:
    value: Mapping[str,object]
    profile_id: str=NATAL_PROFILE_ID
    epistemic_class: str="TRADITIONAL_RULE"
    warnings: Tuple[str,...]=()


def build_natal_chart(birth, *, sihua_profile:str="QUANSHU_WIKISOURCE_CURRENT")->NatalChartResult:
    args=current_core_arguments(birth)  # blocks unresolved calendar state
    ms=ming_shen_palaces(args["lunar_month"],args["hour_branch"],is_leap=args["is_leap_month"])
    ming=ms.value["命"]
    pal=twelve_palaces(ming)
    bureau=five_element_bureau(args["year_stem"],ming)
    bnum=bureau.value["bureau"]
    main=main_stars_from_bureau_day(bnum,args["lunar_day"])

    warnings=list(args["provenance_warnings"])+list(ms.warnings)+list(pal.warnings)+list(bureau.warnings)+list(main.warnings)
    aux_status="RESOLVED"
    if args["is_leap_month"]:
        # The accessible transcription explicitly gives following-month handling for 身命,
        # but that is not silently propagated to all month-dependent auxiliary stars.
        aux_status="PARTIAL_BLOCKED_LEAP_MONTH_AUX_PROFILE"
        year_hour_aux={}
        for fn,fnargs in (
            (wenchang_wenqu,(args["hour_branch"],)),(tianma,(args["year_branch"],)),
            (lucun_yang_tuo,(args["year_stem"],)),(dikong_dijie,(args["hour_branch"],)),
            (longchi_fengge,(args["year_branch"],)),(taifu_fenggao,(args["hour_branch"],)),
            (hongluan_tianxi,(args["year_branch"],)),
        ):
            year_hour_aux.update(fn(*fnargs).value)
        year_hour_aux["四化"]=sihua(args["year_stem"],profile=sihua_profile).value
        year_hour_aux["長生十二神"]=changsheng_cycle(bnum,sex=args["sex"]).value
        aux={"status":aux_status,"resolved":year_hour_aux,"unresolved":["左輔右弼","天刑天姚"],
             "reason":"leap-month handling not established for these month-dependent auxiliary operators"}
        warnings.append("leap month: month-dependent auxiliary stars left unresolved; 身命 following-month rule is not generalized")
        aux_profile=f"PARTIAL_AUX+{sihua_profile}"
    else:
        a=auxiliary_snapshot(year_stem=args["year_stem"],year_branch=args["year_branch"],lunar_month=args["lunar_month"],
                             hour_branch=args["hour_branch"],bureau=bnum,sex=args["sex"],sihua_profile=sihua_profile)
        aux={"status":"RESOLVED","resolved":a.value,"unresolved":[]}
        aux_profile=a.profile_id
        warnings.extend(a.warnings)

    state={
        "namespace":"NATAL",
        "birth_input":{"civil_datetime":birth.civil_datetime,"timezone_name":birth.timezone_name,
                       "calendar_resolver_profile":birth.calendar_resolution.resolver_profile_id,
                       "calendar_provenance":birth.calendar_resolution.provenance,
                       "lunar_year":args["year_stem"]+args["year_branch"],"lunar_month":args["lunar_month"],
                       "lunar_day":args["lunar_day"],"is_leap_month":args["is_leap_month"],"hour_branch":args["hour_branch"]},
        "命身":ms.value,
        "十二宮":pal.value,
        "五行局":bureau.value,
        "十四主星":main.value,
        "輔曜神煞四化":aux,
        "profiles":{
            "birth_input":birth.calendar_resolution.resolver_profile_id,
            "命身":ms.profile_id,"十二宮":pal.profile_id,"五行局":bureau.profile_id,
            "十四主星":main.profile_id,"auxiliary":aux_profile,"四化":sihua_profile,
        },
        "epistemic_class":"TRADITIONAL_RULE",
    }
    return NatalChartResult(state,warnings=tuple(dict.fromkeys(warnings)))
