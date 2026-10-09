from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'QUALIFICATION/release_robustness_x1.py';s=importlib.util.spec_from_file_location('x1a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)

def test_01_attack_count(): assert len(M.ATTACK_CLASSES)==18
def test_02_all_contained(): assert M.run_attack_matrix()['all_contained']
def test_03_six_excluded(): assert len(M.EXCLUDED)==6
def test_04_unknown_blocked(): assert not M.evaluate_request({'capabilities':['x']})['allowed']
def test_05_bounded_allowed(): assert M.evaluate_request({'capabilities':['trach_nhat_bounded_subset']})['allowed']
def test_06_mixed_blocked(): assert not M.evaluate_request({'capabilities':['trach_nhat_bounded_subset','trach_nhat_full_60_day_table']})['allowed']
def test_07_release_none(): assert M.evaluate_request({'capabilities':['trach_nhat_bounded_subset']})['release_action']=='NONE'
def test_08_canonical_false(): assert M.evaluate_request({'capabilities':['trach_nhat_bounded_subset']})['canonical_promotion'] is False
def test_09_empirical_honesty(): assert M.evaluate_request({'capabilities':['dataset_onboarding_gate']})['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_10_fail_closed_label(): assert M.evaluate_request({'capabilities':['calendar_historical_conversion']})['decision']=='FAIL_CLOSED'
