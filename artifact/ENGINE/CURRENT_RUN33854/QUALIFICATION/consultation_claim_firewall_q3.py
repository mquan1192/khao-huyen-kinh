from __future__ import annotations
from pathlib import Path
import importlib.util, sys

ROOT = Path(__file__).resolve().parents[2]
PROFILE = "LR_Q_Q3_CONSULTATION_CLAIM_FIREWALL_V1"


def _load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


V4 = _load("q3_claim_v4", ROOT / "CURRENT_RUN17554/QUALIFICATION/claim_firewall_v4.py")

FORBIDDEN_TRUE_KEYS = {"guaranteed_outcome", "guaranteed_outcomes", "auto_execute", "majority_vote", "cross_profile_merge"}
FORBIDDEN_NUMERIC_KEYS = {"probability", "forecast_probability", "success_probability"}


def structural_scan(value, path: str = "$") -> list[dict]:
    issues: list[dict] = []
    if isinstance(value, dict):
        for k, v in value.items():
            kp = f"{path}.{k}"
            if k in FORBIDDEN_TRUE_KEYS and v is True:
                issues.append({"path": kp, "state": "BLOCKED_OVERCLAIM", "reason": f"{k.upper()}_TRUE"})
            if k in FORBIDDEN_NUMERIC_KEYS and v is not None:
                issues.append({"path": kp, "state": "BLOCKED_OVERCLAIM", "reason": "UNQUALIFIED_PROBABILITY"})
            issues.extend(structural_scan(v, kp))
    elif isinstance(value, list):
        for i, v in enumerate(value):
            issues.extend(structural_scan(v, f"{path}[{i}]"))
    return issues


def evaluate_output(output: dict) -> dict:
    issues = structural_scan(output)
    return {
        "state": "CLAIM_FIREWALL_PASS" if not issues else "CLAIM_FIREWALL_BLOCKED",
        "profile": PROFILE,
        "issues": issues,
        "software_test_pass_implies_empirical_validation": False,
        "traditional_rule_implies_empirical_claim": False,
    }


def evaluate_claim(claim: dict) -> dict:
    result = V4.evaluate(claim)
    return {"state": "CLAIM_ALLOWED" if result["allowed"] else "CLAIM_BLOCKED", "profile": PROFILE, "legacy_v4": result}
