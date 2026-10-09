import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'cross_domain_conflict_n2.py';s=importlib.util.spec_from_file_location('cf',P);m=importlib.util.module_from_spec(s);sys.modules['cf']=m;s.loader.exec_module(m)
def c():return m.preserve([{'topic':'DATE','stance':'GO','domain':'A'},{'topic':'DATE','stance':'WAIT','domain':'B'}])
def test_conflict(): assert c()['state']=='CONFLICTS_PRESENT'
def test_preserved(): assert c()['conflicts'][0]['state']=='CONFLICT_PRESERVED'
def test_novote(): assert c()['majority_vote'] is False
def test_neutral(): assert len(m.neutral_options(c()['conflicts'][0]))==2
def test_noconflict(): assert m.preserve([{'topic':'X','stance':'GO'}])['state']=='NO_MATERIAL_CONFLICT'
