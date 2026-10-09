from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'LR_M_CLOSURE_RUN30254.yaml').read_text())
def test_nested(): assert d['sequence_v4']['nested_model_selection']=='READY'
def test_ledger(): assert d['sequence_v4']['prospective_freeze_ledger']=='READY'
def test_empirical(): assert d['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_default(): assert d['default_predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_next(): assert d['next_long_run']=='LR-N' and d['next_run']==30255
