"""Immutable experiment-result envelope and diversity metrics — Run4405-4454."""
from __future__ import annotations
from dataclasses import dataclass, asdict
from datetime import datetime
from hashlib import sha256
import json
from typing import Mapping, Sequence, Tuple

VALID_STATUS={"DESCRIPTIVE_ONLY","HOLDOUT_EVALUATED","WALK_FORWARD_EVALUATED","CALIBRATED"}

@dataclass(frozen=True)
class ExperimentResult:
    experiment_id:str
    dataset_fingerprint:str
    split_manifest_sha256:str
    method_profile_ids:Tuple[str,...]
    metric_results:Mapping[str,object]
    baseline_results:Mapping[str,object]
    created_at:str
    empirical_claim_status:str="DESCRIPTIVE_ONLY"

    def validate(self):
        if len(self.dataset_fingerprint)!=64 or len(self.split_manifest_sha256)!=64:
            raise ValueError("fingerprints must be SHA-256 hex length")
        if self.empirical_claim_status not in VALID_STATUS: raise ValueError("invalid empirical claim status")
        dt=datetime.fromisoformat(self.created_at)
        if dt.tzinfo is None or dt.utcoffset() is None: raise ValueError("created_at must be offset-aware")
        if not self.method_profile_ids: raise ValueError("method_profile_ids required")
        if self.empirical_claim_status!="CALIBRATED":
            keys=[str(k).lower() for k in self.metric_results]
            if any("probability" in k or "calibrated_prob" in k for k in keys):
                raise ValueError("probability-labelled metric requires CALIBRATED status")

    def digest(self)->str:
        self.validate()
        payload=json.dumps(asdict(self),ensure_ascii=False,sort_keys=True,separators=(",",":"),default=str).encode()
        return sha256(payload).hexdigest()


def candidate_diversity(candidates:Sequence[Sequence[float]])->dict:
    if not candidates: raise ValueError("candidates required")
    sets=[set(c) for c in candidates]
    pairwise=[]
    for i in range(len(sets)):
        for j in range(i+1,len(sets)):
            u=sets[i]|sets[j]
            pairwise.append(1.0-(len(sets[i]&sets[j])/len(u) if u else 1.0))
    return {
        "unique_candidate_count":len({tuple(sorted(s)) for s in sets}),
        "mean_pairwise_jaccard_distance":sum(pairwise)/len(pairwise) if pairwise else 0.0,
    }
