from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c27_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C27_QUALIFICATION_RUN14954.yaml').read_text())
def test_qualifies_contract(): assert m.qualifies(d())
def test_no_voting(): assert m.voting_allowed() is False
def test_predictive_not_established(): assert d()['predictive_power']=='NOT_ESTABLISHED'
def test_empirical_unchanged(): assert d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_next_pointer(): assert d()['next_run']==14955
