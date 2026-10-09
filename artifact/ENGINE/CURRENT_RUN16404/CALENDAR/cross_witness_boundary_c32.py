def r2200_print_window(evidence):
    lo=evidence.get('earliest_print_year'); hi=evidence.get('latest_print_year')
    return {'state':'UNCERTAINTY_INTERVAL','years':(lo,hi)} if lo and hi and lo!=hi else {'state':'EXACT' if lo else 'UNKNOWN','years':(lo,hi)}
def authority_value(kind):
    return {'historical_used':3,'legal_normative':2,'precomputed_future':1,'metadata_only':0}.get(kind,0)
def same_calendar_claim(a,b): return a.get('table_hash') is not None and a.get('table_hash')==b.get('table_hash')
def infer_table_from_description(): return False
