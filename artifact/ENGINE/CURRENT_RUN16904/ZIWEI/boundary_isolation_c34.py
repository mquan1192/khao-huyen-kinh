LEAP={'QUANSHU_LEAP_ADVANCE_MINGSHEN':'ADVANCE_TO_NEXT_MONTH','AS_ORIGINAL_MONTH':'KEEP_ORIGINAL','MIDMONTH_TO_NEXT':'SPLIT_AT_MIDMONTH','AS_NEXT_MONTH':'TREAT_AS_NEXT'}
LATE_ZI={'WITNESS_RELATIVE_TEN_KE_SPLIT':'TEN_KE_SPLIT','SAME_CIVIL_DAY':'SAME_DAY','NEXT_DAY':'NEXT_DAY'}

def leap_policy(profile, leap_month):
    if profile not in LEAP: return {'status':'PROFILE_REQUIRED'}
    if profile=='QUANSHU_LEAP_ADVANCE_MINGSHEN' and leap_month==12:
        return {'status':'BLOCKED_NO_MONTH13_RULE'}
    if not 1<=leap_month<=12: return {'status':'INVALID_INPUT'}
    return {'status':'READY','policy':LEAP[profile]}

def late_zi_policy(profile):
    return {'status':'READY','policy':LATE_ZI[profile]} if profile in LATE_ZI else {'status':'PROFILE_REQUIRED'}

def modern_minutes_from_ke_allowed(): return False
