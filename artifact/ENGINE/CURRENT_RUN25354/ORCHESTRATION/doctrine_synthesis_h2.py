STAGES=['MULTI_SCHOOL_KNOWLEDGE','HISTORICAL_PATTERNS','GOOD_BAD_PATTERNS','CURRENT_CONTEXT','STRATEGY','RISK_COUNTERMEASURE','EXECUTION']
def synthesize(knowledge,patterns=None,context=None):
 return {'stages':STAGES,'knowledge':knowledge,'patterns':patterns or [],'context':context or {},'strategy':[],'risks':[],'execution':[],'state':'SYNTHESIS_SCAFFOLD_READY'}
def add_action(syn,action,reason,evidence_class='FORMAL_MODEL'):
 syn={**syn};syn['strategy']=list(syn['strategy'])+[{'action':action,'reason':reason,'evidence_class':evidence_class}];return syn
