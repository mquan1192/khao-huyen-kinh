import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'C24_RESILIENCE_GATE_V2.yaml').read_text(encoding='utf-8'))
def evaluate(*,required_present=True,source_integrity=True,table_complete=True,dependency_available=True,fallback_ok=True):
    if not required_present:return {'status':'MISSING_UNVERIFIED'}
    if not source_integrity:return {'status':'QUARANTINE_SOURCE'}
    if not table_complete:return {'status':'BLOCK_FULL_YEAR_CAPABILITY'}
    if not dependency_available:return {'status':'BLOCK_DEPENDENT_OPERATOR'}
    if not fallback_ok:return {'status':'STOP_FALLBACK_CHAIN'}
    return {'status':'INPUT_INTEGRITY_OK'}
def silent_fallback_allowed(): return False
