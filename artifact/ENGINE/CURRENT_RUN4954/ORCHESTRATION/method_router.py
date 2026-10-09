MATERIALIZED=('ZIWEI','CALENDAR_GANZHI','MEIHUA','NUMEROLOGY','JIUGONG','DALIUREN')
NOT_MATERIALIZED=('QIMEN','TAIYI','FENG_SHUI')
def route(method,state=None):
 if method in NOT_MATERIALIZED:return {'method':method,'status':'NOT_MATERIALIZED'}
 if method not in MATERIALIZED:return {'method':method,'status':'UNKNOWN_METHOD'}
 if method in {'ZIWEI','DALIUREN'} and state and state.get('unresolved'): return {'method':method,'status':'PARTIAL','unresolved':tuple(state['unresolved'])}
 return {'method':method,'status':'AVAILABLE'}
def closure_matrix(): return {m:route(m) for m in MATERIALIZED+NOT_MATERIALIZED}
