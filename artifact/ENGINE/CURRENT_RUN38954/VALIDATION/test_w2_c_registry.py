from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
def test_01_phase(): assert y('CURRENT_RUN38954/REGISTRIES/LR_W_W2_CROSS_SOURCE_VERIFICATION.yaml')['phase']=='W2_CROSS_SOURCE_VERIFICATION'
def test_02_zero_resolved(): assert y('CURRENT_RUN38954/REGISTRIES/DEBT_REGISTRY_V25_RUN38954.yaml')['resolved_debt_count']==0
def test_03_six_unresolved(): assert y('CURRENT_RUN38954/REGISTRIES/DEBT_REGISTRY_V25_RUN38954.yaml')['unresolved_debt_count']==6
def test_04_conflict_gate_active(): assert y('CURRENT_RUN38954/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38954.yaml')['capabilities']['cross_source_conflict_gate']['usable']
def test_05_period_guard_active(): assert y('CURRENT_RUN38954/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38954.yaml')['capabilities']['cross_period_substitution_guard']['usable']
def test_06_majority_guard_active(): assert y('CURRENT_RUN38954/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38954.yaml')['capabilities']['profile_majority_vote_guard']['usable']
def test_07_full_trach_blocked(): assert not y('CURRENT_RUN38954/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38954.yaml')['capabilities']['trach_nhat_full_table']['usable']
def test_08_calendar_blocked(): assert not y('CURRENT_RUN38954/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38954.yaml')['capabilities']['calendar_historical_conversion']['usable']
def test_09_sequence_blocked(): assert not y('CURRENT_RUN38954/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38954.yaml')['capabilities']['sequence_empirical']['usable']
def test_10_guardian_target(): assert y('CURRENT_RUN38954/REGISTRIES/LR_W_W2_CROSS_SOURCE_VERIFICATION.yaml')['guardian_target']=='HANDOFF_REQUIRED'
