"""Typed separation of natal and dynamic Ziwei state."""
from dataclasses import dataclass
from typing import Mapping, Tuple

@dataclass(frozen=True)
class ZiweiChartState:
    natal: Mapping[str,object]
    dynamic: Mapping[str,object] | None
    natal_profile_ids: Tuple[str,...]
    dynamic_profile_ids: Tuple[str,...]=()

    def validate(self):
        if not self.natal or not self.natal_profile_ids: raise ValueError("natal state/profiles required")
        if self.natal.get("namespace") not in {None,"NATAL"}: raise ValueError("natal namespace contaminated")
        if self.dynamic is not None and self.dynamic.get("namespace")!="DYNAMIC": raise ValueError("dynamic namespace required")
        if self.dynamic is None and self.dynamic_profile_ids: raise ValueError("dynamic profiles without dynamic state")
