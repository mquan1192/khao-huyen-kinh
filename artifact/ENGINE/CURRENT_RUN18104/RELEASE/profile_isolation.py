REQUIRES_EXPLICIT={'ziwei','qimen','dlr','taiyi','qizheng','xjbf','feng_shui'}
DEFAULTS={'historical_vietnam_calendar':None}
def select(module,profile=None,available=()):
 if module=='historical_vietnam_calendar':return {'status':'MODULE_DISABLED_BLOCKED_BY_TABLE'}
 if module not in REQUIRES_EXPLICIT:return {'status':'UNKNOWN_MODULE_BLOCKED'}
 if not profile:return {'status':'PROFILE_REQUIRED'}
 if profile not in set(available):return {'status':'PROFILE_NOT_AVAILABLE'}
 return {'status':'PROFILE_SELECTED','module':module,'profile':profile,'state_key':f'{module}:{profile}'}
def merge_state(a,b):
 if a.get('state_key')!=b.get('state_key'):return {'status':'CROSS_PROFILE_MERGE_BLOCKED'}
 return {'status':'SAME_PROFILE_MERGE_ALLOWED'}
