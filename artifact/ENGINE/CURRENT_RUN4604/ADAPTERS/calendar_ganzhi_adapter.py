from dataclasses import dataclass
@dataclass(frozen=True)
class GanzhiResult:
    status:str; profile:str; value:dict|None; warnings:tuple=()

def resolve_day_ganzhi(civil_date:str, *, profile:str, historical=False):
    if not profile: raise ValueError('explicit profile required')
    if historical and profile.startswith('MODERN_'):
        return GanzhiResult('BLOCKED_RETROJECTION',profile,None,('modern astronomy/civil rule cannot silently reconstruct historical calendar',))
    if profile!='MODERN_CIVIL_MIDNIGHT_LOCAL_V1':
        return GanzhiResult('UNRESOLVED_PROFILE',profile,None)
    # deterministic software fixture: cycle index from Gregorian ordinal; profile-specific, not historical claim
    from datetime import date
    d=date.fromisoformat(civil_date); idx=(d.toordinal()+14)%60
    stems='甲乙丙丁戊己庚辛壬癸'; branches='子丑寅卯辰巳午未申酉戌亥'
    return GanzhiResult('RESOLVED',profile,{'index':idx,'ganzhi':stems[idx%10]+branches[idx%12]})
