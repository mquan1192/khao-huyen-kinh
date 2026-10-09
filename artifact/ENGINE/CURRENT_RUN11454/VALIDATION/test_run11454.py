import sys,pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'QIMEN'));import qimen_execution_gate_v2 as m
base={'profile':'CHAIBU','solar_term_time':1,'futou_time':2,'yuan':'UPPER','ju':1,'dun':'YANG'}
def test_full_state(): assert m.gate(base)['status'].startswith('EXECUTABLE')
def test_missing(): assert 'ju' in m.gate({k:v for k,v in base.items() if k!='ju'})['missing']
def test_bad_profile(): assert m.gate({'profile':'X'})['status']=='BLOCKED_UNKNOWN_PROFILE'
def test_fixed(): assert m.gate({'profile':'FIXED_5DAY'})['historical_identity'] is False
def test_bad_dun(): assert m.gate({**base,'dun':'X'})['status'].startswith('BLOCKED')
def test_bad_ju0(): assert m.gate({**base,'ju':0})['status'].startswith('BLOCKED')
def test_bad_ju10(): assert m.gate({**base,'ju':10})['status'].startswith('BLOCKED')
def test_bad_yuan(): assert m.gate({**base,'yuan':'X'})['status'].startswith('BLOCKED')
def test_yin(): assert m.gate({**base,'dun':'YIN'})['status'].startswith('EXECUTABLE')
def test_middle(): assert m.gate({**base,'yuan':'MIDDLE'})['status'].startswith('EXECUTABLE')
def test_low(): assert m.gate({**base,'yuan':'LOWER'})['status'].startswith('EXECUTABLE')
def test_no_equivalence(): assert m.cross_profile_equivalence_allowed() is False
