def holm(pvals,alpha=.05):
 pairs=sorted(enumerate(pvals),key=lambda x:x[1]);reject=[False]*len(pvals);stopped=False
 for rank,(idx,p) in enumerate(pairs):
  threshold=alpha/(len(pvals)-rank)
  if not stopped and p<=threshold:reject[idx]=True
  else:stopped=True
 return {'reject':reject,'alpha':alpha,'method':'HOLM_BONFERRONI'}
def min_corrected_gate(pvals,alpha=.05):return any(holm(pvals,alpha)['reject'])
