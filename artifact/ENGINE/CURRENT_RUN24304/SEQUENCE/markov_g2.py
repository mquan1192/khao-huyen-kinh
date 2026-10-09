from collections import defaultdict,Counter
def transition_counts(seq,order=1):
 if order<1: raise ValueError('order>=1')
 d=defaultdict(Counter)
 for i in range(order,len(seq)):d[tuple(seq[i-order:i])][seq[i]]+=1
 return d
def next_distribution(seq,order=1):
 d=transition_counts(seq,order);ctx=tuple(seq[-order:]);c=d.get(ctx,Counter());n=sum(c.values())
 return {} if not n else {k:v/n for k,v in c.items()}
def motifs(seq,k=3):
 c=Counter(tuple(seq[i:i+k]) for i in range(0,max(0,len(seq)-k+1)))
 return c
