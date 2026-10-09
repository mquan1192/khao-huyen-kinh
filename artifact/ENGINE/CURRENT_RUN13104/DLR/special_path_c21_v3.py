def route(*,direct_ke=False,multi_ke=False,plate_state=None,bazhuan=False,bieze=False,no_ke=False,profile=None,eligibility=False):
    if direct_ke and not multi_ke:return {'status':'ROUTED','path':'DIRECT_KE'}
    if multi_ke:return {'status':'PROFILE_REQUIRED','path':'SHEHAI','profile':profile}
    if plate_state in {'FUYIN','FANYIN'}:return {'status':'PROFILE_REQUIRED','path':plate_state,'profile':profile}
    if bazhuan and no_ke:return {'status':'ROUTED' if eligibility else 'BLOCKED_ELIGIBILITY','path':'BAZHUAN'}
    if bieze and no_ke:return {'status':'ROUTED' if eligibility else 'BLOCKED_ELIGIBILITY','path':'BIEZE'}
    if no_ke:return {'status':'PROFILE_REQUIRED','path':'MAOXING_OR_OTHER'}
    return {'status':'BLOCKED_INSUFFICIENT_STATE','path':None}
def jingyou_may_use_later_depth_count(): return False
