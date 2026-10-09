from __future__ import annotations
from pathlib import Path
import importlib.util
import sys

ROOT = Path(__file__).resolve().parents[2]


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


LEGACY = _load("q1_legacy_consult", ROOT / "CURRENT_RUN31154/ORCHESTRATION/consultation_session_n3.py")
DESTINY = _load("q1_destiny_synth", ROOT / "CURRENT_RUN33254/ORCHESTRATION/destiny_timing_synthesis_q1.py")
LIUYAO = _load("q1_liuyao_router", ROOT / "CURRENT_RUN33254/ORCHESTRATION/liuyao_question_router_q1.py")
CTX = _load("q1_context", ROOT / "CURRENT_RUN33254/ORCHESTRATION/personal_context_q1.py")
PROFILE = "LR_Q_Q1_PERSONALIZED_CONSULTATION_V1"
ALIASES = {
    "DESTINY": "PERSONAL_DESTINY",
    "PERSONAL_DESTINY": "PERSONAL_DESTINY",
    "DIVINATION": "QUESTION_DIVINATION",
    "QUESTION": "QUESTION_DIVINATION",
    "QUESTION_DIVINATION": "QUESTION_DIVINATION",
}


def _norm(goals) -> list[str]:
    out = []
    for goal in goals or []:
        lane = ALIASES.get(str(goal).upper().strip(), str(goal).upper().strip())
        if lane not in out:
            out.append(lane)
    return out


def build(goals, payload: dict, *, mode: str = "CONCISE") -> dict:
    payload = payload or {}
    lanes = _norm(goals)
    if not lanes:
        return {"state": "INTENT_REQUIRED", "profile": PROFILE, "lanes": []}

    outputs = {}
    unsupported = [x for x in lanes if x not in {"PERSONAL_DESTINY", "QUESTION_DIVINATION"}]
    if unsupported:
        # Preserve legacy generic routing rather than silently expanding Q1 scope.
        generic = LEGACY.build(unsupported, payload, mode="AUDIT" if mode == "AUDIT" else "CONCISE")
        outputs["LEGACY_GENERIC"] = generic

    if "PERSONAL_DESTINY" in lanes:
        outputs["PERSONAL_DESTINY"] = DESTINY.synthesize(payload)
    if "QUESTION_DIVINATION" in lanes:
        outputs["QUESTION_DIVINATION"] = LIUYAO.route(payload)

    blocking = {
        k: v.get("state") for k, v in outputs.items()
        if str(v.get("state", "")).startswith(("MISSING_", "INVALID_", "INSUFFICIENT_", "INPUT_UNCERTAINTY_", "USEFUL_KIN_REQUIRED_"))
    }
    trace = None
    if mode == "AUDIT":
        trace = {
            "lanes": lanes,
            "payload": CTX.redact(payload),
            "raw_personal_inputs_persisted": False,
            "question_text_persisted": False,
        }
    return {
        "state": "CONSULTATION_INPUT_REVIEW_REQUIRED" if blocking else "PERSONALIZED_CONSULTATION_READY",
        "profile": PROFILE,
        "lanes": lanes,
        "outputs": outputs,
        "blocking": blocking,
        "majority_vote": False,
        "cross_profile_merge": False,
        "guaranteed_outcomes": False,
        "raw_personal_inputs_persisted": False,
        "privacy_policy": "MINIMIZE_AND_REDACT_BY_DEFAULT",
        "trace": trace,
        "mode": mode,
    }
