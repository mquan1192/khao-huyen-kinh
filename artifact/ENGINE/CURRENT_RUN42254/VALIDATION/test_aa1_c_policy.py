from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(): return yaml.safe_load((ROOT/'CURRENT_RUN42254/REGISTRIES/EXTERNAL_DEBT_INTAKE_POLICY_RUN42254.yaml').read_text())
def test_01_run(): assert y()['run']==42254
def test_02_phase(): assert y()['phase']=='LR_AA_AA1_EXTERNAL_DEBT_INTAKE_GATE'
def test_03_count(): assert y()['known_debt_count']==6
def test_04_indexed_not_exec(): assert y()['source_indexed_is_executable'] is False
def test_05_no_auto_promotion(): assert y()['auto_promotion'] is False
def test_06_no_auto_operator(): assert y()['auto_operator_enable'] is False
def test_07_authority_debt(): assert y()['explicit_authority_required_for_debt_transition'] is True
def test_08_release_none(): assert y()['release_action']=='NONE'
def test_09_empirical(): assert y()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_10_next_unopened(): assert y()['run42255']=='UNOPENED'
