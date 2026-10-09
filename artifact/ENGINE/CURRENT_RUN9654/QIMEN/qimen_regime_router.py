PROFILES={'CHAOOJIE_ZHIRUN':{'label':'超接置閏','provenance':'TRADITIONAL_WITNESS_BOUND'},'CHAIBU':{'label':'拆局補局','provenance':'TRADITIONAL_WITNESS_BOUND_RELATED_TO_CHAOJIE_ZHIRUN'},'FIXED_5DAY':{'label':'fixed-five-day','provenance':'COMPUTATIONAL_BASELINE_NOT_HISTORICAL_IDENTITY'}}
def route(profile,solar_term_time=None,futou_time=None):
 if profile not in PROFILES:return {'status':'BLOCKED_UNKNOWN_PROFILE'}
 if profile in {'CHAOOJIE_ZHIRUN','CHAIBU'} and (solar_term_time is None or futou_time is None):return {'status':'BLOCKED_NEEDS_EXACT_TIMES','profile':profile}
 return {'status':'PROFILE_SELECTED','profile':profile,'provenance':PROFILES[profile]['provenance']}
def same_tradition_identity(a,b): return False
