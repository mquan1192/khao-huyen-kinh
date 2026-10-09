REQUIRED_TRADITIONAL=('profile','solar_term_time','futou_time','yuan','ju','dun')
def gate(state):
 p=state.get('profile')
 if p=='FIXED_5DAY': return {'status':'EXECUTABLE_COMPUTATIONAL_BASELINE','disclosure_required':True,'historical_identity':False}
 if p not in {'CHAOJIE_ZHIRUN','CHAIBU'}:return {'status':'BLOCKED_UNKNOWN_PROFILE'}
 missing=[k for k in REQUIRED_TRADITIONAL if state.get(k) is None]
 if missing:return {'status':'BLOCKED_MISSING_TRADITIONAL_STATE','missing':missing}
 if state['dun'] not in {'YANG','YIN'} or state['ju'] not in range(1,10) or state['yuan'] not in {'UPPER','MIDDLE','LOWER'}:return {'status':'BLOCKED_INVALID_TRADITIONAL_STATE'}
 return {'status':'EXECUTABLE_NAMED_PROFILE_STATE','profile':p,'disclosure_required':True,'historical_identity':'PROFILE_BOUND_ONLY'}
def cross_profile_equivalence_allowed():return False
