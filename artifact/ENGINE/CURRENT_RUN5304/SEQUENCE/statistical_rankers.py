from collections import Counter
def frequency_scores(history):
 c=Counter(x for o in history for x in o);return dict(c)
def recency_scores(history):
 out={}
 for i,o in enumerate(history,1):
  for x in o:out[x]=i
 return out
def pair_scores(history):
 c=Counter()
 from itertools import combinations
 for o in history:
  for p in combinations(sorted(set(o)),2):c[p]+=1
 return dict(c)
def hybrid_number_scores(history,weights=(1,1)):
 f=frequency_scores(history);r=recency_scores(history);keys=set(f)|set(r);return {k:weights[0]*f.get(k,0)+weights[1]*r.get(k,0) for k in keys}
def rank_numbers(scores): return tuple(k for k,v in sorted(scores.items(),key=lambda kv:(-kv[1],kv[0])))
