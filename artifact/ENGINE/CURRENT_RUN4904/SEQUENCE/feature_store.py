from dataclasses import dataclass,asdict
from datetime import datetime
import hashlib,json
@dataclass(frozen=True)
class FeatureRecord:
 event_id:str; name:str; value:object; known_at:str; available_as_of:str; status:str='RESOLVED'; provenance:str=''
def _dt(x): return datetime.fromisoformat(x)
def visible(records,cutoff): return tuple(r for r in records if _dt(r.known_at)<=_dt(cutoff) and _dt(r.available_as_of)<=_dt(cutoff))
def require_feature(records,name,cutoff):
 xs=[r for r in visible(records,cutoff) if r.name==name]
 return xs[-1] if xs else FeatureRecord('',''+name,None,cutoff,cutoff,'MISSING','')
def fingerprint(obj): return hashlib.sha256(json.dumps(obj,sort_keys=True,separators=(',',':'),default=str).encode()).hexdigest()
