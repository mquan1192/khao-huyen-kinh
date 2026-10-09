def geometry(payload):
 if payload.get('sitting_bearing') is None or payload.get('facing_bearing') is None:return {'state':'FAIL_CLOSED_GEOMETRY'}
 return {'state':'OK'}
def date_boundary(local_time,timezone,day_boundary_profile=None):
 if not timezone:return {'state':'FAIL_CLOSED_TIMEZONE'}
 if str(local_time)[11:13]=='23' and not day_boundary_profile:return {'state':'FAIL_CLOSED_DAY_BOUNDARY_AMBIGUITY'}
 return {'state':'OK'}
def historical_calendar(mode,table_ready):
 if mode=='HISTORICAL_VN' and not table_ready:return {'state':'FAIL_CLOSED_BLOCKED_BY_TABLE'}
 return {'state':'OK'}
