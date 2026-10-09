import importlib.util,pathlib,pytest
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'dataset_freeze_g1.py';s=importlib.util.spec_from_file_location('d',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_hash_stable(): assert m.freeze([[1,2]],'UNORDERED_NUMBER_SET','x')['sha256']==m.freeze([[1,2]],'UNORDERED_NUMBER_SET','x')['sha256']
def test_hash_changes(): assert m.freeze([[1,2]],'UNORDERED_NUMBER_SET','x')['sha256']!=m.freeze([[1,3]],'UNORDERED_NUMBER_SET','x')['sha256']
def test_immutable(): assert m.freeze([1],'ORDERED_NUMBER_SEQUENCE','x')['immutable']
def test_bad_type():
 with pytest.raises(ValueError):m.freeze([], 'LOTTERY_MAGIC','x')
def test_provenance_required():
 with pytest.raises(ValueError):m.freeze([], 'SCALAR_TIME_SERIES','')
