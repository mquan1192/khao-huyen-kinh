"""Run7154: C1 hardening closure gate."""
from dataclasses import dataclass
OPEN=('BLOCKED','UNRESOLVED','LEAD_ONLY','PARTIAL','PROFILE_SPECIFIC')
@dataclass(frozen=True)
class C1Closure:
 status:str; executable:int; open_count:int; open_items:tuple; universal_complete:bool; empirical_claim:bool=False

def close(records:dict)->C1Closure:
 open_items=tuple(sorted(k for k,v in records.items() if v!='EXECUTABLE'))
 ex=sum(v=='EXECUTABLE' for v in records.values())
 return C1Closure('C1_CLOSED_CANDIDATE_WITH_OPEN_ITEMS' if open_items else 'C1_CLOSED_CANDIDATE',ex,len(open_items),open_items,not open_items,False)
