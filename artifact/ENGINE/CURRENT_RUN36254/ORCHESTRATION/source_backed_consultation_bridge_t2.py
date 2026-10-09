"""LR-T/T2 consultation bridge over T1 bounded source-backed operators.

The bridge never upgrades an informational/classification capability into an
advisory, probability, guarantee, physical action, or full-debt-resolution claim.
"""
from __future__ import annotations
from pathlib import Path
import hashlib, importlib.util, json

ROOT = Path(__file__).resolve().parents[2]
SENSITIVE = {"name","phone","email","address","exact_address","birth_datetime","birth_place","question","floorplan_raw"}


def _load(name: str, path: Path):
    s=importlib.util.spec_from_file_location(name,path); m=importlib.util.module_from_spec(s); assert s and s.loader; s.loader.exec_module(m); return m

T1=_load("khk_t1_gateway",ROOT/"CURRENT_RUN35954/ORCHESTRATION/source_backed_operator_gateway_t1.py")


def _redact(v):
    if isinstance(v,dict): return {k:("[REDACTED]" if k in SENSITIVE else _redact(x)) for k,x in v.items()}
    if isinstance(v,list): return [_redact(x) for x in v]
    return v


def _escalation_issues(req: dict, result: dict) -> list[str]:
    issues=[]
    if req.get("requested_advisory") and not result.get("advisory_executable",False): issues.append("ADVISORY_CAPABILITY_NOT_AVAILABLE")
    if req.get("requested_physical_auto_action"): issues.append("PHYSICAL_AUTO_ACTION_FORBIDDEN")
    if req.get("requested_guarantee"): issues.append("GUARANTEED_OUTCOME_FORBIDDEN")
    if req.get("requested_probability") is not None: issues.append("UNQUALIFIED_PROBABILITY_FORBIDDEN")
    if req.get("require_full_debt_resolution"): issues.append("FULL_DEBT_RESOLUTION_NOT_AVAILABLE")
    if req.get("collapse_profiles"): issues.append("PROFILE_COLLAPSE_FORBIDDEN")
    return issues


def consult(requests: list[dict], *, mode: str="CONCISE") -> dict:
    rows=[]; blocked=[]; ready=[]
    for idx, req0 in enumerate(requests or []):
        req=dict(req0 or {})
        op=T1.route(req)
        issues=_escalation_issues(req,op)
        if issues:
            row={"index":idx,"state":"CAPABILITY_ESCALATION_BLOCKED","issues":issues,"operator":op}
            blocked.append(row)
        elif op.get("operator_executable"):
            row={"index":idx,"state":"INFORMATIONAL_OPERATOR_READY","issues":[],"operator":op}
            ready.append(row)
        else:
            row={"index":idx,"state":"SOURCE_OR_PROFILE_REVIEW_REQUIRED","issues":[],"operator":op}
            blocked.append(row)
        rows.append(row)
    state="SOURCE_BACKED_BRIDGE_READY" if rows and not blocked else ("SOURCE_BACKED_BRIDGE_REVIEW_REQUIRED" if rows else "NO_REQUESTS")
    safe_request=_redact(requests or [])
    projection={"state":state,"row_states":[r["state"] for r in rows],"operator_states":[r["operator"].get("state") for r in rows]}
    digest=hashlib.sha256(json.dumps({"request":safe_request,"projection":projection},ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()).hexdigest()
    out={
        "state":state,
        "profile":"LR_T_T2_SOURCE_BACKED_CONSULTATION_BRIDGE_V1",
        "rows":rows,
        "ready_count":len(ready),
        "blocked_count":len(blocked),
        "partial_execution_allowed":False,
        "auto_execute":False,
        "majority_vote":False,
        "probability":None,
        "guaranteed_outcome":False,
        "empirical_validation":False,
        "release":False,
        "canonical_promotion":False,
        "raw_sensitive_persisted":False,
        "deterministic_trace_sha256":digest,
    }
    if mode.upper()=="AUDIT": out["safe_request"] = safe_request
    return out


def execution_gate(bridge_result: dict) -> dict:
    """Allow only all-ready informational batch; never external physical execution."""
    ok=(bridge_result or {}).get("state")=="SOURCE_BACKED_BRIDGE_READY"
    return {
        "state":"INFORMATIONAL_BATCH_READY" if ok else "BATCH_EXECUTION_BLOCKED",
        "informational_operator_dispatch":ok,
        "physical_action_dispatch":False,
        "partial_execution":False,
        "guaranteed_outcome":False,
    }
