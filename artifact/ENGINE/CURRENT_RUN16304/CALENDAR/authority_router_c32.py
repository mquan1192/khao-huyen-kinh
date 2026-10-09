def route(*,year,jurisdiction,evidence_profiles):
    eligible=[p for p in evidence_profiles if p.get('start')<=year<=p.get('end') and jurisdiction in p.get('jurisdictions',[])]
    if len(eligible)==1: return {'state':'PROFILE_IDENTIFIED_EVIDENCE_REQUIRED','profile':eligible[0]['id']}
    if len(eligible)>1: return {'state':'PARALLEL_AUTHORITY_CONFLICT','profiles':[p['id'] for p in eligible]}
    return {'state':'NO_AUTHORITY_PROFILE'}
def conversion_allowed(route_result,table_ready): return route_result['state']=='PROFILE_IDENTIFIED_EVIDENCE_REQUIRED' and bool(table_ready)
def silent_modern_fallback(): return False
