IMPACT={'MAIN_DOOR':4,'BED':4,'BEDROOM':3,'KITCHEN':3,'DESK':2,'ALTAR':2,'LIVING':1,'OTHER':1}
def rank(candidates,constraints=None):
 constraints=constraints or {}; budget=constraints.get('max_disruption',5)
 out=[]
 for c in candidates:
  disruption=3 if c.get('action','').startswith('RELOCATE') else 1
  if disruption<=budget: out.append({**c,'formal_priority':IMPACT.get(c.get('target'),1)-disruption/10,'priority_claim':'FORMAL_MODEL_NOT_TRADITIONAL_RANK'})
 return sorted(out,key=lambda x:x['formal_priority'],reverse=True)
