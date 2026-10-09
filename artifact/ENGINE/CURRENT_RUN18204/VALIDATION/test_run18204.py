from pathlib import Path
import importlib.util,tempfile
R=Path(__file__).resolve().parents[1];A=R.parent;s=importlib.util.spec_from_file_location('m',R/'RELEASE/clean_env_smoke.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_current_tree_smoke(): assert m.smoke(A)['status']=='CLEAN_ENV_SMOKE_PASS'
def test_no_hidden_state(): assert m.hidden_local_state_required() is False
def test_clean_pythonpath(): assert m.clean_pythonpath_required() is True
def test_bad_python_fails():
 with tempfile.TemporaryDirectory() as d:
  Path(d,'bad.py').write_text('def x(:')
  assert m.smoke(d)['status']=='CLEAN_ENV_SMOKE_FAIL'
def test_counts_nonzero():
 c=m.smoke(A)['counts'];assert c['py']>0 and c['json']>0 and c['yaml']>0
