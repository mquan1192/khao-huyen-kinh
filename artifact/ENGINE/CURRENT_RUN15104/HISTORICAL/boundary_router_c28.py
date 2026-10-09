def resolve_leap(month,is_leap,profile=None):
 if not is_leap:return month
 if profile is None or profile=='BLOCK_IF_UNSPECIFIED':return {'state':'BLOCKED_BY_PROFILE'}
 if profile=='FOLLOWING_MONTH':return month+1
 if profile=='SPLIT_AT_MIDPOINT':return {'state':'PROFILE_REQUIRES_DAY_POSITION'}
 raise ValueError('unknown leap profile')
def resolve_late_zi(hour,day,profile=None):
 if hour!=23:return day
 if profile is None or profile=='BLOCK_IF_UNSPECIFIED':return {'state':'BLOCKED_BY_PROFILE'}
 if profile=='NEXT_DAY':return day+1
 if profile=='SAME_DAY':return day
 raise ValueError('unknown late-Zi profile')
def calendar_boundary(authority=None): return {'state':'BLOCKED_NO_AUTHORITY'} if not authority else {'state':'ROUTED','authority':authority}
