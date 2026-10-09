"""Run7454: C2 source-confidence/provenance closure."""
from dataclasses import dataclass
REQUIRED=('witness','locator','claim_class','evidence_tier','profile_status')
@dataclass(frozen=True)
class Closure:
 status:str; complete:int; incomplete:tuple; historical_identity_claim:bool=False; predictive_claim:bool=False

def close(records):
 bad=[];complete=0
 for rid,r in records.items():
  missing=[k for k in REQUIRED if not r.get(k)]
  if missing:bad.append((rid,tuple(missing)))
  else:complete+=1
 return Closure('C2_CLOSED_CANDIDATE' if not bad else 'C2_CLOSED_WITH_PROVENANCE_GAPS',complete,tuple(bad),False,False)
