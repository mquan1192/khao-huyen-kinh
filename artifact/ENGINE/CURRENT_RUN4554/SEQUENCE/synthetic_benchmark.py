"""Synthetic evaluation benchmark for pipeline wiring only — no real-world efficacy claim."""
from __future__ import annotations
from dataclasses import dataclass
from typing import Sequence, Tuple
from null_eval import permutation_scores, empirical_permutation_pvalue

@dataclass(frozen=True)
class SyntheticBenchmarkResult:
    observed_accuracy:float
    null_mean_accuracy:float
    permutation_pvalue:float
    status:str="SYNTHETIC_SOFTWARE_VALIDATION_ONLY"


def alternating_predictor_accuracy(values:Sequence[int])->float:
    if len(values)<2: raise ValueError("need >=2 values")
    # Predictor is deliberately matched to the synthetic construction: next=1-prev.
    hits=sum(values[i]==1-values[i-1] for i in range(1,len(values)))
    return hits/(len(values)-1)


def run_alternating_synthetic_benchmark(n:int=30, *, n_permutations:int=199, seed:int=7)->SyntheticBenchmarkResult:
    if n<6: raise ValueError("n too small")
    y=tuple(i%2 for i in range(n))
    obs=alternating_predictor_accuracy(y)
    null=permutation_scores(y,alternating_predictor_accuracy,n_permutations=n_permutations,seed=seed)
    return SyntheticBenchmarkResult(obs,sum(null)/len(null),empirical_permutation_pvalue(obs,null))
