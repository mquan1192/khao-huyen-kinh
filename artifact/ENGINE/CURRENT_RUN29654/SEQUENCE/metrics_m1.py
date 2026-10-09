import math
def mae(y,p):
 if len(y)!=len(p) or not y:return None
 return sum(abs(a-b) for a,b in zip(y,p))/len(y)
def rmse(y,p):
 if len(y)!=len(p) or not y:return None
 return math.sqrt(sum((a-b)**2 for a,b in zip(y,p))/len(y))
def brier_binary(y,p):
 if len(y)!=len(p) or not y:return None
 if any(x<0 or x>1 for x in p):raise ValueError('probability range')
 return sum((a-b)**2 for a,b in zip(y,p))/len(y)
def logloss_binary(y,p,eps=1e-12):
 if len(y)!=len(p) or not y:return None
 s=0.0
 for a,b in zip(y,p):
  b=min(1-eps,max(eps,b));s-=a*math.log(b)+(1-a)*math.log(1-b)
 return s/len(y)
def skill(score,baseline,lower_is_better=True):
 if baseline==0:return {'state':'UNRESOLVED_ZERO_BASELINE'}
 delta=(baseline-score)/abs(baseline) if lower_is_better else (score-baseline)/abs(baseline)
 return {'state':'EVALUATED','relative_skill':delta,'beats_baseline':delta>0}
