PROFILES={
 'QUANSHU_WIKISOURCE': {'台輔':('午','FORWARD'),'封誥':('寅','FORWARD')},
 'IZTRO_MAIN_OBSERVED_2026_09_12': {'台輔':('午','FORWARD'),'封誥':('寅','FORWARD')},
 'PRIOR_DOC_REVERSE_FROM_YIN': {'封誥':('寅','REVERSE')},
}

def route(profile, star):
    if profile not in PROFILES: return {'status':'UNKNOWN_PROFILE','executable':False}
    if star not in PROFILES[profile]: return {'status':'MISSING_RULE_IN_PROFILE','executable':False}
    start,direction=PROFILES[profile][star]
    executable=profile!='PRIOR_DOC_REVERSE_FROM_YIN'
    return {'status':'READY' if executable else 'DOCUMENTATION_ONLY_UNBOUND','start':start,'direction':direction,'executable':executable}

def universal_default(): return None

def jielan_historical_identity_established(): return False
