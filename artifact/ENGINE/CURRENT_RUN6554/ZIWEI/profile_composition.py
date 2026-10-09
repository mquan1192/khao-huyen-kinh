"""Run6554 composition guard for profiled Ziwei operators."""
from dataclasses import dataclass
REQUIRED=('calendar_profile','leap_month_profile','seed_profile','main_star_profile','sihua_profile','aux_profile')
@dataclass(frozen=True)
class BundleResult:
 profiles:dict; status:str; witness_mode:str; warnings:tuple; predictive_claim:bool=False

def compose_profiles(profiles:dict, *, component_statuses:dict|None=None, allow_blocked:bool=False)->BundleResult:
 missing=[k for k in REQUIRED if not profiles.get(k)]
 if missing: raise ValueError('missing profiles: '+','.join(missing))
 component_statuses=component_statuses or {}
 blocked=[k for k,v in component_statuses.items() if 'BLOCKED' in str(v)]
 if blocked and not allow_blocked: raise RuntimeError('blocked component profile present: '+','.join(blocked))
 partial=[k for k,v in component_statuses.items() if 'PARTIAL' in str(v)]
 families={_family(v) for v in profiles.values()}
 mode='SINGLE_FAMILY_PROFILE' if len(families)==1 else 'MIXED_WITNESS_RESEARCH_COMPOSITE'
 warnings=[]
 if mode.startswith('MIXED'): warnings.append('mixed witness/computational profile bundle; do not present as a single historical school')
 if partial: warnings.append('partial components: '+','.join(sorted(partial)))
 status='PARTIAL_COMPOSITE' if partial else ('BLOCKED_OVERRIDE_COMPOSITE' if blocked else 'COMPOSABLE_CANDIDATE')
 return BundleResult(dict(profiles),status,mode,tuple(warnings),False)

def _family(pid:str)->str:
 p=str(pid)
 if p.startswith('QUANSHU_'): return 'QUANSHU'
 if p.startswith('WENGUANGTANG_'): return 'WENGUANGTANG'
 if p.startswith('SHIDIAN_'): return 'SHIDIAN'
 if p.startswith('CIVIL_') or p.startswith('MODERN_'): return 'COMPUTATIONAL'
 return p.split('_')[0]
