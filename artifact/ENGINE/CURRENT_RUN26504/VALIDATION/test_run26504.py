import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'debt_conflict_i3.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_pass(): assert m.audit()['state']=='PASS'
def test_debt_open(): assert m.audit()['open_debt']>=4
def test_no_release_blocker(): assert m.audit()['release_blockers']==0
def test_conflicts(): assert m.audit()['conflicts_preserved']
def test_no_auto_promote(): assert not m.audit()['auto_promoted']
