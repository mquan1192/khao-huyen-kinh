PROFILE='ZIWEI_QUANSHU_TIMING_K1'

def evaluate(year_palace:str, trine_signals:list[dict]|None=None, opposite:dict|None=None):
    if not year_palace: return {'state':'MISSING_YEAR_PALACE','profile':PROFILE}
    trine_signals=trine_signals or []
    opposite=opposite or {}
    states=[str(x.get('state','UNRESOLVED')).upper() for x in trine_signals]+[str(opposite.get('state','UNRESOLVED')).upper()]
    a=states.count('ADVERSE'); f=states.count('FAVORABLE')
    if a and f: state='MIXED_THREE_DIRECTION_SIGNAL'
    elif a>=2: state='ADVERSE_THREE_DIRECTION_SIGNAL'
    elif f>=2: state='FAVORABLE_THREE_DIRECTION_SIGNAL'
    else: state='INSUFFICIENT_SALIENCE'
    return {'state':state,'profile':PROFILE,'year_palace':year_palace,'inputs':len(states),'probability':None,'deterministic_forecast':False}
