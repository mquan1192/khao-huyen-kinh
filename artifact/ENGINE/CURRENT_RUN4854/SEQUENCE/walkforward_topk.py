import random

def hit_count(candidates,truth): return max((len(set(c)&set(truth)) for c in candidates),default=0)
def walkforward_rank(history, *, min_train, generator, topk):
    out=[]
    for i in range(min_train,len(history)):
        train=tuple(history[:i]); cands=tuple(generator(train))[:topk]; out.append({'train_n':i,'truth':tuple(history[i]),'candidates':cands,'hit_count':hit_count(cands,history[i])})
    return tuple(out)
def equal_budget_random(space,topk,seed):
    r=random.Random(seed); return tuple(r.sample(tuple(space),min(topk,len(space))))
