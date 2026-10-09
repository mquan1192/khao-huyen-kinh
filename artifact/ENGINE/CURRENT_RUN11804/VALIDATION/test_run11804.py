import pathlib,sys,yaml
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'XJBF'));import sanhe_profile_gate as g
def test_status(): assert g.D['status']=='PRESERVED_PROFILE_SPLIT'
def test_tx(): assert g.month12('TRANSMITTED_TABLE')==['丑','巳']
def test_pr(): assert g.month12('PRINCIPLE_DERIVED_TRIAD')==['巳','酉']
def test_different(): assert g.month12('TRANSMITTED_TABLE')!=g.month12('PRINCIPLE_DERIVED_TRIAD')
def test_block(): assert g.month12()['status'].startswith('BLOCKED')
def test_two(): assert len(g.month12()['allowed_profiles'])==2
def test_no_select(): assert g.D['decision']=='NO_SILENT_CANONICAL_SELECTION'
def test_gate(): assert 'PROFILE' in g.D['execution_gate']
def test_principle(): assert '三合局' in g.D['source_principle']
def test_risk(): assert 'conflict' in g.D['risk']
def test_volume(): assert g.D['volume']==6
def test_id(): assert g.D['conflict_id']=='XJBF_V6_SANHE_MONTH12'
