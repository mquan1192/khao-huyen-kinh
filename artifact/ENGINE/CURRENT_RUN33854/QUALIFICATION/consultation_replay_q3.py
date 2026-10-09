from __future__ import annotations
import hashlib, json

PROFILE = "LR_Q_Q3_PRIVACY_SAFE_REPLAY_V1"
SENSITIVE = {"birth_datetime", "birth_place", "address", "exact_address", "floorplan_raw", "question", "name", "phone", "email"}


def redact(value):
    if isinstance(value, dict):
        return {k: ("[REDACTED]" if k in SENSITIVE else redact(v)) for k, v in value.items()}
    if isinstance(value, list):
        return [redact(v) for v in value]
    return value


def _public_projection(result: dict) -> dict:
    outputs = result.get("outputs") or {}
    return {
        "state": result.get("state"),
        "lanes": result.get("lanes", []),
        "output_states": {k: v.get("state") for k, v in outputs.items() if isinstance(v, dict)},
        "output_profiles": {k: v.get("profile") for k, v in outputs.items() if isinstance(v, dict)},
        "blocking": result.get("blocking", {}),
        "conflict_state": (result.get("conflicts") or {}).get("state"),
        "majority_vote": result.get("majority_vote", False),
        "auto_execute": result.get("auto_execute", False),
    }


def bundle(goals, payload: dict, result: dict) -> dict:
    safe_request = {"goals": list(goals or []), "payload": redact(payload or {})}
    public_result = _public_projection(result or {})
    canonical = json.dumps({"request": safe_request, "result": public_result}, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    digest = hashlib.sha256(canonical.encode("utf-8")).hexdigest()
    return {
        "state": "REPLAY_BUNDLE_READY",
        "profile": PROFILE,
        "request": safe_request,
        "result": public_result,
        "fingerprint_sha256": digest,
        "raw_sensitive_persisted": False,
        "deterministic_projection": True,
    }
