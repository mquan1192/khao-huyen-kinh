from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c29_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C29_QUALIFICATION_RUN15554.yaml').read_text())
def test_framework_ready(): assert m.ready_framework(d())
def test_empirical_not_allowed(): assert not m.empirical_claim_allowed(d())
def test_real_dataset_absent(): assert d()['real_dataset']=='ABSENT'
def test_state_unchanged(): assert d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_next(): assert d()['next_run']==15555
