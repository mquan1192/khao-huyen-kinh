def audit_row(r):
 errors=[]
 if r['feature_available_at']>r['decision_time']:errors.append('FEATURE_FUTURE_LEAKAGE')
 if r['target_time']<=r['decision_time']:errors.append('TARGET_NOT_FUTURE')
 if r.get('revised_data') and not r.get('vintage_flagged'):errors.append('REVISION_VINTAGE_LEAKAGE')
 return errors
def audit_split(train_times,test_times):
 if not train_times or not test_times:return ['EMPTY_SPLIT']
 return [] if max(train_times)<min(test_times) else ['TRAIN_TEST_CHRONOLOGY_VIOLATION']
def pass_audit(rows,train_times,test_times): return not any(audit_row(r) for r in rows) and not audit_split(train_times,test_times)
