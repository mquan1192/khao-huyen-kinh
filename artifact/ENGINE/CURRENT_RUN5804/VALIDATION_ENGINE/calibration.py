from math import log

def _check(probs, outcomes):
    if len(probs)!=len(outcomes) or not probs: raise ValueError('paired nonempty required')
    if any(p<0 or p>1 for p in probs): raise ValueError('probability range')
    if any(y not in (0,1,False,True) for y in outcomes): raise ValueError('binary outcome')

def brier_score(probs,outcomes):
    _check(probs,outcomes); return sum((p-int(y))**2 for p,y in zip(probs,outcomes))/len(probs)
def log_loss(probs,outcomes,eps=1e-15):
    _check(probs,outcomes); ps=[min(1-eps,max(eps,p)) for p in probs]
    return -sum(int(y)*log(p)+(1-int(y))*log(1-p) for p,y in zip(ps,outcomes))/len(ps)
def reliability_bins(probs,outcomes,n_bins=5):
    _check(probs,outcomes)
    if n_bins<1: raise ValueError('bins')
    buckets=[[] for _ in range(n_bins)]
    for p,y in zip(probs,outcomes): buckets[min(n_bins-1,int(p*n_bins))].append((p,int(y)))
    return tuple({'count':len(b),'mean_prob':sum(p for p,_ in b)/len(b) if b else None,'event_rate':sum(y for _,y in b)/len(b) if b else None} for b in buckets)
