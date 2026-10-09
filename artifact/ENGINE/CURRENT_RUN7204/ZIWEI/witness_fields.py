"""Run7204: field-level bibliographic evidence with no cross-field confidence laundering."""
from dataclasses import dataclass
TIER={'REPOSITORY_DIRECT':5,'CATALOG_DIRECT':4,'ACADEMIC_SECONDARY':3,'PUBLISHER_DESCRIPTION':2,'PRACTITIONER_LEAD':1,'UNVERIFIED':0}
@dataclass(frozen=True)
class Evidence:
 field:str; value:str; source:str; tier:str; locator:str

def preferred(items):
 if not items:return None
 return max(items,key=lambda x:TIER[x.tier])
def conflict(items):
 top=max((TIER[x.tier] for x in items),default=-1)
 vals={x.value for x in items if TIER[x.tier]==top}
 return len(vals)>1
