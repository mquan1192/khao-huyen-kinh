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


CTX = _load("q1_personal_context", ROOT / "CURRENT_RUN33254/ORCHESTRATION/personal_context_q1.py")
P2 = _load("q1_p2_operator", ROOT / "CURRENT_RUN32654/ORCHESTRATION/operator_closure_p2.py")
PROFILE = "LR_Q_Q1_DESTINY_TIMING_SYNTHESIS_V1"


def synthesize(payload: dict) -> dict:
    payload = payload or {}
    context = CTX.build(payload)
    if not str(context.get("state", "")).startswith("PERSONAL_CONTEXT_READY"):
        return {"state": context.get("state", "BLOCKED"), "context": context, "profile": PROFILE}

    gran = CTX.require_granularity(context, payload.get("requested_granularity"))
    if gran["state"] != "GRANULARITY_ALLOWED":
        return {"state": gran["state"], "context": context, "granularity_gate": gran, "profile": PROFILE}

    lanes = {}
    if payload.get("ziwei") is not None:
        lanes["ZIWEI"] = P2.ziwei_timing(dict(payload.get("ziwei") or {}))
    if payload.get("bazi") is not None:
        lanes["BAZI"] = P2.bazi_timing(dict(payload.get("bazi") or {}))
    if not lanes:
        return {"state": "MISSING_TIMING_PAYLOAD", "context": context, "profile": PROFILE}

    lane_states = {k: v.get("state", "UNRESOLVED") for k, v in lanes.items()}
    unresolved = [k for k, v in lane_states.items() if v.startswith("MISSING_") or v.startswith("INVALID_")]
    return {
        "state": "PROFILE_INPUT_REVIEW_REQUIRED" if unresolved else ("MULTI_PROFILE_SIGNALS_PRESERVED" if len(lanes) > 1 else "SINGLE_PROFILE_SIGNAL_READY"),
        "profile": PROFILE,
        "context": context,
        "lanes": lanes,
        "lane_states": lane_states,
        "unresolved_lanes": unresolved,
        "cross_profile_merge": False,
        "majority_vote": False,
        "universalized_profile": False,
        "probability": None,
        "empirical_forecast": False,
        "guaranteed_outcome": False,
        "claim_boundary": "PROFILE_SPECIFIC_TRADITIONAL_TIMING_SYNTHESIS_NOT_EMPIRICAL_FORECAST",
    }
