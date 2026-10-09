REQUIRED=('epoch','location','time_scale','planetary_longitudes','lunar_node_profile','lunar_apogee_profile','ziqi_profile','zodiac_frame','mansion_frame','house_profile')
def gate(x):
 missing=[k for k in REQUIRED if k not in x]
 return {'status':'BLOCKED_MISSING_ASTRONOMICAL_PROFILE' if missing else 'INPUT_PROFILE_COMPLETE','missing':missing,'predictive_claim':False}
def frame_identity(a,b): return a==b
