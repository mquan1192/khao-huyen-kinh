from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'EMPIRICAL/dataset_freeze_c29.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_freeze_verifies():
 rows=[{'t':1,'y':2}];x=m.freeze('D','1','src','2026-01-01',rows);assert m.verify(x,rows)
def test_mutation_detected():
 rows=[{'t':1}];x=m.freeze('D','1','src','2026',rows);assert not m.verify(x,[{'t':2}])
def test_order_stable_dict_keys(): assert m.sha256_rows([{'a':1,'b':2}])==m.sha256_rows([{'b':2,'a':1}])
def test_row_count_bound():
 x=m.freeze('D','1','src','2026',[1,2]); assert x['row_count']==2
def test_no_real_dataset_yet(): assert yaml.safe_load((R/'REGISTRIES/C29_DATASET_FREEZE_CONTRACT_V1.yaml').read_text())['real_dataset_present'] is False
