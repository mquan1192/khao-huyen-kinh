from __future__ import annotations
from datetime import datetime
from modern_solar_terms import resolve_xjbf_solar_month
STEMS=list('甲乙丙丁戊己庚辛壬癸')
BRANCHES=list('子丑寅卯辰巳午未申酉戌亥')

def gregorian_jdn(y:int,m:int,d:int)->int:
    a=(14-m)//12; y2=y+4800-a; m2=m+12*a-3
    return d+(153*m2+2)//5+365*y2+y2//4-y2//100+y2//400-32045

def day_ganzhi_for_local_civil_date(y:int,m:int,d:int)->str:
    # Calibrated against independent almanac fixtures; profile uses local civil-midnight date boundary.
    idx=(gregorian_jdn(y,m,d)+49)%60
    return STEMS[idx%10]+BRANCHES[idx%12]

def resolve_modern_state(dt:datetime)->dict:
    if dt.tzinfo is None: raise ValueError('timezone-aware datetime required')
    sm=resolve_xjbf_solar_month(dt)
    gz=day_ganzhi_for_local_civil_date(dt.year,dt.month,dt.day)
    return {
      'status':'MODERN_COMPUTATIONAL_STATE',
      'profile':'MODERN_PROLEPTIC_GREGORIAN_FIXED_QI_V1',
      'local_datetime':dt.isoformat(),
      'day_boundary_policy':'CIVIL_MIDNIGHT_LOCAL',
      'day_ganzhi':gz,'day_stem':gz[0],'day_branch':gz[1],
      **sm,
      'warning':'Not a historical Vietnamese/Chinese calendar reconstruction. Historical use requires jurisdiction/witness profile.'
    }
