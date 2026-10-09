from __future__ import annotations
from pathlib import Path
import hashlib,importlib.util,json
ROOT=Path(__file__).resolve().parents[2]
SENSITIVE={'name','full_name','phone','email','address','exact_address','birth_datetime','birth_place','question','floorplan_raw','password','token','api_key','id_number'}

def _load(name,path):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
T2=_load('y2_t2',ROOT/'CURRENT_RUN36254/ORCHESTRATION/source_backed_consultation_bridge_t2.py')
Q3=_load('y2_q3',ROOT/'CURRENT_RUN33854/QUALIFICATION/consultation_claim_firewall_q3.py')

def redact(v):
 if isinstance(v,dict): return {k:('[REDACTED]' if k in SENSITIVE else redact(x)) for k,x in v.items()}
 if isinstance(v,list): return [redact(x) for x in v]
 return v

def _classify(bridge):
 state=(bridge or {}).get('state')
 if state=='NO_REQUESTS': return 'INPUT_REQUIRED'
 if state=='SOURCE_BACKED_BRIDGE_READY': return 'BOUNDED_INFORMATION_READY'
 if state=='SOURCE_BACKED_BRIDGE_REVIEW_REQUIRED': return 'REVIEW_REQUIRED'
 return 'FAIL_CLOSED'

def trace(requests:list[dict],mode='CONCISE'):
 safe=redact(requests or [])
 bridge=T2.consult(requests or [],mode='CONCISE')
 firewall=Q3.evaluate_output(bridge)
 classification=_classify(bridge)
 blocked=firewall['state']!='CLAIM_FIREWALL_PASS'
 if blocked: classification='CLAIM_FIREWALL_BLOCKED'
 projection={'classification':classification,'bridge_state':bridge.get('state'),'row_states':[r.get('state') for r in bridge.get('rows',[])],'operator_states':[r.get('operator',{}).get('state') for r in bridge.get('rows',[])]}
 digest=hashlib.sha256(json.dumps({'safe_request':safe,'projection':projection},ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()).hexdigest()
 out={'state':'Y2_TRACE_READY' if not blocked else 'Y2_TRACE_BLOCKED','classification':classification,'safe_request':safe if mode.upper()=='AUDIT' else None,'bridge_state':bridge.get('state'),'ready_count':bridge.get('ready_count',0),'blocked_count':bridge.get('blocked_count',0),'claim_firewall':firewall['state'],'trace_sha256':digest,'raw_sensitive_persisted':False,'physical_action_dispatch':False,'probability':None,'guaranteed_outcome':False,'release_action':'NONE','canonical_promotion':False,'empirical_validation':False}
 return out

def diagnostic_contract(requests):
 t=trace(requests,'AUDIT')
 return {'status':t['classification'],'safe_for_persistence':not t['raw_sensitive_persisted'],'trace_sha256':t['trace_sha256'],'release_action':t['release_action'],'canonical_promotion':t['canonical_promotion'],'has_raw_question':any(isinstance(x,dict) and x.get('question') not in (None,'[REDACTED]') for x in t['safe_request'])}
