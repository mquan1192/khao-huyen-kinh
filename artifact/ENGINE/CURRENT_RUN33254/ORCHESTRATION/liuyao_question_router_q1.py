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


P2 = _load("q1_liuyao_p2", ROOT / "CURRENT_RUN32654/ORCHESTRATION/operator_closure_p2.py")
PROFILE = "LR_Q_Q1_LIUYAO_QUESTION_ROUTER_V1"


def route(payload: dict) -> dict:
    payload = payload or {}
    if payload.get("question") in (None, ""):
        return {"state": "MISSING_QUESTION", "profile": PROFILE}

    question_type = str(payload.get("question_type", "UNSPECIFIED")).upper().strip()
    # No source-backed universal mapping from question category -> 用神 is encoded in this artifact.
    if question_type != "UNSPECIFIED" and not payload.get("useful_kin") and payload.get("request_useful_kin", False):
        return {
            "state": "USEFUL_KIN_REQUIRED_NO_AUTO_INFERENCE",
            "profile": PROFILE,
            "question_type": question_type,
            "auto_useful_kin_mapping": False,
        }

    outputs = {}
    if "palace_stage" in payload:
        outputs["DYNAMIC_EVENT"] = P2.liuyao_event({
            "palace_stage": payload.get("palace_stage"),
            "lines": payload.get("lines"),
            "moving_lines": payload.get("moving_lines", []),
            "primary_state": payload.get("primary_state", "BOUNDED_EVENT_SIGNAL"),
            "corroboration": payload.get("corroboration"),
        })

    if payload.get("useful_kin"):
        if payload.get("current_lines") is None or payload.get("palace_pure_lines") is None:
            outputs["FUSHEN"] = {"state": "MISSING_LINE_CONTEXT", "profile": "ZENSHAN_BUYI_MAIN_K3"}
        else:
            outputs["FUSHEN"] = P2.fushen({
                "useful_kin": payload.get("useful_kin"),
                "current_lines": payload.get("current_lines", []),
                "palace_pure_lines": payload.get("palace_pure_lines", []),
            })

    if not outputs:
        return {
            "state": "INSUFFICIENT_OPERATOR_INPUT",
            "profile": PROFILE,
            "question_type": question_type,
            "required_any": ["palace_stage", "useful_kin + line_context"],
            "auto_useful_kin_mapping": False,
        }

    return {
        "state": "QUESTION_ROUTE_READY",
        "profile": PROFILE,
        "question_type": question_type,
        "outputs": outputs,
        "question_trace": "[REDACTED]",
        "auto_useful_kin_mapping": False,
        "later_editorial_addition_auto_merged": False,
        "majority_vote": False,
        "probability": None,
        "guaranteed_outcome": False,
        "claim_boundary": "SOURCE_BACKED_OPERATOR_ROUTING_WITHOUT_UNSUPPORTED_QUESTION_TO_USEFUL_KIN_INFERENCE",
    }
