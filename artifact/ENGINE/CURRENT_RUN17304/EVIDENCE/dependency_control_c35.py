def independent_units(items):
 seen=set();out=[]
 for x in items:
  root=x.get('source_root') or x.get('witness_id')
  if root not in seen:
   seen.add(root);out.append(x)
 return out
def aggregate(items):
 units=independent_units(items)
 profiles={x.get('profile') for x in units if x.get('profile')}
 if len(profiles)>1:return {'status':'PROFILE_CONFLICT','independent_count':len(units),'score':None}
 return {'status':'DESCRIPTIVE_ONLY','independent_count':len(units),'score':len(units)}
def probability_claim_allowed(): return False
