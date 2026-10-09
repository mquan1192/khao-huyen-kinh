import sys,pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'TAIYI'));import taiyi_relational_operators_v2 as m

def test_yan_true(): assert m.yan(3,3)
def test_yan_false(): assert not m.yan(3,4)
def test_qiu(): assert m.qiu({'a':1,'b':2},1)=={'a':True,'b':False}
def test_guan_true(): assert m.guan('A','A')
def test_guan_false(): assert not m.guan('A','B')
def test_diag_yan(): assert m.relation_diagnostic('掩',shiji_pos=1,taiyi_pos=1)['match']
def test_diag_qiu(): assert m.relation_diagnostic('囚',positions={'x':2},taiyi_pos=2)['matches']['x']
def test_diag_guan(): assert m.relation_diagnostic('關',a=2,b=2)['match']
def test_unknown(): assert m.relation_diagnostic('迫')['status'].startswith('BLOCKED')
def test_not_full(): assert m.full_taiyi_engine_ready() is False
def test_empty_qiu(): assert m.qiu({},1)=={}
def test_type_agnostic(): assert m.yan('X','X')
