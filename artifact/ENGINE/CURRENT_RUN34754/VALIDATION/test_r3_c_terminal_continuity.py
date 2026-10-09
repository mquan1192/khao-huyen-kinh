from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
TERM=yaml.safe_load((R/'CURRENT_RUN34754/META/TERMINAL_STATE_RUN34754.yaml').read_text())
REG=yaml.safe_load((R/'CURRENT_RUN34754/REGISTRIES/LR_R_R3_GRAND_QUALIFICATION_VII.yaml').read_text())
CAP=yaml.safe_load((R/'CURRENT_RUN34754/REGISTRIES/CAPABILITY_MATRIX_V15_RUN34754.yaml').read_text())
DEBT=yaml.safe_load((R/'CURRENT_RUN34754/REGISTRIES/DEBT_REGISTRY_V15_RUN34754.yaml').read_text())
def test_01_terminal_run_identity(): assert TERM['run']==34754 and TERM['horizon_terminal'] is True
def test_02_next_run_unopened(): assert TERM['next_run']==34755 and TERM['run34755_opened'] is False
def test_03_new_horizon_required(): assert TERM['next_horizon_approved'] is False and REG['next_after_verified']=='AWAIT_USER_NEXT_HORIZON'
def test_04_no_release_action(): assert TERM['release_action']=='NONE' and TERM['canonical_promotion'] is False
def test_05_active_line_dev(): assert REG['active_line']=='V0.23.x-DEV'
def test_06_empirical_state_terminal(): assert TERM['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_07_capability_sequence_honesty(): assert CAP['capabilities']['sequence_intelligence']['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_08_capability_consultation_honesty(): assert CAP['capabilities']['unified_consultation']['majority_vote'] is False and CAP['capabilities']['unified_consultation']['auto_execute'] is False
def test_09_debt_exact_six(): assert len(DEBT['debts'])==6
def test_10_no_software_empirical_upgrade(): assert REG['hard_boundaries']['empirical_validation_from_software_tests'] is False and REG['hard_boundaries']['predictive_claim_without_real_dataset'] is False
