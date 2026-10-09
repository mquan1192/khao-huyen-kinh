from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
L=load('r1lab_a',R/'CURRENT_RUN34154/SEQUENCE/benchmark_lab_r1.py')

def ds(n=60,real=False,immutable=False): return L.freeze_dataset({'dataset_id':'D','provenance':'FIXTURE','rows':[[i] for i in range(n)],'real_dataset':real,'immutable':immutable})
def test_01_missing_dataset_input(): assert L.freeze_dataset({})['state']=='BLOCKED_MISSING_DATASET_INPUT'
def test_02_real_must_be_immutable(): assert ds(real=True,immutable=False)['state']=='BLOCKED_REAL_DATASET_NOT_IMMUTABLE'
def test_03_synthetic_freeze_ready():
 o=ds(); assert o['state']=='DATASET_FROZEN' and o['empirical_eligible'] is False and len(o['dataset_hash'])==64
def test_04_real_immutable_contract_eligible(): assert ds(real=True,immutable=True)['empirical_eligible'] is True
def test_05_nested_integrity_pass(): assert L.nested_validation(ds(),['A','B'])['state']=='NESTED_INTEGRITY_PASS'
def test_06_no_models_blocked(): assert L.nested_validation(ds(),[])['state']=='BLOCKED_NO_MODELS'
def test_07_insufficient_rows(): assert L.nested_validation(ds(20),['A'])['state']=='INSUFFICIENT_DATA'
def test_08_outer_no_overlap():
 o=L.nested_validation(ds(),['A']); assert all(not(set(a)&set(b)) for a,b in o['outer_folds'])
def test_09_inner_folds_present(): assert all(x>0 for x in L.nested_validation(ds(),['A'])['inner_fold_counts'])
def test_10_scope_locked():
 o=L.nested_validation(ds(),['A']); assert o['selection_scope']=='INNER_ONLY' and o['final_evaluation_scope']=='OUTER_ONLY' and o['future_leakage_allowed'] is False
