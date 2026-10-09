"""Run6804: signature-level witness comparison."""
from dataclasses import dataclass
@dataclass(frozen=True)
class Signature:
    operator:str; inputs:tuple; direction:str|None; start_rule:str|None; offsets:tuple; locator:str; witness:str

def normalized(s:Signature): return (s.operator,tuple(s.inputs),s.direction,s.start_rule,tuple(s.offsets))
def compare(a:Signature,b:Signature):
    same_passage=(a.locator==b.locator and a.witness==b.witness)
    same=normalized(a)==normalized(b)
    if same_passage and not same: return 'INTRA_PASSAGE_SIGNATURE_CONFLICT'
    if same: return 'SIGNATURE_MATCH'
    if a.operator==b.operator: return 'CROSS_WITNESS_SIGNATURE_CONFLICT'
    return 'DIFFERENT_OPERATOR'
