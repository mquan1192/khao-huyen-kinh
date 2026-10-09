"""Run7104: compare golden reproduction cases across explicit witness profiles."""
from dataclasses import dataclass
@dataclass(frozen=True)
class Case:
 case_id:str; operator:str; profile:str; input:tuple; expected:tuple; source_locator:str; empirical_truth:bool=False

def group_conflicts(cases):
 groups={}
 for c in cases: groups.setdefault((c.operator,c.input),[]).append(c)
 out=[]
 for k,cs in groups.items():
  vals={c.expected for c in cs}
  if len(vals)>1: out.append((k,tuple(sorted(c.profile for c in cs))))
 return tuple(out)
def validate(c):
 if c.empirical_truth: raise ValueError('golden reproduction cannot assert empirical truth')
 if not c.profile or not c.source_locator: raise ValueError('profile/source required')
 return True
