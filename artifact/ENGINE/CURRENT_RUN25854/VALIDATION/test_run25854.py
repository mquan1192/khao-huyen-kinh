import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'provenance_failure_i1.py';s=importlib.util.spec_from_file_location('p',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_missing_work(): assert 'work' in m.verify({})['missing']
def test_corrupt(): assert m.verify({'work':'w','witness':'x','profile':'p','operator':'o','checksum_expected':'a','checksum_actual':'b'})['state']=='FAIL_CLOSED_CORRUPT_SOURCE'
def test_ok(): assert m.verify({'work':'w','witness':'x','profile':'p','operator':'o'})['capability_allowed']
def test_missing_operator(): assert not m.verify({'work':'w','witness':'x','profile':'p'})['capability_allowed']
def test_missing_list(): assert len(m.verify({})['missing'])==4
