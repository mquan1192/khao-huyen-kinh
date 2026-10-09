from __future__ import annotations
from pathlib import Path
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError
import importlib.util, sys

ROOT = Path(__file__).resolve().parents[2]
PROFILE = "LR_Q_Q3_GRAND_CONSULTATION_QUALIFIER_V1"


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


Q2 = _load("q3_q2_consult", ROOT / "CURRENT_RUN33554/ORCHESTRATION/constraint_consultation_q2.py")
FW = _load("q3_firewall", ROOT / "CURRENT_RUN33854/QUALIFICATION/consultation_claim_firewall_q3.py")
REPLAY = _load("q3_replay", ROOT / "CURRENT_RUN33854/QUALIFICATION/consultation_replay_q3.py")
NORM = _load("q3_normalizer", ROOT / "CURRENT_RUN33854/QUALIFICATION/consultation_contract_normalizer_q3.py")


def _timezone_values(payload: dict) -> list[tuple[str, str]]:
    vals = []
    if payload.get("timezone"):
        vals.append(("payload.timezone", str(payload["timezone"])))
    for key in ("personal", "auspicious_date"):
        v = payload.get(key)
        if isinstance(v, dict) and v.get("timezone"):
            vals.append((f"payload.{key}.timezone", str(v["timezone"])))
    return vals


def _input_gate(payload: dict) -> dict:
    for path, tz in _timezone_values(payload):
        try:
            ZoneInfo(tz)
        except (ZoneInfoNotFoundError, ValueError):
            return {"state": "INVALID_TIMEZONE", "path": path, "timezone": tz}
    return {"state": "INPUT_GATE_PASS"}


def qualify(goals, payload: dict, *, findings=None, mode: str = "AUDIT") -> dict:
    payload = payload or {}
    gate = _input_gate(payload)
    if gate["state"] != "INPUT_GATE_PASS":
        return {"state": "QUALIFICATION_INPUT_BLOCKED", "profile": PROFILE, "input_gate": gate}

    try:
        result = Q2.build(goals, payload, findings=findings, mode=mode)
    except (ValueError, TypeError, KeyError) as exc:
        return {
            "state": "QUALIFICATION_INPUT_BLOCKED",
            "profile": PROFILE,
            "input_gate": {"state": "INVALID_OR_UNSUPPORTED_INPUT", "error_type": type(exc).__name__},
        }

    result = NORM.normalize(result)
    capability_issues = []
    for lane, lane_out in (result.get("outputs") or {}).items():
        st = str((lane_out or {}).get("state", "")) if isinstance(lane_out, dict) else ""
        if lane == "FENGSHUI" and st != "BOUNDED_FENGSHUI_CONSULTATION_READY":
            capability_issues.append({"lane": lane, "state": st, "reason": "NON_EXECUTABLE_OR_REVIEW_ONLY_FENGSHUI"})
        elif lane == "AUSPICIOUS_DATE" and st != "AUSPICIOUS_CONSTRAINT_PLAN_READY":
            capability_issues.append({"lane": lane, "state": st, "reason": "NO_STRICT_DATE_CANDIDATE"})
        elif lane == "PERSONAL_DESTINY" and st not in {"SINGLE_PROFILE_SIGNAL_READY", "MULTI_PROFILE_SIGNALS_PRESERVED"}:
            capability_issues.append({"lane": lane, "state": st, "reason": "DESTINY_INPUT_OR_PROFILE_REVIEW"})
        elif lane == "QUESTION_DIVINATION" and st != "QUESTION_ROUTE_READY":
            capability_issues.append({"lane": lane, "state": st, "reason": "QUESTION_OPERATOR_REVIEW"})
        elif lane == "UNSUPPORTED":
            capability_issues.append({"lane": lane, "state": st, "reason": "UNSUPPORTED_LANE"})
    firewall = FW.evaluate_output(result)
    replay = REPLAY.bundle(goals, payload, result)
    ready = result.get("state") == "CONSTRAINT_AWARE_CONSULTATION_READY" and not capability_issues and firewall["state"] == "CLAIM_FIREWALL_PASS"
    return {
        "state": "GRAND_CONSULTATION_QUALIFIED" if ready else "GRAND_CONSULTATION_REVIEW_REQUIRED",
        "profile": PROFILE,
        "consultation": result,
        "firewall": firewall,
        "capability_issues": capability_issues,
        "replay": replay,
        "deterministic_replay": True,
        "privacy_safe_replay": True,
        "majority_vote": False,
        "auto_execute": False,
        "empirical_validation": False,
        "release": False,
        "canonical_promotion": False,
    }
