from pathlib import Path
import yaml,importlib.util
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
P=ROOT/'CURRENT_RUN39854/QUALIFICATION/release_engineering_x2.py';s=importlib.util.spec_from_file_location('x2c',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)

def test_01_phase(): assert y('CURRENT_RUN39854/REGISTRIES/LR_X_X2_RELEASE_ENGINEERING.yaml')['phase']=='LR_X_X2_RELEASE_ENGINEERING'
def test_02_x1_closed(): assert y('CURRENT_RUN39854/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39854.yaml')['x1_release_robustness']=='CLOSED_VERIFIED'
def test_03_six_debts_excluded(): assert y('CURRENT_RUN39854/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39854.yaml')['six_external_debts_remain_excluded']
def test_04_ready_x3(): assert y('CURRENT_RUN39854/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39854.yaml')['release_candidate_engineering_ready_for_x3']
def test_05_release_none(): assert y('CURRENT_RUN39854/REGISTRIES/LR_X_X2_RELEASE_ENGINEERING.yaml')['release_action']=='NONE'
def test_06_canonical_false(): assert y('CURRENT_RUN39854/REGISTRIES/LR_X_X2_RELEASE_ENGINEERING.yaml')['canonical_promotion'] is False
def test_07_guardian_target(): assert y('CURRENT_RUN39854/REGISTRIES/LR_X_X2_RELEASE_ENGINEERING.yaml')['guardian_target']=='HANDOFF_REQUIRED'
def test_08_next_x3(): assert y('CURRENT_RUN39854/REGISTRIES/LR_X_X2_RELEASE_ENGINEERING.yaml')['next_pointer']=='LR_X_X3_RUN39855'
def test_09_frozen_next_unopened(): assert y('CURRENT_RUN39854/META/FROZEN_CHECKPOINT_RUN39854.yaml')['run39855_at_freeze']=='UNOPENED'
def test_10_precheck_ready(): assert M.release_precheck(ROOT)['ready_for_x3_engineering']
