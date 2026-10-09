import pathlib,sys,yaml
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import fengshui_execution_gate as g
def test_no_generic(): assert g.D['execution_decision']=='NO_GENERIC_FENGSHUI_ENGINE'
def test_families(): assert len(g.D['families'])==8
def test_form(): assert g.D['broad_approaches'][0]['capability']=='TAXONOMY_ONLY'
def test_liqi(): assert g.D['broad_approaches'][1]['capability']=='TAXONOMY_ONLY'
def test_block(): assert g.gate({})['status'].startswith('BLOCKED')
def test_missing(): assert len(g.gate({})['missing'])==5
def test_ready(): assert g.gate({k:'x' for k in g.D['requirements_for_operator']})['status'].endswith('READY')
def test_generic_false(): assert g.gate({})['generic_engine_allowed'] is False
def test_zhaijing(): assert g.D['historical_guards'][0]['work']=='宅經'
def test_siku(): assert 'SIKU' in g.D['historical_guards'][1]['state']
def test_zangshu(): assert 'UNRESOLVED' in g.D['historical_guards'][2]['state']
def test_conflict(): assert 'genealogy' in g.D['preserved_conflict']
