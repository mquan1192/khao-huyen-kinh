"""Run6504 explicit leap-month profile from Quanshu digital transcription."""
from dataclasses import dataclass
PROFILE='QUANSHU_WIKISOURCE_LEAP_MONTH_ADVANCE_V1'
@dataclass(frozen=True)
class LeapMonthResult:
 effective_month:int; source_month:int; is_leap:bool; profile_id:str=PROFILE; scan_verified:bool=False; status:str='EXECUTABLE_TRANSCRIPTION_CANDIDATE'

def effective_month_for_mingshen(lunar_month:int, *, is_leap:bool, profile:str)->LeapMonthResult:
 if profile!=PROFILE: raise ValueError('unsupported leap-month profile')
 if not 1<=lunar_month<=12: raise ValueError('lunar_month must be 1..12')
 if not is_leap: return LeapMonthResult(lunar_month,lunar_month,False)
 if lunar_month==12: raise RuntimeError('leap-12 wrap is not inferred from the accessible passage')
 return LeapMonthResult(lunar_month+1,lunar_month,True)

def day_boundary_status()->dict:
 return {'status':'UNRESOLVED_FOR_THIS_WITNESS','civil_midnight_profile':'COMPUTATIONAL_ONLY_NOT_HISTORICAL_ZIWEI_RULE'}
