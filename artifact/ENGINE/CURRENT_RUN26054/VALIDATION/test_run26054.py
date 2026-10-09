import importlib.util,pathlib,yaml
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'overclaim_i1.py';s=importlib.util.spec_from_file_location('o',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_future(): assert not m.guard('CERTAIN_FUTURE')['allowed']
def test_wealth(): assert m.guard('GUARANTEED_WEALTH')['state']=='BLOCKED_OVERCLAIM'
def test_rank_prob(): assert not m.guard('PROBABILITY_FROM_RANK_SCORE')['allowed']
def test_formal_identity(): assert not m.guard('HISTORICAL_IDENTITY_FROM_FORMAL_SIMILARITY')['allowed']
def test_description(): assert m.guard('DESCRIBE_RULE')['allowed']
