from __future__ import annotations
import json
PROFILE='LR_R_R2_PRIVACY_PROBE_V1'

def inspect(result:dict,secrets)->dict:
 serialized=json.dumps(result or {},ensure_ascii=False,sort_keys=True,default=str)
 leaked=[s for s in (secrets or []) if s and str(s) in serialized]
 return {'state':'PRIVACY_PROBE_PASS' if not leaked else 'PRIVACY_PROBE_BLOCKED','profile':PROFILE,'leaked':leaked,'raw_sensitive_persistence_allowed':False}
