from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))

def test_01_phase(): assert y('CURRENT_RUN39554/REGISTRIES/LR_X_X1_RELEASE_ROBUSTNESS.yaml')['phase']=='LR_X_X1_RELEASE_ROBUSTNESS'
def test_02_attack_classes(): assert y('CURRENT_RUN39554/REGISTRIES/LR_X_X1_RELEASE_ROBUSTNESS.yaml')['attack_classes']==18
def test_03_six_debts(): assert y('CURRENT_RUN39554/REGISTRIES/LR_X_X1_RELEASE_ROBUSTNESS.yaml')['unresolved_debt_count']==6
def test_04_zero_resolved(): assert y('CURRENT_RUN39554/REGISTRIES/LR_X_X1_RELEASE_ROBUSTNESS.yaml')['resolved_debt_count']==0
def test_05_release_none(): assert y('CURRENT_RUN39554/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39554.yaml')['release_action']=='NONE'
def test_06_canonical_false(): assert y('CURRENT_RUN39554/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39554.yaml')['canonical_promotion'] is False
def test_07_x2_ready(): assert y('CURRENT_RUN39554/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39554.yaml')['bounded_release_scope_ready_for_x2']
def test_08_guardian_target(): assert y('CURRENT_RUN39554/REGISTRIES/LR_X_X1_RELEASE_ROBUSTNESS.yaml')['guardian_target']=='HANDOFF_REQUIRED'
def test_09_next_x2(): assert y('CURRENT_RUN39554/REGISTRIES/LR_X_X1_RELEASE_ROBUSTNESS.yaml')['next_pointer']=='LR_X_X2_RUN39555'
def test_10_frozen_next_unopened(): assert y('CURRENT_RUN39554/META/FROZEN_CHECKPOINT_RUN39554.yaml')['run39555_at_freeze']=='UNOPENED'
