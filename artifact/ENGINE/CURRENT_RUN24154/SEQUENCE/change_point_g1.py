from statistics import mean
def best_mean_shift(xs,min_seg=3):
 if len(xs)<2*min_seg:return {'state':'INSUFFICIENT_DATA'}
 best=None
 for i in range(min_seg,len(xs)-min_seg+1):
  a,b=mean(xs[:i]),mean(xs[i:]);score=abs(a-b)
  if best is None or score>best['score']:best={'index':i,'left_mean':a,'right_mean':b,'score':score}
 return {'state':'CANDIDATE_ONLY',**best,'claim':'DIAGNOSTIC_NOT_CAUSAL_REGIME'}
def regime_label(xs,threshold):
 r=best_mean_shift(xs)
 return 'POSSIBLE_SHIFT' if r.get('score',0)>=threshold else 'NO_STRONG_SHIFT'
