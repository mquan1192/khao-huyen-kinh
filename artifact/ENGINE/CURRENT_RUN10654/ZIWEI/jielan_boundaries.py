
def route_birth_boundary(*,is_leap_month:bool,late_zi:bool,leap_profile=None,late_zi_profile=None):
    if is_leap_month and leap_profile is None: return {'state':'BLOCKED_PROFILE_REQUIRED','axis':'LEAP_MONTH'}
    if late_zi and late_zi_profile is None: return {'state':'BLOCKED_PROFILE_REQUIRED','axis':'LATE_ZI'}
    return {'state':'ROUTABLE','leap_profile':leap_profile,'late_zi_profile':late_zi_profile}
def jielan_explicit_leap_policy(): return None
def jielan_explicit_late_zi_policy(): return None
