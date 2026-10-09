from collections import defaultdict
def ensemble(model_rankings):
 score=defaultdict(float)
 for name,ranking in model_rankings.items():
  n=max(1,len(ranking))
  for i,c in enumerate(ranking):score[tuple(c)]+=(n-i)/n
 return sorted(({'candidate':k,'score':v,'models':sum(tuple(k) in [tuple(x) for x in r] for r in model_rankings.values())} for k,v in score.items()),key=lambda x:(-x['score'],x['candidate']))
def equal_budget_gate(model_metric,null_metrics):
 if not null_metrics:return {'state':'UNRESOLVED_NO_NULL'}
 better=sum(model_metric>x for x in null_metrics);p=(1+sum(x>=model_metric for x in null_metrics))/(len(null_metrics)+1)
 return {'state':'EVALUATED','empirical_p_like':p,'beats_null_fraction':better/len(null_metrics),'predictive_claim':False}
