import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'H2_CLOSURE.yaml';d=yaml.safe_load(P.read_text())
def test_evidence(): assert d['evidence_class_gate']=='EXECUTABLE'
def test_no_vote(): assert 'NO_MAJORITY' in d['dependency_fusion']
def test_conflict(): assert 'PROFILE_SPLIT' in d['profile_conflict']
def test_doctrine(): assert d['project_doctrine_synthesis'].startswith('EXECUTABLE')
def test_actions(): assert d['practical_action_separation']=='EXECUTABLE'
