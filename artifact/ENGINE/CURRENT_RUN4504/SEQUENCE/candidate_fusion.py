"""Dependency-aware candidate support aggregation — not a probability model."""
from __future__ import annotations
from dataclasses import dataclass
from typing import Dict, Hashable, Iterable, Tuple

@dataclass(frozen=True)
class MethodSignal:
    method_id:str
    dependency_group:str
    candidate:Tuple[int,...]
    support:bool=True


def dependency_aware_support(signals:Iterable[MethodSignal])->Tuple[dict,...]:
    """Each dependency group contributes at most one support unit per candidate.

    Prevents ten correlated variants of one method from outvoting one independent method.
    """
    by:Dict[Tuple[int,...],dict]={}
    for s in signals:
        c=tuple(s.candidate)
        rec=by.setdefault(c,{"candidate":c,"support_groups":set(),"methods":set()})
        rec["methods"].add(s.method_id)
        if s.support: rec["support_groups"].add(s.dependency_group)
    out=[]
    for rec in by.values():
        out.append({"candidate":rec["candidate"],"independent_support_count":len(rec["support_groups"]),
                    "support_groups":tuple(sorted(rec["support_groups"])),"methods":tuple(sorted(rec["methods"]))})
    return tuple(sorted(out,key=lambda r:(-r["independent_support_count"],r["candidate"])))
