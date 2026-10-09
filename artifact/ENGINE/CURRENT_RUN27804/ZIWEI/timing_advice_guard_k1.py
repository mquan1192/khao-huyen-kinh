FORBIDDEN=('CERTAIN_DEATH','CERTAIN_ILLNESS','GUARANTEED_WEALTH','GUARANTEED_EVENT')

def guard(signal:dict|None):
    signal=signal or {}
    raw=str(signal.get('text',''))
    tags=[str(x).upper() for x in signal.get('tags',[])]
    blocked=[x for x in FORBIDDEN if x in tags]
    severity='SEVERE_TRADITIONAL_ADVERSE' if signal.get('state') in {'ADVERSE','TRADITIONAL_COMPOUND_ADVERSE_SIGNAL'} else 'BOUNDED'
    return {'state':'BLOCKED_OVERCLAIM' if blocked else 'READY_BOUNDED','blocked':blocked,'severity':severity,'render_as_fact':False,'raw_preserved_for_audit':bool(raw)}

def integrate(structural:dict, timing:dict):
    return {'state':'BOUNDED_PERSONAL_READING','structural':structural,'timing':timing,'guarantees':False,'medical_claim':False,'financial_guarantee':False}
