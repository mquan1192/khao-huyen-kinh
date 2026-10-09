"""Generic numeric-sequence research substrate — Run4305-4354 candidate.

Designed for reproducible feature extraction and leakage-safe chronological
splits. It intentionally avoids claiming that a detected pattern is predictive.
"""
from __future__ import annotations
from dataclasses import dataclass
from datetime import datetime
from itertools import combinations
from math import sqrt
from collections import Counter
from typing import Iterable, List, Optional, Sequence, Tuple, Dict

PROCESS_LABELS = {"DETERMINISTIC","STOCHASTIC","CYCLIC","EVENT_DRIVEN","SYMBOLIC_TRADITIONAL","UNKNOWN"}
SEMANTICS = {"UNORDERED_NUMBER_SET","ORDERED_NUMBER_SEQUENCE","SCALAR_TIME_SERIES"}


@dataclass(frozen=True)
class Observation:
    event_id: str
    timestamp: str
    values: Tuple[float, ...]
    source_ref: Optional[str] = None

    def parsed_time(self) -> datetime:
        dt = datetime.fromisoformat(self.timestamp)
        if dt.tzinfo is None or dt.utcoffset() is None:
            raise ValueError(f"timestamp for {self.event_id} must include UTC offset")
        return dt


@dataclass(frozen=True)
class NumberSpace:
    minimum: float
    maximum: float
    integer_only: bool = True
    unique_within_observation: bool = True
    fixed_cardinality: Optional[int] = None

    def validate(self) -> None:
        if self.minimum > self.maximum:
            raise ValueError("number-space minimum > maximum")
        if self.fixed_cardinality is not None and self.fixed_cardinality <= 0:
            raise ValueError("fixed_cardinality must be positive")


@dataclass(frozen=True)
class Dataset:
    dataset_id: str
    observation_semantics: str
    observations: Tuple[Observation, ...]
    provenance: str
    temporal_spacing: str = "UNKNOWN"
    process_claim: str = "UNKNOWN"
    number_space: Optional[NumberSpace] = None

    def validate(self) -> Tuple[str, ...]:
        if not self.dataset_id or not self.provenance:
            raise ValueError("dataset_id and provenance are required")
        if self.observation_semantics not in SEMANTICS:
            raise ValueError("invalid observation semantics")
        if self.process_claim not in PROCESS_LABELS:
            raise ValueError("invalid process claim")
        if self.temporal_spacing not in {"REGULAR","IRREGULAR","UNKNOWN"}:
            raise ValueError("invalid temporal spacing")
        if not self.observations:
            raise ValueError("dataset must contain observations")
        if self.number_space:
            self.number_space.validate()
        ids=set(); last=None
        for obs in self.observations:
            if not obs.event_id or obs.event_id in ids:
                raise ValueError("event_id must be non-empty and unique")
            ids.add(obs.event_id)
            dt=obs.parsed_time()
            if last is not None and dt <= last:
                raise ValueError("observations must be strictly chronological")
            last=dt
            if self.observation_semantics == "SCALAR_TIME_SERIES" and len(obs.values) != 1:
                raise ValueError("scalar time series observations require exactly one value")
            ns=self.number_space
            if ns:
                if ns.fixed_cardinality is not None and len(obs.values) != ns.fixed_cardinality:
                    raise ValueError("observation violates fixed_cardinality")
                if ns.unique_within_observation and len(set(obs.values)) != len(obs.values):
                    raise ValueError("observation contains duplicate values")
                for v in obs.values:
                    if not ns.minimum <= v <= ns.maximum:
                        raise ValueError("value outside number space")
                    if ns.integer_only and int(v) != v:
                        raise ValueError("non-integer value in integer-only number space")
        warnings=[]
        if self.process_claim != "UNKNOWN":
            warnings.append("process_claim is metadata/a hypothesis, not empirical proof")
        if self.temporal_spacing == "UNKNOWN":
            warnings.append("temporal spacing unknown; spectral/time-grid methods must not assume regular spacing")
        return tuple(warnings)


def route_dataset(ds: Dataset) -> dict:
    """Return conservative routing metadata; does not infer process ontology from weak patterns."""
    warnings=ds.validate()
    flags=[ds.observation_semantics]
    if ds.temporal_spacing == "REGULAR": flags.append("REGULAR_TIME_GRID")
    elif ds.temporal_spacing == "IRREGULAR": flags.append("IRREGULAR_TIME_GRID")
    if ds.number_space and ds.number_space.fixed_cardinality:
        flags.append("FIXED_CARDINALITY")
    return {
        "primary_route": ds.process_claim if ds.process_claim != "UNKNOWN" else "UNKNOWN",
        "route_status": "DECLARED_UNVERIFIED" if ds.process_claim != "UNKNOWN" else "UNRESOLVED",
        "flags": tuple(flags),
        "warnings": warnings,
    }


def number_set_features(values: Sequence[float], *, moduli: Sequence[int]=(2,3,5,10)) -> dict:
    if not values:
        raise ValueError("values cannot be empty")
    x=tuple(values)
    sx=sorted(x)
    gaps=tuple(sx[i+1]-sx[i] for i in range(len(sx)-1))
    features={
        "count": len(x),
        "sum": sum(x),
        "mean": sum(x)/len(x),
        "minimum": min(x),
        "maximum": max(x),
        "range": max(x)-min(x),
        "sorted_gaps": gaps,
    }
    if all(int(v)==v for v in x):
        features["odd_count"] = sum(int(v)%2 for v in x)
        features["even_count"] = len(x)-features["odd_count"]
        features["residue_counts"] = {
            m: dict(sorted(Counter(int(v)%m for v in x).items())) for m in moduli if m > 1
        }
    return features


def frequency_table(observations: Sequence[Observation]) -> Dict[float, int]:
    c=Counter()
    for o in observations: c.update(o.values)
    return dict(sorted(c.items()))


def pair_frequency(observations: Sequence[Observation]) -> Dict[Tuple[float,float], int]:
    c=Counter()
    for o in observations:
        vals=sorted(set(o.values))
        c.update(combinations(vals,2))
    return dict(sorted(c.items()))


def set_overlap_series(observations: Sequence[Observation], lag: int=1) -> Tuple[float, ...]:
    if lag <= 0:
        raise ValueError("lag must be positive")
    out=[]
    for i in range(lag,len(observations)):
        a=set(observations[i-lag].values); b=set(observations[i].values)
        union=a|b
        out.append(len(a&b)/len(union) if union else 1.0)
    return tuple(out)


def scalar_series(observations: Sequence[Observation], feature: str="sum") -> Tuple[float, ...]:
    if feature == "value":
        if any(len(o.values)!=1 for o in observations):
            raise ValueError("feature=value requires scalar observations")
        return tuple(o.values[0] for o in observations)
    if feature == "sum": return tuple(sum(o.values) for o in observations)
    if feature == "mean": return tuple(sum(o.values)/len(o.values) for o in observations)
    raise ValueError("unsupported scalar feature")


def autocorrelation(values: Sequence[float], lag: int) -> float:
    """Biased sample ACF-like coefficient using the global mean; descriptive only."""
    n=len(values)
    if lag <= 0 or lag >= n:
        raise ValueError("lag must satisfy 0 < lag < len(values)")
    mean=sum(values)/n
    denom=sum((v-mean)**2 for v in values)
    if denom == 0:
        return 0.0
    num=sum((values[i]-mean)*(values[i-lag]-mean) for i in range(lag,n))
    return num/denom


def rolling_origin_splits(n: int, *, min_train_size: int, horizon: int=1, step: int=1, gap: int=0) -> Tuple[Tuple[Tuple[int,...],Tuple[int,...]], ...]:
    """Expanding-window chronological splits. No training index can reach test/future indices."""
    if min_train_size < 1 or horizon < 1 or step < 1 or gap < 0:
        raise ValueError("invalid split parameters")
    splits=[]
    train_end=min_train_size
    while train_end + gap + horizon <= n:
        train=tuple(range(0,train_end))
        test_start=train_end+gap
        test=tuple(range(test_start,test_start+horizon))
        splits.append((train,test))
        train_end += step
    return tuple(splits)


def naive_uniform_membership_probability(space_size: int, draw_size: int) -> float:
    """Simple per-number baseline for fixed-cardinality uniform draws."""
    if not 0 < draw_size <= space_size:
        raise ValueError("require 0 < draw_size <= space_size")
    return draw_size/space_size
