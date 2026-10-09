def build(profile_outputs, focus='GENERAL'):
    if not profile_outputs: return {'state':'INSUFFICIENT_PROFILE_OUTPUT','advice':[]}
    return {'state':'BOUNDED_TRADITIONAL_READING','focus':focus,'profiles':[x.get('profile') for x in profile_outputs],
            'claim_boundary':'TRADITIONAL_INTERPRETATION_NOT_FACT_OR_FORECAST',
            'guarantees':False,'unresolved':[x for x in profile_outputs if x.get('state','').startswith(('UNRESOLVED','BLOCKED'))]}
