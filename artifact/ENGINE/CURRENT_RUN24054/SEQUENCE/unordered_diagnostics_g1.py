from collections import Counter
from math import log2
def frequencies(rows): return Counter(x for row in rows for x in set(row))
def pair_frequencies(rows):
 c=Counter()
 for row in rows:
  a=sorted(set(row))
  for i in range(len(a)):
   for j in range(i+1,len(a)): c[(a[i],a[j])]+=1
 return c
def gap_distribution(rows):
 c=Counter()
 for row in rows:
  a=sorted(set(row))
  for x,y in zip(a,a[1:]):c[y-x]+=1
 return c
def membership_entropy(rows):
 if not rows:return 0.0
 f=frequencies(rows);n=len(rows);e=0.0
 for v in f.values():
  p=v/n
  if 0<p<1:e+=-(p*log2(p)+(1-p)*log2(1-p))
 return e
