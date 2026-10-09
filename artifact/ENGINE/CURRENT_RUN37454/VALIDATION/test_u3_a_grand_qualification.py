from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
s=importlib.util.spec_from_file_location('u3a',R/'CURRENT_RUN37454/QUALIFICATION/grand_qualification_viii.py');M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def rep(): return M.qualification_report()
def test_01_pass(): assert rep()['state']=='GRAND_QUALIFICATION_VIII_PASS'
def test_02_trace(): assert rep()['checks']['bounded_operator_traceability'] is True
def test_03_corruption(): assert rep()['checks']['source_profile_corruption_containment'] is True
def test_04_privacy_claim(): assert rep()['checks']['claim_privacy_firewall'] is True
def test_05_dataset_honesty(): assert rep()['checks']['dataset_onboarding_honesty'] is True
def test_06_six_debts(): assert rep()['checks']['six_debts_preserved'] is True
def test_07_five_conflicts(): assert rep()['checks']['five_conflicts_preserved'] is True
def test_08_terminal_unopened(): assert rep()['checks']['terminal_run_unopened'] is True
def test_09_no_release(): assert rep()['checks']['no_release'] is True
def test_10_no_promotion(): assert rep()['checks']['no_canonical_promotion'] is True
