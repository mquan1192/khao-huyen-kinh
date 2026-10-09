import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'LR_H_CLOSURE.yaml';d=yaml.safe_load(P.read_text())
def test_router(): assert d['intent_input_router']=='EXECUTABLE'
def test_synthesis(): assert d['cross_domain_synthesis'].startswith('EXECUTABLE')
def test_trace(): assert d['provenance_trace']=='EXECUTABLE'
def test_privacy(): assert d['privacy_redaction']=='EXECUTABLE'
def test_claim_gate(): assert d['claim_class_separation']=='HARD_GATE'
