import sys,pathlib,pytest
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'DLR'));import c15_closure_v2 as m

def test_state(): assert m.cycle_state().startswith('C15_CLOSED')
def test_not_full(): assert m.capability()['full_dlr_ready'] is False
def test_64(): assert 'PARTIAL' in m.capability()['64課']
def test_100(): assert 'PARTIAL' in m.capability()['100畢法']
def test_shehai(): assert 'JINGYOU' in m.capability()['涉害']
def test_special(): assert 'HARDENED' in m.capability()['special_paths']
def test_next(): assert m.next_pointer(11354)==11355
def test_bad_pointer():
    with pytest.raises(ValueError):m.next_pointer(11304)
def test_keys(): assert len(m.capability())==5
def test_no_full_string(): assert m.cycle_state()!='FULL'
def test_empirical_not_in_cap(): assert 'empirical' not in m.capability()
def test_callable(): assert callable(m.capability)
