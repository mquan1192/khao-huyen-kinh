def route(*,era=None,jurisdiction=None,profile=None,required_profile=None,table_ready=False):
 if not era or not jurisdiction:return {'status':'CONTEXT_INCOMPLETE'}
 if required_profile and profile!=required_profile:return {'status':'PROFILE_CONFLICT'}
 if jurisdiction=='HISTORICAL_VIETNAM_CALENDAR' and not table_ready:return {'status':'BLOCKED_BY_TABLE'}
 return {'status':'CONTEXT_ROUTE_READY'}
def fallback_to_modern_allowed(): return False
