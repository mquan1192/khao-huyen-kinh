from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
def test_01_phase(): assert y('CURRENT_RUN39254/REGISTRIES/LR_W_W3_TERMINAL_SCOPE.yaml')['phase']=='W3_TERMINAL_CAPABILITY_DEBT_SCOPE'
def test_02_zero_resolved(): assert y('CURRENT_RUN39254/REGISTRIES/DEBT_REGISTRY_V25_RUN39254.yaml')['resolved_debt_count']==0
def test_03_six_unresolved(): assert y('CURRENT_RUN39254/REGISTRIES/DEBT_REGISTRY_V25_RUN39254.yaml')['unresolved_debt_count']==6
def test_04_scope_ready(): assert y('CURRENT_RUN39254/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39254.yaml')['bounded_release_scope_ready_for_lr_x']
def test_05_release_none(): assert y('CURRENT_RUN39254/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39254.yaml')['release_action']=='NONE'
def test_06_canonical_false(): assert y('CURRENT_RUN39254/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39254.yaml')['canonical_promotion'] is False
def test_07_trach_full_excluded(): assert 'trach_nhat_full_60_day_table' in y('CURRENT_RUN39254/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39254.yaml')['release_scope']['excluded']
def test_08_bounded_supported(): assert 'trach_nhat_bounded_subset' in y('CURRENT_RUN39254/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39254.yaml')['release_scope']['supported']
def test_09_guardian_target(): assert y('CURRENT_RUN39254/REGISTRIES/LR_W_W3_TERMINAL_SCOPE.yaml')['guardian_target']=='HANDOFF_REQUIRED'
def test_10_next_x1(): assert y('CURRENT_RUN39254/REGISTRIES/LR_W_W3_TERMINAL_SCOPE.yaml')['next_pointer']=='LR_X_X1_RUN39255'
