from pathlib import Path
import importlib.util,yaml,pytest
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/adversarial_harness_c30.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_all_cases_fail_closed(): assert m.all_fail_closed(m.run_suite(list(m.FAILURES)))
def test_wrong_profile_blocks(): assert m.run_case('WRONG_PROFILE')['state']=='BLOCKED_BY_PROFILE'
def test_missing_dataset_blocks_empirical(): assert m.run_case('DATASET_ABSENT')['state']=='EMPIRICAL_CLAIM_BLOCKED'
def test_no_fallback(): assert m.run_case('TABLE_PARTIAL')['fallback'] is None
def test_unknown_rejected():
 with pytest.raises(ValueError):m.run_case('MAGIC_RECOVERY')
