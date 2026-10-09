from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/capability_honesty_c30.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_full_from_partial_flag(): assert 'FULL_FROM_PARTIAL' in m.flags({'claimed':'FULL','evidence_state':'PARTIAL'})
def test_universal_profile_flag(): assert 'UNIVERSAL_FROM_PROFILE' in m.flags({'claimed':'UNIVERSAL','profile_specific':True})
def test_tests_not_empirical(): assert 'EMPIRICAL_FROM_TESTS' in m.flags({'claimed_empirical':True,'basis':'SOFTWARE_TESTS'})
def test_index_not_executable(): assert 'EXECUTABLE_FROM_INDEX_ONLY' in m.flags({'claimed_executable':True,'source_state':'INDEX_ONLY'})
def test_output_not_probability(): assert m.safe_label({'claimed':'PROFILE_SPECIFIC','evidence_state':'PROFILE_SPECIFIC'})['probability'] is None
