def route(parallel_authorities, jurisdiction, ready_tables):
    if ready_tables<=0: return 'TABLE_NOT_READY'
    if parallel_authorities and not jurisdiction: return 'AMBIGUOUS_JURISDICTION'
    return 'ROUTABLE'
def allow_qing_fallback(): return False
def allow_modern_vn_fallback(): return False
def next_pointer(p):
    if p!=9154: raise ValueError('unexpected pointer')
    return 9155
