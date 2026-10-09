def brier(probs,outcomes):
 if len(probs)!=len(outcomes) or not probs:return None
 return sum((p-y)**2 for p,y in zip(probs,outcomes))/len(probs)
def calibration_bins(probs,outcomes,bins=5):
 if len(probs)!=len(outcomes):raise ValueError('length')
 out=[]
 for i in range(bins):
  lo,hi=i/bins,(i+1)/bins;idx=[j for j,p in enumerate(probs) if lo<=p<(hi if i<bins-1 else hi+1e-12)]
  if idx:out.append({'lo':lo,'hi':hi,'mean_pred':sum(probs[j] for j in idx)/len(idx),'freq':sum(outcomes[j] for j in idx)/len(idx),'n':len(idx)})
 return out
def fold_stability(metrics):
 if not metrics:return 0.0
 wins=sum(x>0 for x in metrics);return wins/len(metrics)
