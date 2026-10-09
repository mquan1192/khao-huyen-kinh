def tokens(c):
 out=set()
 for k in ('work','witness','profile','dataset','derived_from'):
  v=c.get(k); vals=v if isinstance(v,list) else [v]
  out|={f'{k}:{x}' for x in vals if x}
 return out
def dependent_pairs(claims):
 out=[]
 for i,a in enumerate(claims):
  for b in claims[i+1:]:
   shared=tokens(a)&tokens(b)
   if shared: out.append((a['id'],b['id'],tuple(sorted(shared))))
 return out
def effective_votes(claims):
 # union-find by any dependency token
 parent={c['id']:c['id'] for c in claims}
 def f(x):
  while parent[x]!=x: parent[x]=parent[parent[x]];x=parent[x]
  return x
 def u(a,b):
  a,b=f(a),f(b)
  if a!=b:parent[b]=a
 for a,b,_ in dependent_pairs(claims):u(a,b)
 return len({f(x) for x in parent})
