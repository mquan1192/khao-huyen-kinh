def route(request,profiles):
 if not request.get('jurisdiction') or request.get('year') is None:return {'state':'BLOCKED_MISSING_INPUT'}
 matches=[p for p in profiles if p.get('jurisdiction')==request['jurisdiction'] and p.get('start',-10**9)<=request['year']<=p.get('end',10**9)]
 if not matches:return {'state':'BLOCKED_BY_AUTHORITY','fallback':None}
 if len(matches)>1:return {'state':'AUTHORITY_CONFLICT','profiles':[p['id'] for p in matches],'fallback':None}
 p=matches[0]
 if p.get('requires_table') and not p.get('table_ready'):return {'state':'BLOCKED_BY_TABLE','profile':p['id'],'fallback':None}
 return {'state':'ROUTED','profile':p['id'],'fallback':None}
