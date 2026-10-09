from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2];R=ROOT/'CURRENT_RUN13154/REGISTRIES/C21_DLR_CAPABILITY_MATRIX_V1.yaml'
def d():return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_partial_64(): assert d()['capabilities']['64課']['state']=='PARTIAL'
def test_partial_100(): assert d()['capabilities']['100畢法']['state']=='PARTIAL'
def test_no_full_dlr(): assert d()['full_dlr_ready'] is False
def test_empirical_guard(): assert d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_checkpoint(): assert d()['guardian']=='CHECKPOINT_DUE'
def test_next(): assert d()['next_run']==13155
