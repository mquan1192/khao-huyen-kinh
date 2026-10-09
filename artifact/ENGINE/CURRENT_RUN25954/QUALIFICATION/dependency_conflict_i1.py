def vote_attempt(outputs):
 roots=[frozenset(o.get('roots',[])) for o in outputs]
 dup=any(roots[i] and roots[i]<=set().union(*roots[:i]) for i in range(1,len(roots)))
 return {'state':'FAIL_CLOSED_DEPENDENT_VOTE' if dup else 'INDEPENDENT_OUTPUTS','majority_score':None}
def contradiction(a,b):
 if a.get('profile')!=b.get('profile') and a.get('finding')!=b.get('finding'):return {'state':'PROFILE_SPLIT_REQUIRED','resolved':False}
 return {'state':'NO_MATERIAL_CONFLICT','resolved':True}
