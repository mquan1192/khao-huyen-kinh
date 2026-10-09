"""Run8054: immutable pre-outcome forecast record and post-outcome attachment."""
from dataclasses import dataclass,replace
import hashlib,json
@dataclass(frozen=True)
class Forecast:
 forecast_id:str;dataset_hash:str;as_of:str;method_versions:tuple;profile_versions:tuple;search_budget:int;candidate_space:str;top:tuple;score_semantics:str='RANKING_NOT_PROBABILITY';outcome:tuple|None=None

def fingerprint_payload(d):return hashlib.sha256(json.dumps(d,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def freeze(dataset_hash,as_of,method_versions,profile_versions,search_budget,candidate_space,top):
 d={'dataset_hash':dataset_hash,'as_of':as_of,'method_versions':tuple(method_versions),'profile_versions':tuple(profile_versions),'search_budget':search_budget,'candidate_space':candidate_space,'top':tuple(map(tuple,top))}
 return Forecast(fingerprint_payload(d)[:16],d['dataset_hash'],d['as_of'],d['method_versions'],d['profile_versions'],search_budget,candidate_space,d['top'])
def attach_outcome(f,outcome):
 if f.outcome is not None:raise ValueError('outcome already attached')
 return replace(f,outcome=tuple(outcome))
