"""Run7354: generic operator collation with semantic dimensions."""
from dataclasses import dataclass
@dataclass(frozen=True)
class Op:
 label:str;inputs:tuple;start:str|None;direction:str|None;offsets:tuple;witness:str;locator:str

def signature(o):return (o.label,o.inputs,o.start,o.direction,o.offsets)
def compare(a,b):
 if a.label!=b.label:return 'DIFFERENT_LABEL'
 return 'MATCH' if signature(a)==signature(b) else 'CONFLICT'
def matrix(ops):
 out={}
 for o in ops:out.setdefault(o.label,[]).append(signature(o))
 return {k:tuple(v) for k,v in out.items()}
