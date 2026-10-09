REQ=('dragon','site','sand','water')
def assess(obs):
 missing=[k for k in REQ if obs.get(k) in (None,'','UNKNOWN')]
 if missing:return {'state':'INSUFFICIENT_SITE_OBSERVATION','missing':missing,'traditional_interpretation':None}
 return {'state':'OBSERVATION_COMPLETE','components':{k:obs[k] for k in REQ},'traditional_interpretation':'REQUIRES_PROFILE_RULE_BODY','empirical_claim':False}
