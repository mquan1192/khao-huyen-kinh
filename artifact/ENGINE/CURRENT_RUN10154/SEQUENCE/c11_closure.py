def state(real_dataset_present=False): return 'CLOSED_INFRASTRUCTURE_READY_BLOCKED_NO_REAL_DATASET' if not real_dataset_present else 'READY_FOR_EMPIRICAL_EXECUTION'
def claims_allowed(real_dataset_present=False,frozen=False,chronology_ok=False,holdout_scored=False,beats_null=False,dependency_audited=False): return all((real_dataset_present,frozen,chronology_ok,holdout_scored,beats_null,dependency_audited))
def next_pointer(p):
 if p!=10154: raise ValueError
 return 10155
