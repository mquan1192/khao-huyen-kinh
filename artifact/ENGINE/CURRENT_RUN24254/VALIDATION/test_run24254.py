import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'G1_CLOSURE.yaml';d=yaml.safe_load(P.read_text())
def test_freeze(): assert d['dataset_freeze']=='EXECUTABLE'
def test_unordered(): assert d['unordered_diagnostics']=='EXECUTABLE'
def test_serial(): assert d['serial_diagnostics']=='EXECUTABLE'
def test_change_candidate(): assert 'CANDIDATE' in d['change_point']
def test_no_predict_claim(): assert d['predictive_claim'].startswith('NOT_ALLOWED')
