"""LR-T/T1 source-backed operator materialization gateway.

Only capabilities already permitted by verified source/profile gates are exposed.
Unresolved debts remain fail-closed. This gateway is operational routing, not a
claim of historical identity, universal tradition, or empirical efficacy.
"""
from __future__ import annotations
from pathlib import Path
import importlib.util

ROOT = Path(__file__).resolve().parents[2]

def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    assert spec and spec.loader
    spec.loader.exec_module(mod)
    return mod

S3 = _load("khk_s3_fengshui", ROOT / "CURRENT_RUN35654/SOURCE_EVIDENCE/fengshui_profile_recovery_s3.py")
J1 = _load("khk_j1_hour_table", ROOT / "CURRENT_RUN26904/TRACH_NHAT/hour_table_j1.py")

DEBTS = {
    "san_he": "SAN_HE_EXECUTABLE_PROFILE",
    "xuan_kong": "XUAN_KONG_EPOCH_FLYING_STAR",
    "trach_nhat_hour": "TRACH_NHAT_FULL_60_DAY_HOUR_TABLE",
    "historical_calendar": "CALENDAR_TABLE_BYTES",
    "ziwei_jielan_1581": "JIELAN_1581_DIRECT_PRIMARY",
    "sequence": "REAL_IMMUTABLE_SEQUENCE_DATASET",
}


def _envelope(domain: str, operation: str, payload: dict, *, claim_class: str,
              operator_scope: str, executable: bool, advisory: bool = False) -> dict:
    out = dict(payload)
    out.update({
        "domain": domain,
        "operation": operation,
        "debt_id": DEBTS[domain],
        "claim_class": claim_class,
        "operator_scope": operator_scope,
        "operator_executable": bool(executable),
        "advisory_executable": bool(advisory),
        "source_indexed_implies_operator": False,
        "historical_identity_claim": False,
        "empirical_claim": False,
        "release": False,
        "canonical_promotion": False,
    })
    return out


def route(request: dict) -> dict:
    request = dict(request or {})
    domain = str(request.get("domain") or "").strip().lower()
    op = str(request.get("operation") or "").strip().lower()
    if domain not in DEBTS:
        return {
            "state": "BLOCKED_UNKNOWN_DOMAIN",
            "domain": domain,
            "operation": op,
            "operator_executable": False,
            "empirical_claim": False,
        }

    if domain == "san_he":
        if op == "classify":
            r = S3.sanhe_classify(str(request.get("stem") or ""), str(request.get("branch") or ""))
            ok = r.get("state") == "SOURCE_BACKED_BOUNDED_CLASSIFIER"
            return _envelope(domain, op, r,
                claim_class="TRADITIONAL_RULE_REPRODUCIBLE",
                operator_scope="SIKU_QINGNANG_BOUNDED_TRINE_ROTATION_CLASSIFIER",
                executable=ok, advisory=False)
        gate = S3.sanhe_advisory_gate(op or "UNSPECIFIED")
        return _envelope(domain, op, gate,
            claim_class="SOURCE_PROFILE_CONFLICT",
            operator_scope="REVIEW_ONLY_SAN_HE_ADVISORY",
            executable=False, advisory=False)

    if domain == "xuan_kong":
        if op == "period_semantic":
            r = S3.xuan_kong_period_semantic(request.get("period"))
            ok = r.get("state") == "SOURCE_SPECIFIC_TEMPORAL_SEMANTIC"
            return _envelope(domain, op, r,
                claim_class="SOURCE_SPECIFIC_SEMANTIC_CLAIM",
                operator_scope="MATAIQING_DILIBIANHUO_TEMPORAL_SEMANTICS",
                executable=ok, advisory=False)
        r = S3.xuan_kong_route_year(request.get("year"),
                                    epoch_anchor=request.get("epoch_anchor"),
                                    operator_profile=request.get("operator_profile"))
        return _envelope(domain, op, r,
            claim_class="BLOCKED_INCOMPLETE_OPERATOR_PROFILE",
            operator_scope="NO_YEAR_ROUTER_NO_FLYING_STAR_GRID",
            executable=False, advisory=False)

    if domain == "trach_nhat_hour":
        day = str(request.get("day_ganzhi") or "")
        if op == "source_day":
            r = J1.source_table_day(day)
            ok = r.get("state") == "SOURCE_TABLE_READY"
            return _envelope(domain, op, r,
                claim_class="TRADITIONAL_SOURCE_TABLE_SUBSET" if ok else "SOURCE_QA_BLOCKED",
                operator_scope="VERIFIED_4_DAY_48_CELL_SUBSET_ONLY",
                executable=ok, advisory=False)
        if op == "select_hours":
            r = J1.select_hours(day, request.get("day_branch"),
                                top_n=int(request.get("top_n", 4)),
                                allow_bounded_fallback=bool(request.get("allow_bounded_fallback", False)))
            state = r.get("selection_state")
            ok = state in {"SOURCE_TABLE_READY", "BOUNDED_RELATION_FALLBACK"}
            claim = "TRADITIONAL_SOURCE_TABLE_SUBSET" if state == "SOURCE_TABLE_READY" else (
                "FORMAL_BOUNDED_FALLBACK" if state == "BOUNDED_RELATION_FALLBACK" else "SOURCE_QA_BLOCKED")
            return _envelope(domain, op, r, claim_class=claim,
                operator_scope="VERIFIED_SUBSET_OR_EXPLICIT_FORMAL_FALLBACK",
                executable=ok, advisory=False)
        return _envelope(domain, op, {"state": "BLOCKED_UNKNOWN_OPERATION"},
            claim_class="SOURCE_QA_BLOCKED", operator_scope="NO_FULL_60_DAY_TABLE",
            executable=False, advisory=False)

    if domain == "historical_calendar":
        return _envelope(domain, op, {
            "state": "BLOCKED_TARGET_CALENDAR_BYTES_MISSING",
            "modern_astronomy_fallback": False,
            "cross_period_substitution": False,
        }, claim_class="BLOCKED_MISSING_TARGET_WITNESS",
           operator_scope="NO_HISTORICAL_CALENDAR_EXECUTION", executable=False)

    if domain == "ziwei_jielan_1581":
        return _envelope(domain, op, {
            "state": "BLOCKED_DIRECT_PRIMARY_ACCESS_RESTRICTED",
            "locator_only": True,
            "technical_operator_promotion": False,
        }, claim_class="LOCATOR_ONLY_NOT_RULE_BODY",
           operator_scope="NO_JIELAN_1581_TECHNICAL_PROMOTION", executable=False)

    # sequence
    return _envelope(domain, op, {
        "state": "BLOCKED_NO_REAL_IMMUTABLE_DATASET",
        "computational_rehearsal_allowed": True,
        "prospective_empirical_promotion": False,
    }, claim_class="COMPUTATIONAL_ONLY_NO_EMPIRICAL_BASIS",
       operator_scope="NO_EMPIRICAL_FORECAST_EXECUTION", executable=False)


def t1_capability_summary() -> dict:
    return {
        "san_he_bounded_classifier": True,
        "san_he_full_advisory": False,
        "xuan_kong_temporal_semantics": True,
        "xuan_kong_year_router": False,
        "trach_nhat_verified_subset": True,
        "trach_nhat_full_60_day_table": False,
        "historical_calendar": False,
        "jielan_1581_operator_promotion": False,
        "sequence_empirical_forecast": False,
        "resolved_full_debt_count": 0,
        "unresolved_debt_count": 6,
    }
