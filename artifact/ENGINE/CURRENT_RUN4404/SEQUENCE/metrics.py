"""Metrics/baselines for candidate set/sequence experiments — Run4355-4404."""
from __future__ import annotations
from random import Random
from typing import Iterable, Sequence, Tuple


def set_metrics(predicted: Sequence[float], actual: Sequence[float]) -> dict:
    p=set(predicted); a=set(actual)
    if len(p) != len(predicted) or len(a) != len(actual):
        raise ValueError("set_metrics requires unique values within each set")
    inter=len(p&a); union=len(p|a)
    return {
        "overlap_count": inter,
        "precision": inter/len(p) if p else 0.0,
        "recall": inter/len(a) if a else 0.0,
        "jaccard": inter/union if union else 1.0,
        "exact_match": p == a,
    }


def ranked_candidate_metrics(candidates: Sequence[Sequence[float]], actual: Sequence[float], *, top_k: int | None=None) -> dict:
    if top_k is None: top_k=len(candidates)
    if top_k < 1: raise ValueError("top_k must be positive")
    target=frozenset(actual)
    rank=None
    best_overlap=0
    for i,c in enumerate(candidates[:top_k], start=1):
        fs=frozenset(c)
        best_overlap=max(best_overlap, len(fs & target))
        if rank is None and fs == target:
            rank=i
    return {
        "top_k":min(top_k,len(candidates)),
        "exact_hit":rank is not None,
        "exact_hit_rank":rank,
        "reciprocal_rank":0.0 if rank is None else 1.0/rank,
        "best_overlap_count":best_overlap,
    }


def uniform_random_candidate_sets(minimum: int, maximum: int, draw_size: int, *, n: int, seed: int) -> Tuple[Tuple[int,...], ...]:
    if minimum > maximum or draw_size < 1 or n < 1:
        raise ValueError("invalid random baseline parameters")
    population=list(range(minimum,maximum+1))
    if draw_size > len(population): raise ValueError("draw_size exceeds number space")
    rng=Random(seed)
    return tuple(tuple(sorted(rng.sample(population,draw_size))) for _ in range(n))
