"""V1 source-evidence gate. Evidence classification only; no glyph invention."""
from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
LEDGER=yaml.safe_load((ROOT/'CURRENT_RUN37754/SOURCE_EVIDENCE/V1_PRIMARY_WITNESS_LEDGER.yaml').read_text(encoding='utf-8'))
def witness(name): return dict(LEDGER['trach_nhat_vol32']['witnesses'][name])
def anomaly(name): return dict(LEDGER['trach_nhat_vol32']['anomalies'][name])
def exact_glyph_gate(name):
    a=anomaly(name)
    verified=bool(a.get('facsimile_exact_glyph_verified') or a.get('facsimile_exact_heading_verified'))
    return {'state':'FACSIMILE_EXACT_GLYPH_VERIFIED' if verified else 'BLOCKED_EXACT_FACSIMILE_QA_REQUIRED','verified':verified,'resolved_value':a.get('resolved_value'),'auto_normalize':False}
def full_table_gate():
    a=[exact_glyph_gate('HEADING_JIHAI_SUSPECT'), exact_glyph_gate('HEADING_RENZI_MISSING')]
    ready=all(x['verified'] for x in a)
    return {'state':'FULL_TABLE_SOURCE_GATE_PASS' if ready else 'PARTIAL_SOURCE_TABLE_ONLY','full_operator_executable':ready,'bounded_subset_executable':True,'anomaly_gates':a,'interpolation':False}
def debt_summary():
    return {'resolved_full_debt_count':0,'unresolved_debt_count':6,'trach_nhat_full_table':full_table_gate()['state'],'calendar':LEDGER['calendar']['state'],'jielan':LEDGER['jielan_1581']['state'],'operator_promotion':False}
