from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN13454/REGISTRIES/C22_QIMEN_TAIYI_CAPABILITY_V1.yaml'
def d():return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_qimen(): assert d()['Qimen']['state']=='PROFILE_SPECIFIC'
def test_taiyi(): assert d()['Taiyi']['state']=='PARTIAL'
def test_empirical(): assert d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_checkpoint(): assert d()['guardian']=='CHECKPOINT_DUE'
def test_next(): assert d()['next_run']==13455
