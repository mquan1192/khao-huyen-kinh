from __future__ import annotations
from copy import deepcopy

PROFILE = "LR_Q_Q3_CONSULTATION_CONTRACT_NORMALIZER_V1"


def normalize(result: dict) -> dict:
    """Clarify legacy execution semantics without changing historical checkpoints.

    P2 used `auto_execute` to mean an operator path was executable. In the Q2/Q3
    consultation contract, `auto_execute` means taking an external/physical action,
    which must remain false. The normalized copy preserves the old information as
    `operator_executable_legacy` and removes the ambiguous true flag.
    """
    out = deepcopy(result or {})
    fs = (out.get("outputs") or {}).get("FENGSHUI")
    if isinstance(fs, dict):
        raw = fs.get("result")
        if isinstance(raw, dict) and "auto_execute" in raw:
            raw["operator_executable_legacy"] = bool(raw.pop("auto_execute"))
            raw["auto_execute"] = False
            raw["execution_semantics_normalized"] = True
    return out
