"""Run8704: conservative witness promotion gate for historical Ziwei operators."""
from dataclasses import dataclass

SUFFICIENT={'FACSIMILE_PAGE','PASSAGE_TRANSCRIPTION'}
INSUFFICIENT={'REPOSITORY_BIBLIOGRAPHIC','TABLE_OF_CONTENTS_HEADING','MODERN_IMPLEMENTATION'}
REQUIRED=('witness','source','locator','evidence_class','operator_family','reading')

@dataclass(frozen=True)
class Decision:
    status:str
    operator_eligible:bool
    reason:str

def assess(record):
    missing=tuple(k for k in REQUIRED if not record.get(k))
    if missing:
        return Decision('BLOCKED_INCOMPLETE_EVIDENCE',False,'missing:'+','.join(missing))
    cls=record['evidence_class']
    if cls in SUFFICIENT:
        return Decision('QUALIFIED_TECHNICAL_READING',True,'passage-level or facsimile evidence')
    if cls in INSUFFICIENT:
        return Decision('BLOCKED_NONTECHNICAL_EVIDENCE',False,'evidence class cannot establish operator semantics')
    return Decision('BLOCKED_UNKNOWN_EVIDENCE_CLASS',False,'unknown evidence class')

def merge_status(records):
    decisions=tuple(assess(r) for r in records)
    qualified=[d for d in decisions if d.operator_eligible]
    if not qualified:
        return 'BLOCKED_PRIMARY_PASSAGE'
    readings={r['reading'] for r,d in zip(records,decisions) if d.operator_eligible}
    return 'RESOLVED' if len(readings)==1 else 'PROFILE_SPLIT'

def canonical_promote(*_):
    return False
