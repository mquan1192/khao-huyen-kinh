from __future__ import annotations
from pathlib import Path
import importlib.util, sys

ROOT = Path(__file__).resolve().parents[2]
PROFILE = "LR_Q_Q2_BOUNDED_FENGSHUI_CONSULTATION_V1"


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


P2 = _load("q2_fs_operator", ROOT / "CURRENT_RUN32654/ORCHESTRATION/operator_closure_p2.py")
RES = _load("q2_resident", ROOT / "CURRENT_RUN23554/FENGSHUI/resident_profile_f2.py")
PLAN = _load("q2_action_plan", ROOT / "CURRENT_RUN30854/ORCHESTRATION/countermeasure_planner_n2.py")


def _action_envelope(actions: list[dict]) -> list[dict]:
    """Translate existing advisory outputs into claim-gated action envelopes.

    Risk/cost are deliberately not fabricated. They default to conservative
    practical placeholders only for ordering when the caller explicitly supplies
    executable candidate_actions; source-derived advisor actions remain advisory.
    """
    out = []
    for a in actions:
        out.append({
            "action": a.get("type"),
            "target": a.get("zone_type"),
            "direction": a.get("direction"),
            "traditional_reason": a.get("traditional_reason") or a.get("traditional_intent"),
            "evidence_class": "TRADITIONAL_RULE",
            "profile_or_source": "XIEJI_DA_YOU_NIAN_L1",
            "advisory_only": True,
            "guaranteed_outcome": False,
        })
    return out


def advise(payload: dict) -> dict:
    payload = payload or {}
    family = str(payload.get("family", "")).upper().strip()
    if not family:
        return {"state": "MISSING_FAMILY", "profile": PROFILE}

    resident = RES.resident(payload.get("resident") or {})
    raw = P2.fengshui(payload)
    state = raw.get("state", "BLOCKED")

    if family != "BAT_TRACH":
        return {
            "state": state,
            "profile": PROFILE,
            "family": family,
            "result": raw,
            "resident_context": resident,
            "bounded_execution": False,
            "auto_execute": False,
            "countermeasure_synthesis": False,
            "minggua_computed": False,
            "guaranteed_outcome": False,
            "claim_boundary": "PRESERVE_EXISTING_FAMILY_BOUNDARY_NO_PROFILE_INVENTION",
        }

    advisory_actions = _action_envelope(raw.get("actions", [])) if state == "BOUNDED_FENGSHUI_V2_L1" else []
    caller_actions = payload.get("candidate_actions") or []
    action_plan = PLAN.plan(caller_actions) if caller_actions else {
        "state": "ADVISORY_ONLY_NO_EXECUTION_CANDIDATES",
        "accepted": [],
        "blocked": [],
        "guaranteed_outcomes": False,
    }
    return {
        "state": "BOUNDED_FENGSHUI_CONSULTATION_READY" if state == "BOUNDED_FENGSHUI_V2_L1" else state,
        "profile": PROFILE,
        "family": family,
        "result": raw,
        "resident_context": resident,
        "resident_changes_diagnosis": False,
        "minggua_computed": False,
        "advisory_actions": advisory_actions,
        "action_plan": action_plan,
        "bounded_execution": state == "BOUNDED_FENGSHUI_V2_L1",
        "auto_execute": False,
        "countermeasure_synthesis": bool(advisory_actions),
        "guaranteed_outcome": False,
        "claim_boundary": "BOUNDED_BAT_TRACH_TRADITIONAL_ADVISORY_WITH_PRACTICAL_EXECUTION_GATE_NOT_CAUSAL_CLAIM",
    }
