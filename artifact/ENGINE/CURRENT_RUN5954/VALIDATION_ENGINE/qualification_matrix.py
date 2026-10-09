def qualify_method(e):
    required=('clean_holdout','walkforward_stable','baseline_beaten','multiple_testing_controlled','dependency_accounted')
    missing=[k for k in required if not e.get(k,False)]
    prospective=e.get('prospective_evidence',False)
    if missing:
        return {'status':'NO_RELIABLE_BASIS','missing':tuple(missing),'predictive_claim':False}
    if not prospective:
        return {'status':'QUALIFIED_EXPERIMENTAL_CANDIDATE','missing':('prospective_evidence',),'predictive_claim':False}
    return {'status':'QUALIFIED_PROSPECTIVE_CANDIDATE','missing':(),'predictive_claim':True}

def probability_qualification(e):
    if not e.get('probabilistic_output'): return {'status':'NOT_APPLICABLE'}
    req=('calibration_validated','proper_score_baseline_beaten')
    missing=tuple(k for k in req if not e.get(k,False))
    return {'status':'PROBABILITY_QUALIFIED' if not missing else 'PROBABILITY_NOT_QUALIFIED','missing':missing}
