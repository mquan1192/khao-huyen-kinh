PROFILE='BAZI_TIMING_OVERLAY_K2'

def overlay(dayun:dict, liunian:dict):
    ds=dayun.get('state','UNRESOLVED'); ys=liunian.get('state','UNRESOLVED')
    good='SUPPORTS_NATAL_FAVORABLE'; bad='ACTIVATES_NATAL_UNFAVORABLE'
    if ds==good and ys==good: state='COMPOUND_SUPPORT_SIGNAL'
    elif ds==bad and ys==bad: state='COMPOUND_ADVERSE_SIGNAL'
    elif {ds,ys}=={good,bad}: state='MIXED_TIMING_SIGNAL'
    else: state='PARTIAL_OR_UNRESOLVED_TIMING'
    return {'state':state,'profile':PROFILE,'dayun':dayun,'liunian':liunian,'deterministic_event':False,'probability':None,'claim_boundary':'TRADITIONAL_TIMING_INTERACTION_NOT_EMPIRICAL_FORECAST'}
