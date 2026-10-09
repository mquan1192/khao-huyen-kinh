from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
def test_01_phase(): assert y('CURRENT_RUN38354/REGISTRIES/LR_V_V3_PRIMARY_WITNESS_RECOVERY.yaml')['phase']=='V3_PRIMARY_WITNESS_RECOVERY_TERMINAL'
def test_02_active_line(): assert y('CURRENT_RUN38354/REGISTRIES/LR_V_V3_PRIMARY_WITNESS_RECOVERY.yaml')['active_line']=='V0.25.x-DEV'
def test_03_debts_six(): assert y('CURRENT_RUN38354/REGISTRIES/DEBT_REGISTRY_V25_RUN38354.yaml')['unresolved_debt_count']==6
def test_04_resolved_zero(): assert y('CURRENT_RUN38354/REGISTRIES/DEBT_REGISTRY_V25_RUN38354.yaml')['resolved_debt_count']==0
def test_05_full_table_blocked(): assert y('CURRENT_RUN38354/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38354.yaml')['capabilities']['trach_nhat_full_60_day_table']['usable'] is False
def test_06_san_he_bounded(): assert y('CURRENT_RUN38354/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38354.yaml')['capabilities']['san_he_bounded_classifier']['usable'] is True
def test_07_xk_semantic_active(): assert y('CURRENT_RUN38354/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38354.yaml')['capabilities']['xuan_kong_temporal_semantics']['usable'] is True
def test_08_sequence_blocked(): assert y('CURRENT_RUN38354/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38354.yaml')['capabilities']['sequence_empirical']['usable'] is False
def test_09_guardian_target(): assert y('CURRENT_RUN38354/REGISTRIES/LR_V_V3_PRIMARY_WITNESS_RECOVERY.yaml')['guardian_target']=='HANDOFF_REQUIRED'
def test_10_next_w1(): assert y('CURRENT_RUN38354/REGISTRIES/LR_V_V3_PRIMARY_WITNESS_RECOVERY.yaml')['next_pointer']=='LR_W_W1_RUN38355'
