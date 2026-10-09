from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/debt_conflict_audit_c30.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def debt():return yaml.safe_load((R/'REGISTRIES/FINAL_DEBT_RUN15804.yaml').read_text())
def conf():return yaml.safe_load((R/'REGISTRIES/FINAL_CONFLICTS_RUN15804.yaml').read_text())
def test_debt_complete(): assert m.debt_complete(debt()['items'])
def test_conflicts_complete(): assert m.conflict_complete(conf()['conflicts'])
def test_empirical_debt_preserved(): assert any(x['domain']=='EMPIRICAL' for x in debt()['items'])
def test_fengshui_conflict_preserved(): assert any(x['domain']=='FENG_SHUI' for x in conf()['conflicts'])
def test_no_silent_normalize(): assert not m.can_silent_normalize() and conf()['silent_normalization'] is False
