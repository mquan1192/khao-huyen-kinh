import random
def random_candidate(universe,k,rng):return tuple(sorted(rng.sample(list(universe),k)))
def null_best_distribution(universe,k,actual,n_candidates=10,repeats=100,seed=0):
 if n_candidates<1 or repeats<1:raise ValueError('budget')
 rng=random.Random(seed);actual=set(actual);out=[]
 for _ in range(repeats):
  best=0
  for _ in range(n_candidates):best=max(best,len(set(random_candidate(universe,k,rng))&actual))
  out.append(best)
 return out
def budget_matched_gate(model_best_hits,null_best_hits):
 if not null_best_hits:return {'state':'UNRESOLVED_NO_NULL'}
 p=(1+sum(x>=model_best_hits for x in null_best_hits))/(len(null_best_hits)+1)
 return {'state':'EVALUATED','model_best_hits':model_best_hits,'null_mean_best_hits':sum(null_best_hits)/len(null_best_hits),'empirical_p_like':p,'beats_null_mean':model_best_hits>sum(null_best_hits)/len(null_best_hits),'predictive_claim':False}
