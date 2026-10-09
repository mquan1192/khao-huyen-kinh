"""Run7304: witness/profile collation without universalization."""
from dataclasses import dataclass
@dataclass(frozen=True)
class Reading:
 witness:str;stem:str;sequence:str;tier:str

def collate(readings,stem):
 rs=[r for r in readings if r.stem==stem];groups={}
 for r in rs:groups.setdefault(r.sequence,[]).append(r.witness)
 return {k:tuple(v) for k,v in sorted(groups.items())}
def consensus(readings,stem):
 g=collate(readings,stem)
 return next(iter(g)) if len(g)==1 else None
