SPECIAL={'FUYIN','FANYIN','BAZHUAN','BIEZE','MAOXING'}
def route(*,direct_ke,plate_state=None,bazhuan=False,bieze=False,no_ke=False,profile=None):
    if direct_ke:return {'status':'NORMAL_KE_PRECEDENCE','path':'DIRECT_KE'}
    if plate_state in {'FUYIN','FANYIN'}:return {'status':'SPECIAL_PROFILE_REQUIRED','path':plate_state,'profile':profile}
    if bazhuan and no_ke:return {'status':'SPECIAL_PROFILE_REQUIRED','path':'BAZHUAN','profile':profile}
    if bieze and no_ke:return {'status':'SPECIAL_PROFILE_REQUIRED','path':'BIEZE','profile':profile}
    if no_ke:return {'status':'FALLTHROUGH_REQUIRES_MAOXING_OR_OTHER_PROFILE','path':None}
    return {'status':'BLOCKED_INSUFFICIENT_STATE','path':None}
def may_use_bieze_without_eligibility(eligible):return bool(eligible)
