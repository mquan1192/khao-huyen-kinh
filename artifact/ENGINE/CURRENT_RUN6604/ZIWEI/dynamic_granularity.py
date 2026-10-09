"""Run6604: witness-aware temporal granularity capability gate."""
from dataclasses import dataclass
LEVELS=('NATAL','DA_XIAN','XIAO_XIAN','LIU_NIAN','LIU_YUE','LIU_RI','LIU_SHI')
@dataclass(frozen=True)
class GranularityResult:
    level:str; status:str; operator_id:str|None; reason:str; predictive_claim:bool=False

def resolve_granularity(level:str, evidence:dict)->GranularityResult:
    if level not in LEVELS: raise ValueError('unknown granularity')
    rec=evidence.get(level) or {}
    op=rec.get('operator_id')
    status=rec.get('status','UNRESOLVED')
    if status=='EXECUTABLE' and op:
        return GranularityResult(level,'EXECUTABLE',op,'source-profile operator materialized')
    if status=='PARTIAL':
        return GranularityResult(level,'PARTIAL',op,'partial witness/profile support; do not complete by modern convention')
    return GranularityResult(level,'BLOCKED',op,'evaluation-context mention does not itself supply a construction operator')

def can_construct(level,evidence): return resolve_granularity(level,evidence).status=='EXECUTABLE'
