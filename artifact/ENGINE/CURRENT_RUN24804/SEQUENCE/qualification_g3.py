def qualify(folds,model_score,baseline_score,corrected_significant,stability,prospective_runs=0,min_folds=5):
 reasons=[]
 if folds<min_folds:reasons.append('INSUFFICIENT_FOLDS')
 if model_score<=baseline_score:reasons.append('NO_BASELINE_SKILL')
 if not corrected_significant:reasons.append('MULTIPLE_TESTING_GATE_FAIL')
 if stability<.6:reasons.append('UNSTABLE_ACROSS_FOLDS')
 if reasons:return {'state':'NO_RELIABLE_PREDICTIVE_SIGNAL','reasons':reasons,'probability_claim':False}
 level='PROSPECTIVE_SIGNAL_CANDIDATE' if prospective_runs>=10 else 'OUT_OF_SAMPLE_SIGNAL_CANDIDATE'
 return {'state':level,'reasons':[],'probability_claim':False,'prospective_runs':prospective_runs}
