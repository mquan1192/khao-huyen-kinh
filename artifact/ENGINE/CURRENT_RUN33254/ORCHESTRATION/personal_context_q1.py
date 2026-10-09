from __future__ import annotations

PROFILE = "LR_Q_Q1_PERSONAL_CONTEXT_V1"
SENSITIVE_FIELDS = {
    "birth_datetime", "birth_place", "address", "exact_address",
    "floorplan_raw", "rows", "question", "name", "phone", "email"
}
PRECISION_CAPS = {
    "EXACT": "INPUT_RESOLUTION_PRESERVED",
    "HOUR_UNKNOWN": "NO_HOUR_LEVEL_PERSONALIZATION",
    "DAY_ONLY": "DAY_LEVEL_ONLY",
    "UNSPECIFIED": "UNCERTAINTY_REVIEW_REQUIRED",
}


def _missing(payload: dict, fields: tuple[str, ...]) -> list[str]:
    return [k for k in fields if payload.get(k) in (None, "")]


def redact(payload: dict) -> dict:
    """Redact personal/raw fields for trace persistence; leave operational metadata visible."""
    return {k: ("[REDACTED]" if k in SENSITIVE_FIELDS else v) for k, v in payload.items()}


def build(payload: dict) -> dict:
    payload = payload or {}
    missing = _missing(payload, ("birth_datetime", "timezone"))
    if missing:
        return {"state": "MISSING_INPUT", "missing": missing, "profile": PROFILE}

    precision = str(payload.get("birth_time_precision", "UNSPECIFIED")).upper().strip()
    if precision not in PRECISION_CAPS:
        return {
            "state": "INVALID_BIRTH_TIME_PRECISION",
            "profile": PROFILE,
            "accepted": sorted(PRECISION_CAPS),
        }

    provenance = payload.get("input_provenance") or {}
    provenance_state = "DECLARED" if isinstance(provenance, dict) and provenance else "UNDECLARED"
    uncertainty = precision != "EXACT"
    return {
        "state": "PERSONAL_CONTEXT_READY" if not uncertainty else "PERSONAL_CONTEXT_READY_WITH_UNCERTAINTY",
        "profile": PROFILE,
        "timezone": payload["timezone"],
        "birth_time_precision": precision,
        "timing_precision_cap": PRECISION_CAPS[precision],
        "input_uncertainty": uncertainty,
        "input_provenance_state": provenance_state,
        "raw_personal_inputs_persisted": False,
        "trace_payload": redact(payload),
        "claim_boundary": "INPUT_QUALITY_AND_PRIVACY_PROTOCOL_NOT_TRADITIONAL_RULE",
    }


def require_granularity(context: dict, granularity: str | None) -> dict:
    gran = str(granularity or "UNSPECIFIED").upper().strip()
    precision = context.get("birth_time_precision", "UNSPECIFIED")
    if gran in {"HOUR", "DOUBLE_HOUR"} and precision != "EXACT":
        return {
            "state": "INPUT_UNCERTAINTY_REVIEW_REQUIRED",
            "requested_granularity": gran,
            "birth_time_precision": precision,
            "profile": PROFILE,
        }
    return {"state": "GRANULARITY_ALLOWED", "requested_granularity": gran, "profile": PROFILE}
