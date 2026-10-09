import random
def weighted_sample_without_replacement(weights,k,seed=0):
 rng=random.Random(seed);pool=dict(weights);out=[]
 for _ in range(min(k,len(pool))):
  total=sum(max(0,v) for v in pool.values())
  if total<=0:break
  t=rng.random()*total;c=0
  for x,v in sorted(pool.items()):
   c+=max(0,v)
   if c>=t:out.append(x);pool.pop(x);break
 return tuple(sorted(out))
def generate(weights,k,n_candidates=10,seed=0):
 seen=[]
 for i in range(n_candidates*3):
  c=weighted_sample_without_replacement(weights,k,seed+i)
  if len(c)==k and c not in seen:seen.append(c)
  if len(seen)>=n_candidates:break
 return seen
def jaccard(a,b):
 a,b=set(a),set(b);return len(a&b)/len(a|b) if a|b else 1.0
def diversify(cands,max_overlap=.7):
 out=[]
 for c in cands:
  if all(jaccard(c,x)<=max_overlap for x in out):out.append(c)
 return out
