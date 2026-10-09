import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'conflict_preserver_h2.py';s=importlib.util.spec_from_file_location('c',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_conflict(): assert len(m.preserve([{'topic':'T','profile':'A','finding':'X'},{'topic':'T','profile':'B','finding':'Y'}])['conflicts'])==1
def test_same_finding_no_conflict(): assert m.preserve([{'topic':'T','profile':'A','finding':'X'},{'topic':'T','profile':'B','finding':'X'}])['conflicts']==[]
def test_split(): assert m.preserve([{'topic':'T','profile':'A','finding':'X'},{'topic':'T','profile':'B','finding':'Y'}])['conflicts'][0]['resolution']=='PROFILE_SPLIT'
def test_not_normalized(): assert m.preserve([])['normalized'] is False
def test_outputs_preserved(): assert len(m.preserve([{'topic':'T'}])['outputs'])==1
