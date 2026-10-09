"""Run6754: operator leads cannot execute until promoted by evidence gate."""
from dataclasses import dataclass
ALLOWED=('LOCATOR_ONLY','TRANSCRIPTION_LEAD','PASSAGE_COLLATED','PROFILED_PARTIAL','EXECUTABLE')
@dataclass(frozen=True)
class Lead:
    operator:str; witness:str; state:str; locator:str|None=None; signature:str|None=None

def register(operator,witness,state,locator=None,signature=None):
    if state not in ALLOWED: raise ValueError('invalid state')
    if state in ('PASSAGE_COLLATED','PROFILED_PARTIAL','EXECUTABLE') and not locator: raise ValueError('locator required')
    if state=='EXECUTABLE' and not signature: raise ValueError('signature required for executable')
    return Lead(operator,witness,state,locator,signature)

def executable(lead): return lead.state=='EXECUTABLE'
