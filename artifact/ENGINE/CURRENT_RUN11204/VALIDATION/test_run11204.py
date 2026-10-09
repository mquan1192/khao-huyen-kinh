import sys,pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'DLR'));import shehai_hardening_v2 as m

def test_classes_meng(): assert m.season_class('寅')=='MENG'
def test_classes_zhong(): assert m.season_class('子')=='ZHONG'
def test_classes_ji(): assert m.season_class('辰')=='JI'
def test_unique(): assert m.choose_deepest([{'depth':1},{'depth':5}])['candidate']['depth']==5
def test_tie(): assert m.choose_deepest([{'depth':5},{'depth':5}])['status'].startswith('TIE_')
def test_empty(): assert m.choose_deepest([])['status']=='BLOCKED_NO_CANDIDATE'
def test_meng_unique(): assert m.later_meng_zhong_ji_tie([{'lower_branch':'寅'},{'lower_branch':'子'}])['class']=='MENG'
def test_meng_tied(): assert m.later_meng_zhong_ji_tie([{'lower_branch':'寅'},{'lower_branch':'申'},{'lower_branch':'子'}])['status']=='UNRESOLVED_WITHIN_CLASS'
def test_zhong_when_no_meng(): assert m.later_meng_zhong_ji_tie([{'lower_branch':'子'},{'lower_branch':'辰'}])['class']=='ZHONG'
def test_ji(): assert m.later_meng_zhong_ji_tie([{'lower_branch':'辰'}])['class']=='JI'
def test_jingyou_guard(): assert 'NOT_RETROJECTED' in m.jingyou_gate([])['status']
def test_no_false_identity(): assert m.jingyou_gate([1])['status']!='RESOLVED_LATER_PROFILE'
