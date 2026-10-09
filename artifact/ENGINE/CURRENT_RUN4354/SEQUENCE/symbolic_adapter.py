"""Contract helpers for symbolic feature adapters — candidate."""
from dataclasses import dataclass
from typing import Mapping, Tuple

@dataclass(frozen=True)
class SymbolicFeatureEnvelope:
    method_id: str
    adapter_version: str
    profile_id: str
    witness_or_method_provenance: str
    features: Mapping[str, object]
    warnings: Tuple[str, ...] = ()
    epistemic_class: str = "TRADITIONAL_RULE"

    def validate(self) -> None:
        for name in ("method_id","adapter_version","profile_id","witness_or_method_provenance"):
            if not getattr(self,name):
                raise ValueError(f"{name} is required")
        if self.epistemic_class not in {"TRADITIONAL_RULE","COMPUTATIONAL_FACT","EMPIRICAL_CLAIM"}:
            raise ValueError("invalid epistemic_class")
        if any(k.lower() in {"probability","win_probability","success_probability"} for k in self.features):
            raise ValueError("raw symbolic adapter may not emit probability-labelled features without a calibration contract")
