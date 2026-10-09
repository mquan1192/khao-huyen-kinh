"""LR-S/S3 evidence-bounded Feng Shui profile recovery.

This module intentionally separates reproducible source-described classification
from consultation/advisory execution. It does not collapse San He/Xuan Kong
traditions or claim empirical efficacy.
"""
from __future__ import annotations

PROFILE_SANHE = "SIKU_QINGNANG_BOUNDED_CLASSIFIER_S3"
PROFILE_XK = "MATAIQING_DILIBIANHUO_TEMPORAL_ENVELOPE_S3"

TRINES = {
    "WOOD": ("亥", "卯", "未"),
    "FIRE": ("寅", "午", "戌"),
    "METAL": ("巳", "酉", "丑"),
    "WATER": ("申", "子", "辰"),
}
STEM_POLARITY = {**{c: "YANG" for c in "甲丙庚壬"}, **{c: "YIN" for c in "乙丁辛癸"}}
ROTATION = {"YANG": "LEFT", "YIN": "RIGHT"}

# Source-specific claims reported in 地理辨惑. These are preserved as a named
# historical profile and are NOT normalized to modern 20-year flying-star periods.
XK_PERIOD_DURATION = {
    1: 160,
    2: 140,
    3: 120,
    4: 50,
    5: "SPLIT_FIRST_10_XUN_LAST_10_QIAN",
    6: 50,
    7: 60,
    8: 60,
    9: 60,
}


def sanhe_classify(stem: str, branch: str) -> dict:
    if stem not in STEM_POLARITY:
        return {"state": "BLOCKED_UNSUPPORTED_STEM", "profile": PROFILE_SANHE}
    group = next((name for name, members in TRINES.items() if branch in members), None)
    if group is None:
        return {"state": "BLOCKED_UNSUPPORTED_BRANCH", "profile": PROFILE_SANHE}
    polarity = STEM_POLARITY[stem]
    return {
        "state": "SOURCE_BACKED_BOUNDED_CLASSIFIER",
        "profile": PROFILE_SANHE,
        "group": group,
        "stem_polarity": polarity,
        "rotation": ROTATION[polarity],
        "advisory_executable": False,
        "set_facing": False,
        "full_water_method": False,
        "historical_identity_claim": False,
        "empirical_claim": False,
    }


def sanhe_advisory_gate(use_case: str) -> dict:
    use_case = str(use_case or "").upper().strip()
    if use_case in {"TRINE_CLASSIFICATION", "STEM_ROTATION_CLASSIFICATION"}:
        return {
            "state": "BOUNDED_CLASSIFIER_AVAILABLE",
            "profile": PROFILE_SANHE,
            "advisory": False,
            "majority_vote": False,
        }
    return {
        "state": "REVIEW_REQUIRED_PROFILE_CONFLICT",
        "profile": PROFILE_SANHE,
        "requested_use_case": use_case,
        "reason": "SIKU_PROFILE_AND_RUDIYAN_CRITIQUE_MUST_REMAIN_SEPARATE",
        "auto_set_facing": False,
        "majority_vote": False,
    }


def xuan_kong_period_semantic(period: int) -> dict:
    if period not in XK_PERIOD_DURATION:
        return {"state": "BLOCKED_INVALID_PERIOD", "profile": PROFILE_XK}
    return {
        "state": "SOURCE_SPECIFIC_TEMPORAL_SEMANTIC",
        "profile": PROFILE_XK,
        "period": period,
        "duration_claim": XK_PERIOD_DURATION[period],
        "generic_modern_period_equivalence": False,
        "year_router_executable": False,
        "flying_star_grid_executable": False,
        "empirical_claim": False,
    }


def xuan_kong_route_year(year: int, *, epoch_anchor=None, operator_profile=None) -> dict:
    return {
        "state": "BLOCKED_EPOCH_ANCHOR_AND_OPERATOR_PROFILE",
        "profile": PROFILE_XK,
        "year": year,
        "epoch_anchor_supplied": epoch_anchor is not None,
        "operator_profile_supplied": operator_profile is not None,
        "reason": "S3_RECOVERED_TEMPORAL_SEMANTICS_NOT_A_COMPLETE_YEAR_ROUTER",
        "generic_20_year_fallback": False,
        "flying_star_grid_executable": False,
    }


def s3_result() -> dict:
    return {
        "resolved_debt_count": 0,
        "unresolved_debt_count": 6,
        "san_he_full_advisory": False,
        "san_he_bounded_classifier": True,
        "xuan_kong_year_router": False,
        "xuan_kong_temporal_semantics": True,
        "release": False,
        "canonical_promotion": False,
    }
