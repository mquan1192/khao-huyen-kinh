from pathlib import Path
import importlib.util,json
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/repro_bundle_c36.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def b(): return {'profile':'P','inputs':{'x':1},'source_refs':['S'],'passage_hashes':['H'],'operator_version':'v1','expected_output':{'y':2}}
def test_complete_ready(): assert m.qualify(b())['status']=='REPRODUCIBLE_BUNDLE_READY'
def test_missing_source_blocks():
 x=b();x['source_refs']=[];assert m.qualify(x)['status']=='INCOMPLETE_REPRO_BUNDLE'
def test_hash_deterministic(): assert m.bundle_hash(b())==m.bundle_hash(dict(reversed(list(b().items()))))
def test_input_mutation_changes_hash():
 x=b();y=dict(b());y['inputs']={'x':2};assert m.bundle_hash(x)!=m.bundle_hash(y)
def test_round_trip():
 x=b();assert m.round_trip(x,json.dumps(x,ensure_ascii=False))
