PROFILE='EVENT_DIVINATION_SYNTHESIS_K3'

def synthesize(primary_method:str, primary:dict, corroboration:list[dict]|None=None):
    method=primary_method.upper()
    if method not in {'LIUYAO','MEIHUA'}: return {'state':'UNSUPPORTED_PRIMARY_METHOD','profile':PROFILE}
    if not primary: return {'state':'MISSING_PRIMARY_RESULT','profile':PROFILE}
    corr=corroboration or []
    conflicts=[x for x in corr if x.get('state') not in {None,primary.get('state')}]
    return {
      'state':'BOUNDED_EVENT_READING' if not conflicts else 'PROFILE_OR_METHOD_CONFLICT_PRESERVED',
      'profile':PROFILE,'primary_method':method,'primary':primary,'corroboration':corr,
      'conflicts':conflicts,'majority_vote':False,'probability':None,'guaranteed_outcome':False,
      'claim_boundary':'TRADITIONAL_DIVINATION_READING_NOT_EMPIRICAL_FORECAST'}
