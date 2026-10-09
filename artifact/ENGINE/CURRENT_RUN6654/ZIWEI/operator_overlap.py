"""Run6654: compare operator evidence without collapsing title/label overlap into identity."""
from dataclasses import dataclass
@dataclass(frozen=True)
class OperatorEvidence:
    witness:str; label:str; locator:str|None; signature:str|None; evidence_tier:str
@dataclass(frozen=True)
class OverlapResult:
    relation:str; executable_identity:bool; reason:str

def compare(a:OperatorEvidence,b:OperatorEvidence)->OverlapResult:
    if a.signature and b.signature:
        if a.signature==b.signature:
            return OverlapResult('SIGNATURE_MATCH',True,'same normalized operator signature under explicit comparison')
        return OverlapResult('SIGNATURE_CONFLICT',False,'same/similar label does not override differing operator signatures')
    if a.label==b.label:
        return OverlapResult('TITLE_OR_LABEL_OVERLAP_ONLY',False,'locator/heading overlap is a research lead, not technical identity')
    return OverlapResult('NO_ASSERTED_OVERLAP',False,'insufficient basis for identity')
