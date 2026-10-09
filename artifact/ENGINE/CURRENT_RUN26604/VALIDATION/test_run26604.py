import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'grand_qualifier_i3.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def q(**kw): return m.qualify(scenario_gate=True,capability_truth=True,debt_gate=True,continuity_gate=True,**kw)
def test_qualified(): assert q()['state']=='DEVELOPMENT_CHECKPOINT_QUALIFIED'
def test_checksum_gate(): assert q(checksum_pass=False)['state']=='QUALIFICATION_BLOCKED'
def test_no_release(): assert q()['release_action']=='NONE'
def test_no_promotion(): assert not q()['canonical_promotion']
def test_empirical(): assert q()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
