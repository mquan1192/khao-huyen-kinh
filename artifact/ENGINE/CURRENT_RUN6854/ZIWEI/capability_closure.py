"""Run6854: unresolved-operator closure/capability gate."""
from dataclasses import dataclass
ALLOWED=('EXECUTABLE','PARTIAL','PROFILE_SPECIFIC','LEAD_ONLY','BLOCKED','UNRESOLVED')
@dataclass(frozen=True)
class Closure:
    status:str; counts:dict; open_operators:tuple; safe_to_claim_complete:bool; predictive_claim:bool=False

def close_capabilities(records:dict)->Closure:
    bad=[k for k,v in records.items() if v not in ALLOWED]
    if bad: raise ValueError('invalid capability state: '+','.join(bad))
    counts={s:sum(v==s for v in records.values()) for s in ALLOWED}
    open_ops=tuple(sorted(k for k,v in records.items() if v!='EXECUTABLE'))
    complete=(len(open_ops)==0)
    status='CAPABILITY_COMPLETE_CANDIDATE' if complete else 'PARTIAL_CLOSURE_WITH_OPEN_OPERATORS'
    return Closure(status,counts,open_ops,complete,False)
