PROFILES={
 'XINGYAO_29D_PER_DEGREE': {'days_per_degree':29.0,'approx_years_per_cycle':29},
 'TUSHUBIAN_28Y_CYCLE': {'approx_years_per_cycle':28,'days_per_degree':None},
}

def relative_degrees(days, profile='XINGYAO_29D_PER_DEGREE'):
    p=PROFILES.get(profile)
    if not p or p['days_per_degree'] is None: return {'status':'PROFILE_NOT_RELATIVE_DEGREE_EXECUTABLE'}
    return {'status':'READY','degrees':days/p['days_per_degree'],'profile':profile}

def cycle_years(profile):
    return PROFILES[profile]['approx_years_per_cycle'] if profile in PROFILES else None

def astronomical_identity_claimed(): return False
