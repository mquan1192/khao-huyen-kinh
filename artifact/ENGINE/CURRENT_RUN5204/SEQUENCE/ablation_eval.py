def paired_increment(base,aug):
 if len(base)!=len(aug):raise ValueError('same folds required')
 diffs=tuple(a-b for a,b in zip(aug,base));return {'folds':len(diffs),'mean_increment':sum(diffs)/len(diffs) if diffs else None,'diffs':diffs}
def decision(x,epsilon=0):
 m=x['mean_increment']
 if m is None:return 'INCONCLUSIVE'
 if m>epsilon:return 'IMPROVED'
 if m<-epsilon:return 'DEGRADED'
 return 'NO_INCREMENT'
