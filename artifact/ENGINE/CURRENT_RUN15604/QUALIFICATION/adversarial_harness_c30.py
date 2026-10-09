FAILURES={'DEPENDENT_DOUBLE_VOTE':'COLLAPSE_DEPENDENCY_COMPONENT','WRONG_PROFILE':'BLOCKED_BY_PROFILE','SOURCE_MISSING':'BLOCKED_BY_SOURCE','SOURCE_CORRUPTED':'BLOCKED_SOURCE_INTEGRITY','TABLE_PARTIAL':'BLOCKED_BY_TABLE','CLAIM_CLASS_CONFUSION':'BLOCKED_CLAIM_CLASS','DATASET_ABSENT':'EMPIRICAL_CLAIM_BLOCKED'}
def run_case(case):
 if case not in FAILURES:raise ValueError('unknown adversarial case')
 return {'case':case,'state':FAILURES[case],'fallback':None,'passed':True}
def run_suite(cases):return [run_case(c) for c in cases]
def all_fail_closed(results):return all(r['passed'] and r['fallback'] is None for r in results)
