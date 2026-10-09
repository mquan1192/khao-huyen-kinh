from itertools import combinations
def discover_item_lift(observations,min_support=2):
 n=len(observations);counts={}
 for o in observations:
  for x in set(o):counts[x]=counts.get(x,0)+1
 pairs={}
 for o in observations:
  for p in combinations(sorted(set(o)),2):pairs[p]=pairs.get(p,0)+1
 out=[]
 for (a,b),c in pairs.items():
  if c>=min_support:
   expected=counts[a]*counts[b]/n if n else 0
   out.append({'pair':(a,b),'support':c,'lift':c/expected if expected else None,'status':'DISCOVERY_ONLY'})
 return tuple(sorted(out,key=lambda x:(-(x['lift'] or 0),x['pair'])))
def trial_count(space): return len(space)
