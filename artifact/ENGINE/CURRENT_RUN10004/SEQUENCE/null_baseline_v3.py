def baseline_required(metric): return {'status':'BASELINE_REQUIRED','metric':metric,'models':['frequency','permutation','time-shift']}
def may_report_lift(real_dataset,holdout_scored,beats_null): return bool(real_dataset and holdout_scored and beats_null)
def ranking_is_probability(): return False
