from __future__ import annotations
from pathlib import Path
import importlib.util
import yaml

ROOT = Path(__file__).resolve().parents[2]


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


HOUR = _load("p1_hour_table", ROOT / "CURRENT_RUN26904/TRACH_NHAT/hour_table_j1.py")
SEARCH = _load("p1_planner_search", ROOT / "CURRENT_RUN27454/TRACH_NHAT/planner_search_j3.py")
COMPAT = _load("p1_compat", ROOT / "CURRENT_RUN27204/TRACH_NHAT/compatibility_envelope_j2.py")

CAP = yaml.safe_load((ROOT / "CURRENT_RUN32054/REGISTRIES/CAPABILITY_MATRIX_V6_RUN32054.yaml").read_text(encoding="utf-8"))
HOUR_CLOSURE = yaml.safe_load((ROOT / "CURRENT_RUN26954/REGISTRIES/J1_CLOSURE_RUN26954.yaml").read_text(encoding="utf-8"))
PERSON_PROFILE = yaml.safe_load((ROOT / "CURRENT_RUN27004/REGISTRIES/J2_PERSON_SITE_SOURCE_PROFILE.yaml").read_text(encoding="utf-8"))


def audit() -> dict:
    """Return practical operator readiness without upgrading unresolved evidence."""
    return {
        "state": "PRACTICAL_BOUNDARY_CLOSED_SOURCE_DEBT_PRESERVED",
        "hour_layer": {
            "state": "PARTIAL_SOURCE_TABLE",
            "verified_complete_days": HOUR_CLOSURE["coverage"]["verified_complete_days"],
            "verified_cells": HOUR_CLOSURE["coverage"]["verified_cells"],
            "expected_days": HOUR_CLOSURE["coverage"]["expected_days"],
            "expected_cells": HOUR_CLOSURE["coverage"]["expected_cells"],
            "full_60_day_hour_table_executable": False,
            "missing_cells_interpolated": False,
            "bounded_fallback_is_source_table": False,
        },
        "auspicious_date": {
            "modern_future_profile_usable": CAP["capabilities"]["trach_nhat_future"]["usable"],
            "historical_calendar_fallback_allowed": False,
        },
        "marriage": {
            "partner_age_shortcut_supported": False,
            "profile_exclusion_present": "男女合婚_SHORTCUT" in PERSON_PROFILE["explicit_exclusions"],
        },
        "operator_readiness": {
            "trach_nhat_future": True,
            "ziwei": True,
            "bazi": True,
            "liuyao": True,
            "meihua": True,
            "feng_shui_bat_trach": True,
            "feng_shui_san_he": False,
            "feng_shui_xuan_kong": False,
            "historical_vietnam_calendar": False,
            "sequence_intelligence": True,
        },
        "claim_firewall": {
            "source_indexed_implies_executable": False,
            "software_test_pass_implies_empirical_validation": False,
            "formal_model_implies_traditional_rule": False,
        },
    }


def select_hours_safe(day_ganzhi: str, day_branch: str | None = None, *, require_source_table: bool = False, top_n: int = 4) -> dict:
    """Fail closed when source-table evidence is required; otherwise allow a labeled formal fallback."""
    result = HOUR.select_hours(
        day_ganzhi,
        day_branch,
        top_n=top_n,
        allow_bounded_fallback=bool(day_branch) and not require_source_table,
    )
    if require_source_table and result["selection_state"] != "SOURCE_TABLE_READY":
        return {
            "selection_state": "BLOCKED_SOURCE_TABLE_REQUIRED",
            "source_state": result["selection_state"],
            "fallback_used": False,
            "full_hour_table_claim": False,
            "missing_cells_interpolated": False,
        }
    result.setdefault("full_hour_table_claim", False)
    result["missing_cells_interpolated"] = False
    return result


def search_dates_safe(**kwargs) -> dict:
    """Modern future-date search only. Historical Vietnamese calendar is never a silent fallback."""
    result = SEARCH.PlannerSearchJ3().search(**kwargs)
    if result.get("historical_calendar_used") is not False:
        raise RuntimeError("historical calendar fallback contract violated")
    result["historical_calendar_fallback_allowed"] = False
    return result


def marriage_filter_safe(*, action: str = "嫁娶", generic_calendar_state=None, persons=None, site=None, selection_pillars=None) -> dict:
    """Apply only the named person-time/site profile; never synthesize spouse-age matching."""
    result = COMPAT.evaluate(
        action=action,
        generic_calendar_state=generic_calendar_state or {},
        persons=persons or [],
        site=site,
        selection_pillars=selection_pillars or {},
    )
    if result.get("marriage_partner_matching_used") is not False:
        raise RuntimeError("unsupported marriage shortcut activated")
    result["partner_age_shortcut_supported"] = False
    return result


def executable(capability: str) -> bool:
    return bool(audit()["operator_readiness"].get(capability, False))
