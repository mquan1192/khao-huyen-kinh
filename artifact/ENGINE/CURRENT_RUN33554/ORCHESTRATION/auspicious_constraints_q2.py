from __future__ import annotations
from pathlib import Path
import importlib.util, sys

ROOT = Path(__file__).resolve().parents[2]
PROFILE = "LR_Q_Q2_AUSPICIOUS_PERSON_SITE_V1"


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


P2 = _load("q2_operator_closure", ROOT / "CURRENT_RUN32654/ORCHESTRATION/operator_closure_p2.py")


def _missing(payload: dict, fields: tuple[str, ...]) -> list[str]:
    return [k for k in fields if payload.get(k) in (None, "")]


def plan(payload: dict) -> dict:
    """Constraint-aware future-date planning over the existing J3 operator only.

    This wrapper does not add a new traditional rule. It exposes person/site/user
    constraint blocking explicitly and preserves the partial hour-source boundary.
    """
    payload = payload or {}
    missing = _missing(payload, ("start_date", "end_date", "action"))
    if missing:
        return {"state": "MISSING_INPUT", "missing": missing, "profile": PROFILE}

    if payload.get("request_partner_age_shortcut"):
        return {
            "state": "BLOCKED_UNSUPPORTED_PARTNER_AGE_SHORTCUT",
            "profile": PROFILE,
            "partner_age_shortcut_supported": False,
        }

    user_constraints = dict(payload.get("user_constraints") or {})
    result = P2.date_hour({
        "start_date": payload["start_date"],
        "end_date": payload["end_date"],
        "action": payload["action"],
        "timezone": payload.get("timezone", "Asia/Ho_Chi_Minh"),
        "user_constraints": user_constraints,
        "people": payload.get("people") or [],
        "site": payload.get("site"),
    })

    # P2's date_hour forwards user constraints but its adapter predates explicit
    # people/site forwarding. Call the safe P1 gate directly when personalization
    # inputs are present so J3 gets the exact supported fields.
    if payload.get("people") or payload.get("site") is not None:
        p1 = _load("q2_p1_safe", ROOT / "CURRENT_RUN32354/ORCHESTRATION/practical_source_operator_gate_p1.py")
        result = p1.search_dates_safe(
            start_date=payload["start_date"],
            end_date=payload["end_date"],
            action=payload["action"],
            timezone_name=payload.get("timezone", "Asia/Ho_Chi_Minh"),
            people=payload.get("people") or [],
            site=payload.get("site"),
            user_constraints=user_constraints,
            top_n=int(payload.get("top_n", 5)),
        )

    strict = result.get("strict_candidates", [])
    review = result.get("review_required", [])
    blockers = []
    for row in review:
        for reason in row.get("review_reasons", []):
            if reason not in blockers:
                blockers.append(reason)

    require_verified = bool(user_constraints.get("require_verified_hour_table"))
    state = "AUSPICIOUS_CONSTRAINT_PLAN_READY" if strict else "AUSPICIOUS_REVIEW_REQUIRED"
    return {
        "state": state,
        "profile": PROFILE,
        "operator_profile": result.get("profile"),
        "action": payload["action"],
        "result": result,
        "strict_candidate_count": len(strict),
        "review_reasons": blockers,
        "person_site_constraints_applied": bool(payload.get("people") or payload.get("site") is not None),
        "verified_hour_table_required": require_verified,
        "missing_hour_cells_interpolated": False,
        "historical_calendar_fallback_allowed": False,
        "partner_age_shortcut_supported": False,
        "ranking_claim": "FORMAL_ORDERING_NOT_PROBABILITY",
        "probability": None,
        "guaranteed_outcome": False,
        "claim_boundary": "EXISTING_PROFILE_SPECIFIC_TRADITIONAL_RULES_PLUS_FORMAL_USER_CONSTRAINTS_NOT_EMPIRICAL_FORECAST",
    }
