"""Run7504: DLR adapter capability preserves unresolved special paths."""
REQUIRED=('four_lessons','three_transmissions','profile')
OPEN_PATHS=('SHEHAI_DEPTH','SPECIAL_CONTINUATION_AFTER_KE','YIN_BAZHUAN','BIEZE','MAOXING','LIUSHISI_KE','BAIFA')
def envelope(state):
 missing=[k for k in REQUIRED if k not in state]
 if missing:return {'status':'BLOCKED_MISSING_STATE','missing':tuple(missing),'features':{}}
 unresolved=tuple(sorted(set(state.get('unresolved',()))|set(state.get('required_open_paths',()))))
 status='PARTIAL' if unresolved else 'RESOLVED_PROFILE_SPECIFIC'
 return {'status':status,'profile':state['profile'],'features':{'four_lessons':tuple(state['four_lessons']),'three_transmissions':tuple(state['three_transmissions'])},'unresolved':unresolved,'predictive_claim':False}
def can_claim_full(e):return e['status']=='RESOLVED_PROFILE_SPECIFIC' and not e.get('unresolved')
