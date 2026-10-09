import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'H1_CLOSURE.yaml';d=yaml.safe_load(P.read_text())
def test_router(): assert d['intent_router']=='EXECUTABLE'
def test_contract(): assert d['input_contracts']=='EXECUTABLE'
def test_privacy(): assert d['privacy_minimization']=='EXECUTABLE'
def test_chat_primary(): assert d['primary_environment']=='GPT_CHAT'
def test_work_fallback(): assert d['work']=='FALLBACK_ONLY'
