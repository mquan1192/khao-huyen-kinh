MED={frozenset(('WOOD','EARTH')):'FIRE',frozenset(('FIRE','METAL')):'EARTH',frozenset(('EARTH','WATER')):'METAL'}
def mediator(a,b):
    k=frozenset((a,b))
    if k==frozenset(('METAL','WOOD')): return {'state':'BLOCKED_SOURCE_VARIANT','mediator':None}
    if k not in MED: return {'state':'UNSUPPORTED_PAIR','mediator':None}
    return {'state':'PROFILE_SUPPORTED','mediator':MED[k]}
