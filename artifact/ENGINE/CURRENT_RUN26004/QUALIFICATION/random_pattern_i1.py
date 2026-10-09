import random
def null_trials(seed=0,n=100,draws=50):
 rng=random.Random(seed);return [sum(rng.random()<.5 for _ in range(draws))/draws for _ in range(n)]
def apparent_best(seed=0,n=100):return max(null_trials(seed,n))
def gate(best_score,null_scores,corrected=False):
 if not corrected:return {'state':'NO_RELIABLE_PREDICTIVE_SIGNAL','reason':'MULTIPLE_TESTING_UNCORRECTED'}
 threshold=sorted(null_scores)[max(0,int(.95*len(null_scores))-1)] if null_scores else 1
 return {'state':'SIGNAL_CANDIDATE' if best_score>threshold else 'NO_RELIABLE_PREDICTIVE_SIGNAL','threshold':threshold}
