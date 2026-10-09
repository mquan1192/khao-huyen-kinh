"""Run7854: descriptive mathematical morphology; discovery is not validation."""
from collections import Counter
def features(seq):
 s=tuple(map(int,seq)); dif=tuple(b-a for a,b in zip(s,s[1:]));
 return {'n':len(s),'sum':sum(s),'parity':tuple(x%2 for x in s),'differences':dif,'residue3':tuple(x%3 for x in s),'range':(max(s)-min(s)) if s else 0}
def pair_counts(rows):
 c=Counter()
 for seq in rows:
  vals=sorted(set(seq))
  for i,a in enumerate(vals):
   for b in vals[i+1:]:c[(a,b)]+=1
 return c
def discover(rows,min_support=2):
 pc=pair_counts(rows); return {'pair_patterns':tuple(sorted((k,v) for k,v in pc.items() if v>=min_support)),'discovery_only':True,'validated':False}
