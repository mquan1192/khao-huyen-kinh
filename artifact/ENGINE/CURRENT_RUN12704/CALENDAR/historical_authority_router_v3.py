def route(year, jurisdiction=None, available_profiles=()):
    profiles=set(available_profiles)
    if not profiles: return {'status':'NO_EXECUTABLE_TABLE','profile':None}
    if len(profiles)>1 and not jurisdiction: return {'status':'AMBIGUOUS_JURISDICTION','profile':None}
    if jurisdiction:
        eligible=[p for p in profiles if p.startswith(jurisdiction+':')]
        if len(eligible)==1: return {'status':'ROUTABLE','profile':eligible[0]}
        if len(eligible)>1: return {'status':'AMBIGUOUS_AUTHORITY','profile':None}
        return {'status':'NO_MATCHING_JURISDICTION','profile':None}
    return {'status':'ROUTABLE','profile':next(iter(profiles))}
def allow_qing_fallback_for_vietnam(): return False
def allow_modern_vn_fallback_for_historical(): return False
