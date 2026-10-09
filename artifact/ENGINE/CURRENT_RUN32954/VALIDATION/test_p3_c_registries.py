from pathlib import Path
import yaml
R=Path(__file__).parents[1]
C=yaml.safe_load((R/'REGISTRIES/LR_P_CLOSURE_RUN32954.yaml').read_text(encoding='utf-8'))
D=yaml.safe_load((R/'REGISTRIES/DEBT_REGISTRY_V9_RUN32954.yaml').read_text(encoding='utf-8'))
M=yaml.safe_load((R/'REGISTRIES/CAPABILITY_MATRIX_V9_RUN32954.yaml').read_text(encoding='utf-8'))
def test_21_three_subphases(): assert set(C['subphases'])=={'P1','P2','P3'}
def test_22_next_lrq(): assert C['next_long_run']=='LR-Q' and C['next_run']==32955
def test_23_debt_six(): assert len(D['debts'])==6
def test_24_external_preserved(): assert D['external_evidence_debt']=='PRESERVED'
def test_25_practical_closed(): assert D['practical_operator_debt']=='CLOSED_WITH_EXPLICIT_BOUNDARIES'
def test_26_sequence_not_predictive(): assert M['capabilities']['sequence_intelligence']['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_27_history_blocked(): assert M['capabilities']['historical_vietnam_calendar']['usable'] is False
def test_28_sanhe_blocked(): assert M['capabilities']['feng_shui_san_he']['usable'] is False
def test_29_release_none(): assert C['release_action']=='NONE'
def test_30_promotion_false(): assert C['canonical_promotion'] is False
