from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c25_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C25_QUALIFICATION_RUN14354.yaml').read_text(encoding='utf-8'))
def test_closed_candidate(): assert d()['status'].endswith('CLOSED_CANDIDATE')
def test_qualify(): assert m.qualify(d()['outcomes']) is True
def test_guardian_due(): assert d()['guardian']=='CHECKPOINT_DUE'
def test_next(): assert d()['next_run']==14355
def test_empirical_unchanged(): assert d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
