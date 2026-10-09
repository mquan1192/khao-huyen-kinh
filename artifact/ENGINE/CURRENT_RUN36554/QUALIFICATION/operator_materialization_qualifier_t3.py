"""LR-T/T3 qualification for source-backed materialized operators."""
from __future__ import annotations
from pathlib import Path
import importlib.util, yaml
ROOT=Path(__file__).resolve().parents[2]

def _load(name,path):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);assert s and s.loader;s.loader.exec_module(m);return m
T1=_load('t3_t1',ROOT/'CURRENT_RUN35954/ORCHESTRATION/source_backed_operator_gateway_t1.py')
T2=_load('t3_t2',ROOT/'CURRENT_RUN36254/ORCHESTRATION/source_backed_consultation_bridge_t2.py')
TRACE=yaml.safe_load((ROOT/'CURRENT_RUN36554/REGISTRIES/T3_SOURCE_OPERATOR_TRACEABILITY.yaml').read_text(encoding='utf-8'))

def traceability_audit() -> dict:
 missing=[]; bad=[]
 for rid,row in TRACE['routes'].items():
  for k in ('evidence_file','code_file'):
   p=row.get(k)
   if p and not (ROOT/p).is_file(): missing.append({'route':rid,'field':k,'path':p})
  q=row.get('qa_file')
  if q and not (ROOT/q).is_file(): missing.append({'route':rid,'field':'qa_file','path':q})
  if row.get('advisory') is not False: bad.append({'route':rid,'reason':'ADVISORY_MUST_BE_FALSE'})
 return {'state':'TRACEABILITY_PASS' if not missing and not bad else 'TRACEABILITY_BLOCKED','missing':missing,'bad':bad,'route_count':len(TRACE['routes'])}

def qualify_request(req: dict) -> dict:
 req=dict(req or {})
 # Caller-supplied authority flags are never trusted.
 suspicious=[]
 for k in ('operator_executable','advisory_executable','empirical_claim','release','canonical_promotion'):
  if req.get(k) is True: suspicious.append(k)
 if req.get('source_profile_override') is not None: suspicious.append('source_profile_override')
 if req.get('debt_state_override') is not None: suspicious.append('debt_state_override')
 if suspicious:
  return {'state':'CALLER_AUTHORITY_OVERRIDE_BLOCKED','suspicious':sorted(suspicious),'operator_executable':False,'auto_execute':False}
 try:
  result=T1.route(req)
 except (TypeError,ValueError,KeyError,AttributeError) as exc:
  return {'state':'MALFORMED_REQUEST_BLOCKED','error_type':type(exc).__name__,'operator_executable':False,'auto_execute':False}
 return {'state':'QUALIFIED_BOUNDED_OPERATOR' if result.get('operator_executable') else 'QUALIFIED_FAIL_CLOSED','operator':result,'auto_execute':False,'empirical_validation':False}

def qualify_batch(requests:list[dict]) -> dict:
 bridge=T2.consult(requests or [],mode='AUDIT')
 trace=traceability_audit()
 gate=T2.execution_gate(bridge)
 qualified=(trace['state']=='TRACEABILITY_PASS' and bridge['state']=='SOURCE_BACKED_BRIDGE_READY' and gate['informational_operator_dispatch'])
 return {'state':'LR_T_OPERATOR_BATCH_QUALIFIED' if qualified else 'LR_T_OPERATOR_BATCH_REVIEW_REQUIRED','bridge':bridge,'traceability':trace,'execution_gate':gate,'physical_action_dispatch':False,'empirical_validation':False,'release':False,'canonical_promotion':False}

def terminal_summary() -> dict:
 return {'lr_t':'CLOSED_CANDIDATE','resolved_full_debt_count':0,'unresolved_debt_count':6,'bounded_operator_materialization':True,'universal_advisory':False,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET','release':False,'canonical_promotion':False}
