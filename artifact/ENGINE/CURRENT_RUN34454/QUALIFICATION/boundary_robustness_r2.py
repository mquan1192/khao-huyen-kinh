from __future__ import annotations
PROFILE='LR_R_R2_BOUNDARY_ROBUSTNESS_V1'

def audit(result:dict)->dict:
 issues=[]
 def walk(v,path='$'):
  if isinstance(v,dict):
   for k,x in v.items():
    p=f'{path}.{k}'
    if k in {'release','canonical_promotion','empirical_validation','auto_execute','majority_vote','cross_profile_merge'} and x is True:issues.append({'path':p,'reason':f'{k.upper()}_TRUE'})
    if k in {'probability','forecast_probability','success_probability'} and x is not None:issues.append({'path':p,'reason':'UNQUALIFIED_PROBABILITY'})
    walk(x,p)
  elif isinstance(v,list):
   for i,x in enumerate(v):walk(x,f'{path}[{i}]')
 walk(result or {})
 return {'state':'BOUNDARY_ROBUSTNESS_PASS' if not issues else 'BOUNDARY_ROBUSTNESS_BLOCKED','profile':PROFILE,'issues':issues,'release':False,'canonical_promotion':False,'empirical_validation':False}
