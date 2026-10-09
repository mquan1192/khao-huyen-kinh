def symbolic_boost_allowed(rule_eval): return rule_eval.get('status')=='PASSED_HOLDOUT'
def combine(numerical,symbolic,rule_eval,weight=.0):
 if weight and not symbolic_boost_allowed(rule_eval): return {'status':'BLOCKED_SYMBOLIC_BOOST','scores':dict(numerical)}
 keys=set(numerical)|set(symbolic);return {'status':'REQUIRES_OWN_WALKFORWARD','scores':{k:numerical.get(k,0)+weight*symbolic.get(k,0) for k in keys}}
def ensemble_validated(result): return result.get('evaluation')=='PASSED_WALKFORWARD'
