def resident(payload):
 keep={k:payload.get(k) for k in ('birth_year','sex_profile','priority') if payload.get(k) is not None}
 return {'state':'OPTIONAL_PROFILE_CAPTURED' if keep else 'NO_RESIDENT_PROFILE','data':keep,'persistent':False,'minggua_computed':False,'warning':'NO_MINGGUA_OPERATOR_IN_THIS_PROFILE'}
