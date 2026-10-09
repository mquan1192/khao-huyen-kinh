def prospective_gate(real_dataset_frozen,frozen_before_event,untouched_holdout,registered_hypothesis):
 ok=all((real_dataset_frozen,frozen_before_event,untouched_holdout,registered_hypothesis));return {'status':'PROSPECTIVE_ELIGIBLE' if ok else 'BLOCKED_PROSPECTIVE_CRITERIA'}
def calibration_allowed(real_outcomes,evaluation_scored): return bool(real_outcomes and evaluation_scored)
