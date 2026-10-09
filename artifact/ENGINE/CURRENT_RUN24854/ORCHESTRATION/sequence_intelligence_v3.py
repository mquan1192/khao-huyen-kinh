def result(dataset_type,diagnostics,candidates=None,qualification=None):
 supported={'UNORDERED_NUMBER_SET','ORDERED_NUMBER_SEQUENCE','SCALAR_TIME_SERIES','MULTIVARIATE_TIME_SERIES'}
 if dataset_type not in supported:return {'state':'BLOCKED_UNSUPPORTED_DATASET_TYPE'}
 q=qualification or {'state':'NO_RELIABLE_PREDICTIVE_SIGNAL','reasons':['NO_VALIDATION_REPORT']}
 return {'state':'ANALYSIS_COMPLETE','dataset_type':dataset_type,'diagnostics':diagnostics,'candidates':candidates or [],'predictive_state':q['state'],'qualification':q,'ranking_is_probability':False}
