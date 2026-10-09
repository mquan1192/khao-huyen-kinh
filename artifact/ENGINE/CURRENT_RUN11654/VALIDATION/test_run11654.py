import sys,pathlib,pytest
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'ORCHESTRATION'));import c16_closure_v2 as m

def test_state(): assert m.state().startswith('C16_CLOSED')
def test_not_full(): assert m.capabilities()['full_c16_engine_ready'] is False
def test_qimen(): assert 'PARTIAL' in m.capabilities()['QIMEN']
def test_taiyi(): assert 'PARTIAL' in m.capabilities()['TAIYI']
def test_qizheng(): assert 'BLOCKED' in m.capabilities()['QIZHENG']
def test_next(): assert m.next_pointer(11654)==11655
def test_bad():
 with pytest.raises(ValueError):m.next_pointer(11604)
def test_four_keys(): assert len(m.capabilities())==4
def test_qizheng_modern(): assert 'MODERN' in m.capabilities()['QIZHENG']
def test_taiyi_selected(): assert 'SELECTED' in m.capabilities()['TAIYI']
def test_qimen_exact(): assert 'EXACT_TIME' in m.capabilities()['QIMEN']
def test_callable(): assert callable(m.capabilities)
