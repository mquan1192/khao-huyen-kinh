"""Run7654: source-readiness gate for later methods."""
LEVELS=('NOT_RESEARCHED','SOURCE_LEADS','WITNESS_PROFILED','OPERATOR_PARTIAL','EXECUTABLE_PROFILE')
def gate(method,state):
 if state not in LEVELS:raise ValueError('bad state')
 return {'method':method,'state':state,'feature_emission': state in ('OPERATOR_PARTIAL','EXECUTABLE_PROFILE'),'strong_execution':state=='EXECUTABLE_PROFILE','predictive_claim':False}
def route(registry):return tuple(gate(k,v) for k,v in sorted(registry.items()))
