"""Experiment-freezing and ablation scaffolding — candidate."""
from dataclasses import dataclass
from datetime import datetime
from typing import Tuple

@dataclass(frozen=True)
class ExperimentSpec:
    experiment_id: str
    hypothesis_id: str
    frozen_at: str
    dataset_id: str
    feature_sets: Tuple[str,...]
    baseline_id: str
    metric_ids: Tuple[str,...]
    trial_ledger_id: str
    min_train_size: int
    horizon: int = 1
    gap: int = 0

    def validate(self) -> None:
        required=(self.experiment_id,self.hypothesis_id,self.dataset_id,self.baseline_id,self.trial_ledger_id)
        if not all(required): raise ValueError("required experiment identity missing")
        dt=datetime.fromisoformat(self.frozen_at)
        if dt.tzinfo is None or dt.utcoffset() is None:
            raise ValueError("frozen_at must include UTC offset")
        if not self.feature_sets or not self.metric_ids:
            raise ValueError("feature_sets and metric_ids are required")
        if self.min_train_size < 1 or self.horizon < 1 or self.gap < 0:
            raise ValueError("invalid evaluation design")


def ablation_plan(base_feature_set: str, method_feature_sets: Tuple[str,...]) -> Tuple[Tuple[str,...], ...]:
    """Return a deterministic plan: baseline/base, base+each method, full ensemble."""
    if not base_feature_set: raise ValueError("base_feature_set required")
    if len(set(method_feature_sets)) != len(method_feature_sets):
        raise ValueError("method feature sets must be unique")
    plan=[(base_feature_set,)]
    plan.extend((base_feature_set,m) for m in method_feature_sets)
    if method_feature_sets:
        plan.append((base_feature_set,)+method_feature_sets)
    # stable de-duplication for the one-method case where individual == full
    out=[]
    for p in plan:
        if p not in out: out.append(p)
    return tuple(out)
