def qualify(outer_folds,relative_skill,corrected_significant,stability,prospective_scored,real_dataset,min_outer=5,min_prospective=10):
 reasons=[]
 if not real_dataset:reasons.append('NO_REAL_IMMUTABLE_DATASET')
 if outer_folds<min_outer:reasons.append('INSUFFICIENT_OUTER_FOLDS')
 if relative_skill<=0:reasons.append('NO_BASELINE_SKILL')
 if not corrected_significant:reasons.append('MULTIPLE_TESTING_GATE_FAIL')
 if stability<.6:reasons.append('UNSTABLE_ACROSS_FOLDS')
 if reasons:return {'state':'NO_RELIABLE_PREDICTIVE_SIGNAL','reasons':reasons,'probability_claim':False}
 if prospective_scored<min_prospective:return {'state':'OUT_OF_SAMPLE_SIGNAL_CANDIDATE','reasons':['PROSPECTIVE_EVIDENCE_INSUFFICIENT'],'probability_claim':False}
 return {'state':'PROSPECTIVE_SIGNAL_CANDIDATE','reasons':[],'probability_claim':False}
