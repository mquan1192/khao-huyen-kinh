from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/full_release_regression.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ready_contract(): assert m.qualify()['status']=='FULL_RELEASE_REGRESSION_READY'
def test_root_failure(): assert m.qualify(root_suite=False)['status']=='FULL_RELEASE_REGRESSION_FAIL'
def test_special_failure(): assert m.qualify(special_4304=False)['status']=='FULL_RELEASE_REGRESSION_FAIL'
def test_clean_env_failure(): assert m.qualify(clean_env=False)['status']=='FULL_RELEASE_REGRESSION_FAIL'
def test_special_cwd_contracts(): assert all('OWN_VALIDATION_CWD' in v for k,v in m.runner_contracts().items() if k!='root')
