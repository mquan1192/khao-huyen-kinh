"""Null/permutation evaluation helpers — Run4455-4504."""
from __future__ import annotations
from random import Random
from typing import Callable, Sequence, Tuple


def permute_outcomes(values:Sequence[object], *, seed:int)->Tuple[object,...]:
    x=list(values); Random(seed).shuffle(x); return tuple(x)


def empirical_permutation_pvalue(observed:float, null_scores:Sequence[float], *, higher_is_better:bool=True)->float:
    if not null_scores: raise ValueError("null_scores required")
    extreme=sum((x>=observed if higher_is_better else x<=observed) for x in null_scores)
    return (extreme+1)/(len(null_scores)+1)


def permutation_scores(outcomes:Sequence[object], score_fn:Callable[[Sequence[object]],float], *, n_permutations:int, seed:int)->Tuple[float,...]:
    if n_permutations<1: raise ValueError("n_permutations must be positive")
    rng=Random(seed); out=[]
    for _ in range(n_permutations):
        s=rng.randrange(0,2**63)
        out.append(float(score_fn(permute_outcomes(outcomes,seed=s))))
    return tuple(out)
