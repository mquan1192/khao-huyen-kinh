def dlr_features(state):
    required={'four_lessons','three_transmissions','profile'}
    if not required<=state.keys(): return {'status':'BLOCKED_MISSING_DLR_STATE','features':{}}
    unresolved=tuple(state.get('unresolved',()))
    return {'status':'PARTIAL' if unresolved else 'RESOLVED','features':{'profile':state['profile'],'four_lessons':tuple(state['four_lessons']),'three_transmissions':tuple(state['three_transmissions'])},'unresolved':unresolved,'dependencies':('calendar_state','dlr_operator_profile')}
