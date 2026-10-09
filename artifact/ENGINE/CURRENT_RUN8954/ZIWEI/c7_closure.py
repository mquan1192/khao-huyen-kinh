ALLOWED={
'RESOLVED_WITHIN_HISTORICAL_PROFILE','RESOLVED_WITHIN_RECEIVED_PROFILE','RESOLVED_WITHIN_MODERN_PROFILE',
'PROFILE_SPLIT','DOC_CODE_DRIFT','BLOCKED_PRIMARY_PASSAGE','BLOCKED'}

def valid_state(x): return x in ALLOWED

def universalizable(states):
    return bool(states) and len(set(states))==1 and states[0].startswith('RESOLVED_WITHIN_HISTORICAL_PROFILE')

def must_preserve(state):
    return state in {'PROFILE_SPLIT','DOC_CODE_DRIFT','BLOCKED_PRIMARY_PASSAGE','BLOCKED'}

def cycle_closed(items):
    return bool(items) and all(valid_state(v) for v in items.values())

def next_cycle(pointer):
    if pointer!=8954: raise ValueError('unexpected pointer')
    return 8955
