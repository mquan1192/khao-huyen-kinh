PROFILE='ZIPING_ZHENQUAN_XINGYUN_K2'

def evaluate(luck_tokens:list[str], natal_profile:dict):
    if not natal_profile or not natal_profile.get('profile_id'):
        return {'state':'MISSING_NATAL_PROFILE','profile':PROFILE}
    fav=set(map(str,natal_profile.get('favorable_tokens',[])))
    bad=set(map(str,natal_profile.get('unfavorable_tokens',[])))
    if not fav and not bad:
        return {'state':'UNRESOLVED_NATAL_XIJI','profile':PROFILE,'natal_profile':natal_profile.get('profile_id')}
    toks=set(map(str,luck_tokens or [])); hit_f=sorted(toks&fav); hit_b=sorted(toks&bad)
    if hit_f and hit_b: state='MIXED_XIJI_INTERACTION'
    elif hit_f: state='SUPPORTS_NATAL_FAVORABLE'
    elif hit_b: state='ACTIVATES_NATAL_UNFAVORABLE'
    else: state='NO_CLASSIFIED_INTERACTION'
    return {'state':state,'profile':PROFILE,'natal_profile':natal_profile['profile_id'],'favorable_hits':hit_f,'unfavorable_hits':hit_b,'probability':None,'guaranteed_outcome':False}
