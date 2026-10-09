"""Feature provenance and immutable dataset/split fingerprints — Run4355-4404."""
from __future__ import annotations
from dataclasses import asdict, dataclass
from hashlib import sha256
import json
from typing import Iterable, Mapping, Sequence, Tuple

LEAKAGE_CLASSES = {"OBSERVATION_LOCAL","PAST_ONLY","TARGET_DERIVED","FUTURE_FORBIDDEN","STATIC_METADATA"}
EPISTEMIC_CLASSES = {"COMPUTATIONAL_FACT","TRADITIONAL_RULE","EMPIRICAL_CLAIM"}

@dataclass(frozen=True)
class FeatureDefinition:
    feature_id: str
    version: str
    leakage_class: str
    epistemic_class: str
    provenance: str
    description: str

    def validate(self) -> None:
        if not all((self.feature_id,self.version,self.provenance,self.description)):
            raise ValueError("feature identity/provenance required")
        if self.leakage_class not in LEAKAGE_CLASSES:
            raise ValueError("invalid leakage_class")
        if self.epistemic_class not in EPISTEMIC_CLASSES:
            raise ValueError("invalid epistemic_class")


def _canonical(obj) -> bytes:
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, separators=(",",":"), default=str).encode("utf-8")


def dataset_fingerprint(dataset) -> str:
    """Hash semantically material dataset fields, including ordered observations."""
    dataset.validate()
    payload={
        "dataset_id":dataset.dataset_id,
        "observation_semantics":dataset.observation_semantics,
        "provenance":dataset.provenance,
        "temporal_spacing":dataset.temporal_spacing,
        "process_claim":dataset.process_claim,
        "number_space":asdict(dataset.number_space) if dataset.number_space else None,
        "observations":[asdict(o) for o in dataset.observations],
    }
    return sha256(_canonical(payload)).hexdigest()


def split_manifest(dataset, splits: Sequence[Tuple[Tuple[int,...],Tuple[int,...]]]) -> dict:
    fp=dataset_fingerprint(dataset)
    obs=dataset.observations
    folds=[]
    seen_test=set()
    for i,(train,test) in enumerate(splits):
        if not train or not test:
            raise ValueError("empty train/test fold")
        if max(train) >= min(test):
            raise ValueError("chronology violation: train reaches test")
        if any(j < 0 or j >= len(obs) for j in train+test):
            raise ValueError("split index outside dataset")
        folds.append({
            "fold":i,
            "train_ids":[obs[j].event_id for j in train],
            "test_ids":[obs[j].event_id for j in test],
        })
        seen_test.update(test)
    payload={"dataset_fingerprint":fp,"folds":folds}
    payload["manifest_sha256"] = sha256(_canonical(payload)).hexdigest()
    return payload
