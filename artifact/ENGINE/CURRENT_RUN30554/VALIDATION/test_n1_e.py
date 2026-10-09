from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'UNIFIED_CONSULTATION_N1.yaml').read_text())
def test_router(): assert d['capabilities']['multi_goal_router']=='READY'
def test_dag(): assert d['capabilities']['consultation_dag']=='READY'
def test_vote(): assert d['policy']['majority_vote'] is False
def test_privacy(): assert d['policy']['do_not_persist_raw_personal_inputs'] is True
def test_lanes(): assert len(d['lanes'])==6
