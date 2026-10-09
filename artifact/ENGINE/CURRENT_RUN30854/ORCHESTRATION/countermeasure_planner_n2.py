ALLOWED_EVIDENCE={'TRADITIONAL_RULE','SOURCE_INTERPRETATION','FORMAL_MODEL','COMPUTATIONAL_FACT','PRACTICAL_CONSTRAINT'}

def gate_action(a):
 e=a.get('evidence_class')
 if e not in ALLOWED_EVIDENCE:return {'state':'BLOCKED_UNSUPPORTED_EVIDENCE','action':a}
 if e in {'TRADITIONAL_RULE','SOURCE_INTERPRETATION'} and not a.get('profile_or_source'):
  return {'state':'BLOCKED_MISSING_PROFILE_SOURCE','action':a}
 if a.get('guaranteed_outcome') is True:return {'state':'BLOCKED_GUARANTEE_CLAIM','action':a}
 return {'state':'ACCEPTED','action':a}

def priority(a):
 # Lower is better. Formal practical ordering only, not traditional truth weight.
 risk=float(a.get('risk',5));cost=float(a.get('cost',5));rev=1 if a.get('reversible',False) else 0
 return (risk*3)+(cost)-(rev*2)

def plan(actions):
 accepted=[];blocked=[]
 for a in actions:
  g=gate_action(a)
  (accepted if g['state']=='ACCEPTED' else blocked).append(g)
 accepted=sorted(accepted,key=lambda g:(priority(g['action']),str(g['action'].get('action'))))
 return {'state':'READY' if accepted else 'NO_EXECUTABLE_ACTIONS','accepted':accepted,'blocked':blocked,'priority_model':'FORMAL_PRACTICAL_MODEL','guaranteed_outcomes':False}
