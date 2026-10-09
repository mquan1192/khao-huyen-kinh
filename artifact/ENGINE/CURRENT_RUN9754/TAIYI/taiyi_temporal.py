PRIMARY_SCALE={'KING':'YEAR','OFFICIAL':'MONTH','ADMIN':'DAY'};KNOWN_ROLES={'KING','OFFICIAL','ADMIN','ORDINARY'}
def primary_scale(role): return PRIMARY_SCALE.get(role)
def allowed_scales(role):
 if role not in KNOWN_ROLES:return None
 p=primary_scale(role);return [p,'TIME'] if p else ['TIME']
def route(role,requested_scale=None):
 allowed=allowed_scales(role)
 if allowed is None:return {'status':'BLOCKED_UNKNOWN_ROLE'}
 scale=requested_scale or primary_scale(role) or 'TIME'
 if scale not in allowed:return {'status':'BLOCKED_ROLE_SCALE_MISMATCH','allowed_scales':allowed}
 return {'status':'PROFILE_SELECTED','scale':scale,'allowed_scales':allowed,'time_common_to_all':True}
def interchangeable(a,b): return False
