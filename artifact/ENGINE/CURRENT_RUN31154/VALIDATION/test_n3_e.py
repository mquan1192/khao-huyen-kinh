from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'LR_N_CLOSURE_RUN31154.yaml').read_text())
def test_router(): assert d['capabilities']['multi_goal_routing']=='READY'
def test_privacy(): assert d['capabilities']['privacy_redaction']=='READY'
def test_vote(): assert d['policy']['majority_vote'] is False
def test_persist(): assert d['policy']['raw_personal_data_persistence']=='FORBIDDEN_BY_DEFAULT'
def test_next(): assert d['next_long_run']=='LR-O' and d['next_run']==31155
