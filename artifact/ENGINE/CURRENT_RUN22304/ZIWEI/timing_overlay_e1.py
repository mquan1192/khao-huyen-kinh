"""Timing overlay that refuses historical retrojection of modern received Ziwei rules."""
PROFILE='ZIWEI_MODERN_RECEIVED_DYNAMIC_E1_V1'
ALLOWED_BOUNDARY={'AS_ORIGINAL_MONTH','MIDMONTH_TO_NEXT','AS_NEXT_MONTH','OTHER_EXPLICIT_PROFILE'}
ALLOWED_ZI={'SAME_CIVIL_DAY','NEXT_DAY','OTHER_EXPLICIT_PROFILE'}

def flow_index(start:int, offset:int)->int:return (int(start)+int(offset))%12

def timing_overlay(*, month_palace:int|None=None,lunar_day:int|None=None,time_index:int|None=None,
                   leap_policy:str|None=None,late_zi_policy:str|None=None,profile:str=PROFILE):
    if profile!=PROFILE:
        return {'status':'BLOCKED_PROFILE','profile':profile}
    if leap_policy not in ALLOWED_BOUNDARY or late_zi_policy not in ALLOWED_ZI:
        return {'status':'BLOCKED_BOUNDARY_PROFILE','profile':PROFILE}
    out={'status':'RESOLVED_WITHIN_MODERN_PROFILE','profile':PROFILE,
         'historical_identity_claim':False,'jielan_rule_claim':False}
    if month_palace is not None and lunar_day is not None:
        if not 1<=int(lunar_day)<=30:raise ValueError('lunar_day must be 1..30')
        out['liuri_palace']=flow_index(month_palace,int(lunar_day)-1)
        if time_index is not None:
            if not 0<=int(time_index)<=11:raise ValueError('time_index must be 0..11')
            out['liushi_palace']=flow_index(out['liuri_palace'],int(time_index))
    return out
