from collections import Counter,defaultdict
def graph(rows):
 node=Counter();edge=Counter()
 for row in rows:
  a=sorted(set(row));node.update(a)
  for i in range(len(a)):
   for j in range(i+1,len(a)):edge[(a[i],a[j])]+=1
 return {'nodes':node,'edges':edge}
def neighbors(g,x,min_count=1):
 out=[]
 for (a,b),v in g['edges'].items():
  if v>=min_count and x in (a,b):out.append((b if a==x else a,v))
 return sorted(out,key=lambda z:(-z[1],z[0]))
def pair_lift(g,a,b,n_rows):
 p=g['edges'].get(tuple(sorted((a,b))),0)/n_rows;pa=g['nodes'].get(a,0)/n_rows;pb=g['nodes'].get(b,0)/n_rows
 return 0.0 if not pa or not pb else p/(pa*pb)
