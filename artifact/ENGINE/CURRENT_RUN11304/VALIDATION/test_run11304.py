import sys,pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'DLR'));import dlr_composition_gate_v2 as m

def test_direct(): assert m.CAPABILITIES['DIRECT_KE']=='EXECUTABLE'
def test_shehai_later(): assert 'EXECUTABLE' in m.CAPABILITIES['SHEHAI_LATER']
def test_jingyou_partial(): assert 'PARTIAL' in m.CAPABILITIES['SHEHAI_JINGYOU']
def test_64_partial(): assert 'PARTIAL' in m.CAPABILITIES['64KE']
def test_100_selected(): assert 'SELECTED' in m.CAPABILITIES['100BIFA']
def test_allow_exec(): assert m.strong_output_allowed({'a':'EXECUTABLE'})['allowed']
def test_allow_profile(): assert m.strong_output_allowed({'a':'EXECUTABLE_PROFILE_SPECIFIC'})['allowed']
def test_block_partial(): assert not m.strong_output_allowed({'a':'PARTIAL'})['allowed']
def test_block_mixed(): assert 'b' in m.strong_output_allowed({'a':'EXECUTABLE','b':'UNKNOWN'})['blocking']
def test_compose(): assert m.compose(['MAOXING'])['MAOXING'].startswith('EXECUTABLE')
def test_unknown(): assert m.compose(['X'])['X']=='UNKNOWN_BLOCKED'
def test_no_empirical(): assert m.empirical_claim_allowed() is False
