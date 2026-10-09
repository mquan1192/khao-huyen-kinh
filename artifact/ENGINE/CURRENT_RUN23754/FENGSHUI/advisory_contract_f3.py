def wrap(action,source_profile,intended_effect):
 if not source_profile:return {'state':'BLOCKED_NO_SOURCE_PROFILE'}
 return {'state':'ADVISORY_CANDIDATE','action':action,'source_profile':source_profile,'traditional_intended_effect':intended_effect,'empirical_causality_claim':False,'guarantee':False}
