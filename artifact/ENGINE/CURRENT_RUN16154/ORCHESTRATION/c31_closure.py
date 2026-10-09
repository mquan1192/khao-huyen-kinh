def closure(registries):
    blockers={r['domain']:r['state'] for r in registries}
    return {'cycle':'C31','state':'CLOSED_EVIDENCE_FIRST','blockers':blockers,'may_open_c32':True}
def can_spend_operator_budget(item): return item.get('evidence') in {'DIRECT_TEXT','DIRECT_PAGE_TRANSCRIPTION'}
def empirical_state(): return 'NO_RELIABLE_BASIS_NO_REAL_DATASET'
