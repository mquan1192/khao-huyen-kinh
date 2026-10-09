def plan(findings):
 actions=[]
 for f in findings:
  if f.get('practical_action'):
   actions.append({'action':f['practical_action'],'basis':f.get('evidence_class','INTERPRETATION'),'traditional_intent':f.get('traditional_intent'),'guaranteed_outcome':False})
 return {'actions':actions,'metaphysical_claim_separate':True,'execution_ready':bool(actions)}
def sort_actions(actions):
 return sorted(actions,key=lambda x:(x.get('cost',999),x.get('reversibility',0)*-1))
