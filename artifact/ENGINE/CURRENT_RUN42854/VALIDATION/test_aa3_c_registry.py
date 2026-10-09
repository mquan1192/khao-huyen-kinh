from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def g():return yaml.safe_load((ROOT/'CURRENT_RUN42854/REGISTRIES/GRAND_QUALIFICATION_X.yaml').read_text())
def r():return yaml.safe_load((ROOT/'CURRENT_RUN42854/REGISTRIES/RC_DECISION_READINESS_RUN42854.yaml').read_text())
def test_01_run(): assert g()['run']==42854
def test_02_phase(): assert g()['phase']=='LR_AA_AA3_GRAND_QUALIFICATION_X'
def test_03_checks(): assert g()['qualification_checks']==24
def test_04_gate(): assert g()['release_gate_on_pass']=='QUALIFIED_FOR_RC_DECISION_REFRESHED'
def test_05_release_none(): assert g()['release_action']=='NONE'
def test_06_authority(): assert g()['requires_explicit_user_release_approval'] is True
def test_07_debts(): assert g()['unresolved_external_debts']==6
def test_08_next_horizon(): assert g()['next_horizon_approved'] is False
def test_09_rc_readiness(): assert r()['rc_eligibility']=='QUALIFIED_FOR_EXPLICIT_RC_DECISION_REFRESH'
def test_10_not_released(): assert r()['final_release_not_executed'] is True
