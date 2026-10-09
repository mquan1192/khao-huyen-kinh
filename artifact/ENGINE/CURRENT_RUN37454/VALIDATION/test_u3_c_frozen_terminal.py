from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
F=yaml.safe_load((R/'CURRENT_RUN37454/META/FROZEN_CHECKPOINT_RUN37454.yaml').read_text());G=yaml.safe_load((R/'CURRENT_RUN37454/REGISTRIES/GRAND_QUALIFICATION_VIII.yaml').read_text());C=yaml.safe_load((R/'CURRENT_RUN34754/REGISTRIES/FINAL_DEBT_CONFLICT_MATRIX_RUN34754.yaml').read_text())
def test_01_run(): assert F['run']==37454
def test_02_line(): assert F['active_line']=='V0.24.x-DEV'
def test_03_horizon(): assert F['horizon']=='RUN34755_37454'
def test_04_guardian_freeze(): assert F['guardian_at_freeze']=='HANDOFF_REQUIRED'
def test_05_next_unopened(): assert F['run37455_at_freeze']=='UNOPENED'
def test_06_next_horizon_false(): assert F['next_horizon_approved_at_freeze'] is False
def test_07_debts(): assert F['unresolved_debt_count']==6 and F['resolved_debt_count']==0
def test_08_conflicts(): assert len(C['domain_conflicts'])==5 and C['majority_resolution'] is False
def test_09_gq_contract(): assert G['terminal_contract']['run37455_at_freeze']=='UNOPENED'
def test_10_empirical(): assert G['terminal_contract']['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
