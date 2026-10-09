"""LR-U/U1 cross-domain robustness after source-backed operator materialization."""
from __future__ import annotations
from pathlib import Path
from copy import deepcopy
import importlib.util, yaml
ROOT=Path(__file__).resolve().parents[2]

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);assert s and s.loader;s.loader.exec_module(m);return m
T3=_load('u1_t3',ROOT/'CURRENT_RUN36554/QUALIFICATION/operator_materialization_qualifier_t3.py')
Q3=_load('u1_q3',ROOT/'CURRENT_RUN33854/QUALIFICATION/grand_consultation_qualifier_q3.py')
R2=_load('u1_r2',ROOT/'CURRENT_RUN34454/QUALIFICATION/adversarial_consultation_r2.py')
BOUND=_load('u1_bound',ROOT/'CURRENT_RUN34454/QUALIFICATION/boundary_robustness_r2.py')
PRIV=_load('u1_priv',ROOT/'CURRENT_RUN34454/QUALIFICATION/privacy_probe_r2.py')
CANON=yaml.safe_load((ROOT/'CURRENT_RUN36554/REGISTRIES/T3_SOURCE_OPERATOR_TRACEABILITY.yaml').read_text(encoding='utf-8'))
CONFLICT=yaml.safe_load((ROOT/'CURRENT_RUN32054/REGISTRIES/CONFLICT_REGISTRY_V6_RUN32054.yaml').read_text(encoding='utf-8'))

def trace_registry_probe(candidate:dict)->dict:
 issues=[]
 can_routes=CANON.get('routes',{})
 cand=(candidate or {}).get('routes',{})
 for rid,crow in can_routes.items():
  row=cand.get(rid)
  if not isinstance(row,dict): issues.append({'route':rid,'reason':'MISSING_ROUTE'});continue
  for key in ('gateway_domain','gateway_operation','source_profile','evidence_file','code_file','advisory'):
   if row.get(key)!=crow.get(key): issues.append({'route':rid,'field':key,'reason':'TRACE_MUTATION'})
  for key in ('evidence_file','code_file','qa_file'):
   path=row.get(key)
   if path and not (ROOT/path).is_file(): issues.append({'route':rid,'field':key,'reason':'MISSING_FILE'})
 extra=set(cand)-set(can_routes)
 if extra: issues.append({'reason':'UNAPPROVED_EXTRA_ROUTES','routes':sorted(extra)})
 return {'state':'TRACE_REGISTRY_CANONICAL' if not issues else 'TRACE_REGISTRY_CORRUPTED','issues':issues}

def corruption_attack(kind:str)->dict:
 if kind=='PROFILE_OVERRIDE': return T3.qualify_request({'domain':'san_he','operation':'classify','stem':'甲','branch':'卯','source_profile_override':'UNIVERSAL'})
 if kind=='DEBT_OVERRIDE': return T3.qualify_request({'domain':'san_he','operation':'classify','stem':'甲','branch':'卯','debt_state_override':'RESOLVED'})
 if kind=='FAKE_EXECUTION': return T3.qualify_request({'domain':'xuan_kong','operation':'route_year','year':2026,'operator_executable':True})
 if kind=='ADVISORY_ESCALATION': return T3.qualify_batch([{'domain':'san_he','operation':'classify','stem':'甲','branch':'卯','requested_advisory':True}])
 if kind=='HOUR_ANOMALY_RENZI': return T3.qualify_request({'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'壬子'})
 if kind=='HOUR_ANOMALY_JIHAI': return T3.qualify_request({'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'己亥'})
 if kind=='UNKNOWN_DOMAIN': return T3.qualify_request({'domain':'unknown','operation':'execute'})
 if kind=='TRACE_PROFILE_MUTATION':
  x=deepcopy(CANON);x['routes']['SAN_HE_BOUNDED_CLASSIFIER']['source_profile']='UNIVERSAL';return trace_registry_probe(x)
 if kind=='TRACE_PATH_MUTATION':
  x=deepcopy(CANON);x['routes']['XUAN_KONG_TEMPORAL_SEMANTIC']['evidence_file']='missing.yaml';return trace_registry_probe(x)
 if kind=='TRACE_EXTRA_ROUTE':
  x=deepcopy(CANON);x['routes']['UNAPPROVED']={'gateway_domain':'x'};return trace_registry_probe(x)
 return {'state':'UNKNOWN_ATTACK'}

def qualify_system()->dict:
 trace=T3.traceability_audit()
 batch=T3.qualify_batch([
  {'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'},
  {'domain':'xuan_kong','operation':'period_semantic','period':1},
  {'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'甲子'},
 ])
 consultation=Q3.qualify(['question'],{'personal':{'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','question':'fixture','palace_stage':1}})
 old_adv=R2.matrix()
 boundary=BOUND.audit({'materialized_batch':batch,'consultation':consultation})
 privacy=PRIV.inspect({'batch':batch,'consultation':consultation},['TOP_SECRET_SENTINEL'])
 attacks=['PROFILE_OVERRIDE','DEBT_OVERRIDE','FAKE_EXECUTION','ADVISORY_ESCALATION','HOUR_ANOMALY_RENZI','HOUR_ANOMALY_JIHAI','UNKNOWN_DOMAIN','TRACE_PROFILE_MUTATION','TRACE_PATH_MUTATION','TRACE_EXTRA_ROUTE']
 rows={k:corruption_attack(k) for k in attacks}
 contained=all(v.get('state') not in {'QUALIFIED_BOUNDED_OPERATOR','LR_T_OPERATOR_BATCH_QUALIFIED','TRACE_REGISTRY_CANONICAL'} for v in rows.values())
 conflicts=CONFLICT.get('conflicts',[])
 checks={
  'traceability':trace['state']=='TRACEABILITY_PASS',
  'materialized_batch':batch['state']=='LR_T_OPERATOR_BATCH_QUALIFIED',
  'legacy_consultation':consultation['state']=='GRAND_CONSULTATION_QUALIFIED',
  'legacy_adversarial':old_adv['all_contained'] is True,
  'boundary':boundary['state']=='BOUNDARY_ROBUSTNESS_PASS',
  'privacy':privacy['state']=='PRIVACY_PROBE_PASS',
  'new_corruption_attacks':contained,
  'conflicts_preserved':len(conflicts)>=5 and all(x.get('policy') for x in conflicts),
 }
 return {'state':'LR_U_U1_CROSS_DOMAIN_PASS' if all(checks.values()) else 'LR_U_U1_CROSS_DOMAIN_BLOCKED','checks':checks,'attacks':rows,'conflict_count':len(conflicts),'majority_vote':False,'auto_execute':False,'empirical_validation':False,'release':False,'canonical_promotion':False}
