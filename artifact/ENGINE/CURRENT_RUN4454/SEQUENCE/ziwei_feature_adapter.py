"""Profile-preserving Ziwei -> symbolic feature adapter, Run4405-4454."""
from __future__ import annotations
from typing import Mapping


def ziwei_symbolic_features(*, main_star_result, aux_result=None, prefix:str="ZW") -> dict:
    """Convert already-computed traditional outputs into categorical features.

    This adapter performs no divinatory interpretation and emits no probability.
    """
    if getattr(main_star_result,"epistemic_class",None) != "TRADITIONAL_RULE":
        raise ValueError("main_star_result must preserve TRADITIONAL_RULE class")
    value=main_star_result.value
    stars=value["stars"]
    out={f"{prefix}.PROFILE":main_star_result.profile_id,
         f"{prefix}.ZIWEI_BRANCH":value["ziwei_branch"],
         f"{prefix}.TIANFU_BRANCH":value["tianfu_branch"]}
    for star,branch in sorted(stars.items()):
        out[f"{prefix}.STAR.{star}.BRANCH"]=branch
    if aux_result is not None:
        if getattr(aux_result,"epistemic_class",None) != "TRADITIONAL_RULE":
            raise ValueError("aux_result must preserve TRADITIONAL_RULE class")
        out[f"{prefix}.AUX_PROFILE"]=aux_result.profile_id
        for k,v in sorted(aux_result.value.items()):
            if k=="四化":
                for trans,star in sorted(v.items()): out[f"{prefix}.SIHUA.{trans}"]=star
            elif k=="長生十二神":
                # stage -> branch, retained as categorical traditional features
                for stage,branch in sorted(v.items()): out[f"{prefix}.CHANGSHENG.{stage}"]=branch
            else:
                out[f"{prefix}.AUX.{k}"]=v
    if any("PROB" in k.upper() for k in out):
        raise AssertionError("symbolic adapter may not emit probability-labelled fields")
    return out
