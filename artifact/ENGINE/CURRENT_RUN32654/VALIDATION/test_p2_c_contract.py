import sys,yaml
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parents[1]/'ORCHESTRATION'))
import operator_closure_p2 as P
R=Path(__file__).parents[1]
D=yaml.safe_load((R/'REGISTRIES/P2_DOC_CODE_ALIGNMENT.yaml').read_text(encoding='utf-8'))
C=yaml.safe_load((R/'REGISTRIES/PRACTICAL_OPERATOR_CLOSURE_P2.yaml').read_text(encoding='utf-8'))

def test_21_date_missing(): assert P.date_hour({})['state']=='MISSING_INPUT'
def test_22_date_no_history_fallback(): assert P.contract_matrix()['date_hour']['historical_fallback'] is False
def test_23_ziwei_exec(): assert P.contract_matrix()['ziwei_timing']['executable'] is True
def test_24_bazi_no_universal(): assert P.contract_matrix()['bazi_timing']['universal_yongshen'] is False
def test_25_liuyao_no_witness_merge(): assert P.contract_matrix()['liuyao_event']['witness_auto_merge'] is False
def test_26_sanhe_not_exec(): assert P.contract_matrix()['fengshui_san_he']['executable'] is False
def test_27_xk_not_exec(): assert P.contract_matrix()['fengshui_xuan_kong']['executable'] is False
def test_28_doc_boundary(): assert 'no silent profile substitution' in D['hard_boundaries']
def test_29_no_release(): assert C['release_action']=='NONE'
def test_30_no_promotion(): assert C['canonical_promotion'] is False
