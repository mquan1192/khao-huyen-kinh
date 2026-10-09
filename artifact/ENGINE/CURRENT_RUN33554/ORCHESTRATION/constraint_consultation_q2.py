from __future__ import annotations
from pathlib import Path
import importlib.util, sys

ROOT = Path(__file__).resolve().parents[2]
PROFILE = "LR_Q_Q2_CONSTRAINT_AWARE_CONSULTATION_V1"
ALIASES = {
    "DATE": "AUSPICIOUS_DATE", "TRACH_NHAT": "AUSPICIOUS_DATE", "AUSPICIOUS_DATE": "AUSPICIOUS_DATE",
    "FENGSHUI": "FENGSHUI", "FENG_SHUI": "FENGSHUI",
    "DESTINY": "PERSONAL_DESTINY", "PERSONAL_DESTINY": "PERSONAL_DESTINY",
    "QUESTION": "QUESTION_DIVINATION", "DIVINATION": "QUESTION_DIVINATION", "QUESTION_DIVINATION": "QUESTION_DIVINATION",
}
SENSITIVE = {"birth_datetime", "birth_place", "address", "exact_address", "floorplan_raw", "question", "name", "phone", "email"}


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


Q1 = _load("q2_q1_consult", ROOT / "CURRENT_RUN33254/ORCHESTRATION/consultation_personalization_q1.py")
DATE = _load("q2_date", ROOT / "CURRENT_RUN33554/ORCHESTRATION/auspicious_constraints_q2.py")
FS = _load("q2_fs", ROOT / "CURRENT_RUN33554/ORCHESTRATION/fengshui_bounded_q2.py")
CONFLICT = _load("q2_conflict", ROOT / "CURRENT_RUN30854/ORCHESTRATION/cross_domain_conflict_n2.py")


def _norm(goals) -> list[str]:
    out = []
    for goal in goals or []:
        lane = ALIASES.get(str(goal).upper().strip(), str(goal).upper().strip())
        if lane not in out:
            out.append(lane)
    return out


def _redact(value):
    if isinstance(value, dict):
        return {k: ("[REDACTED]" if k in SENSITIVE else _redact(v)) for k, v in value.items()}
    if isinstance(value, list):
        return [_redact(v) for v in value]
    return value


def build(goals, payload: dict, *, findings=None, mode: str = "CONCISE") -> dict:
    payload = payload or {}
    lanes = _norm(goals)
    if not lanes:
        return {"state": "INTENT_REQUIRED", "profile": PROFILE, "lanes": []}

    outputs = {}
    if "AUSPICIOUS_DATE" in lanes:
        outputs["AUSPICIOUS_DATE"] = DATE.plan(payload.get("auspicious_date") or payload)
    if "FENGSHUI" in lanes:
        outputs["FENGSHUI"] = FS.advise(payload.get("fengshui") or payload)

    q1_lanes = [x for x in lanes if x in {"PERSONAL_DESTINY", "QUESTION_DIVINATION"}]
    if q1_lanes:
        q1_payload = payload.get("personal") or payload
        q1 = Q1.build(q1_lanes, q1_payload, mode="AUDIT" if mode == "AUDIT" else "CONCISE")
        for lane in q1_lanes:
            if lane in q1.get("outputs", {}):
                outputs[lane] = q1["outputs"][lane]

    unsupported = [x for x in lanes if x not in {"AUSPICIOUS_DATE", "FENGSHUI", "PERSONAL_DESTINY", "QUESTION_DIVINATION"}]
    if unsupported:
        outputs["UNSUPPORTED"] = {"state": "UNSUPPORTED_LANES", "lanes": unsupported}

    blocking_prefixes = ("MISSING_", "INVALID_", "BLOCKED_", "AUSPICIOUS_REVIEW_REQUIRED", "INSUFFICIENT_", "INPUT_UNCERTAINTY_")
    blocking = {k: v.get("state") for k, v in outputs.items() if str(v.get("state", "")).startswith(blocking_prefixes)}
    conflicts = CONFLICT.preserve(findings or [])
    trace = None
    if mode == "AUDIT":
        trace = {
            "lanes": lanes,
            "payload": _redact(payload),
            "outputs_state": {k: v.get("state") for k, v in outputs.items()},
            "raw_personal_inputs_persisted": False,
            "exact_site_address_persisted": False,
        }

    return {
        "state": "CONSULTATION_REVIEW_REQUIRED" if blocking else "CONSTRAINT_AWARE_CONSULTATION_READY",
        "profile": PROFILE,
        "lanes": lanes,
        "outputs": outputs,
        "blocking": blocking,
        "conflicts": conflicts,
        "majority_vote": False,
        "cross_profile_merge": False,
        "auto_execute": False,
        "guaranteed_outcomes": False,
        "raw_personal_inputs_persisted": False,
        "exact_site_address_persisted": False,
        "privacy_policy": "MINIMIZE_REDACT_AND_DO_NOT_PERSIST_RAW_BY_DEFAULT",
        "trace": trace,
        "mode": mode,
    }
