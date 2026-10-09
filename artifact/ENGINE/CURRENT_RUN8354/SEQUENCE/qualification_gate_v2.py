"""Run8354: empirical qualification gate; absence of real evidence yields NO_RELIABLE_BASIS."""
def qualify(e):
 if not e.get('real_frozen_dataset'):return {'status':'NO_RELIABLE_BASIS','reason':'no real frozen dataset','probability_claim':False}
 req=('frozen_before_holdout','walkforward_complete','baseline_superiority','multiple_testing_controlled')
 miss=[k for k in req if not e.get(k)]
 if miss:return {'status':'EXPERIMENTAL_UNQUALIFIED','missing':tuple(miss),'probability_claim':False}
 if e.get('prospective_complete'):
  prob=bool(e.get('probability_gate'))
  return {'status':'QUALIFIED_PROSPECTIVE_CANDIDATE','probability_claim':prob}
 return {'status':'QUALIFIED_EXPERIMENTAL_CANDIDATE','probability_claim':False}
