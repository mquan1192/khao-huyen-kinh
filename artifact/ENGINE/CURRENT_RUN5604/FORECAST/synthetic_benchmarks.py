from __future__ import annotations
from dataclasses import dataclass
from random import Random
from collections import Counter

@dataclass(frozen=True)
class SyntheticResult:
    scenario:str
    folds:int
    model_mean_hit:float
    baseline_mean_hit:float
    mean_increment:float
    status:str

def make_null_history(*, n:int, minimum:int, maximum:int, draw_size:int, seed:int):
    if n<2 or draw_size<1 or maximum-minimum+1<draw_size: raise ValueError('invalid synthetic space')
    r=Random(seed); pop=list(range(minimum,maximum+1))
    return tuple(tuple(sorted(r.sample(pop,draw_size))) for _ in range(n))

def make_injected_history(*, n:int, minimum:int, maximum:int, draw_size:int, injected:int, probability:float, seed:int):
    if not minimum<=injected<=maximum: raise ValueError('injected outside space')
    if not 0<=probability<=1: raise ValueError('probability outside [0,1]')
    r=Random(seed); pop=list(range(minimum,maximum+1)); out=[]
    for _ in range(n):
        force=r.random()<probability
        pool=[x for x in pop if x!=injected]
        k=draw_size-1 if force else draw_size
        draw=r.sample(pool,k)
        if force: draw.append(injected)
        out.append(tuple(sorted(draw)))
    return tuple(out)

def frequency_topk(train, *, top_numbers:int):
    c=Counter(x for o in train for x in o)
    return tuple(x for x,_ in sorted(c.items(), key=lambda kv:(-kv[1],kv[0]))[:top_numbers])

def membership_hit(predicted_numbers, truth):
    return len(set(predicted_numbers)&set(truth))

def benchmark_frequency(history, *, min_train:int, top_numbers:int, minimum:int, maximum:int, seed:int, scenario:str):
    if len(history)<=min_train: raise ValueError('insufficient history')
    r=Random(seed); model=[]; base=[]; pop=list(range(minimum,maximum+1))
    for i in range(min_train,len(history)):
        pred=frequency_topk(history[:i],top_numbers=top_numbers)
        rand=tuple(r.sample(pop,top_numbers))
        model.append(membership_hit(pred,history[i])); base.append(membership_hit(rand,history[i]))
    mm=sum(model)/len(model); bm=sum(base)/len(base)
    return SyntheticResult(scenario,len(model),mm,bm,mm-bm,'SOFTWARE_BENCHMARK_ONLY')
