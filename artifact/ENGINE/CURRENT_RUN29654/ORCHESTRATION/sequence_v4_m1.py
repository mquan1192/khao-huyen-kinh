from pathlib import Path
import importlib.util,sys
def _load(name,p):s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
BASE=Path(__file__).parents[1];NS=_load('ns_m1',BASE/'SEQUENCE'/'nested_selection_m1.py');MT=_load('mt_m1',BASE/'SEQUENCE'/'metrics_m1.py')
def plan(dataset_type,n,models):
 if dataset_type not in {'UNORDERED_NUMBER_SET','ORDERED_NUMBER_SEQUENCE','SCALAR_TIME_SERIES','MULTIVARIATE_TIME_SERIES'}:return {'state':'BLOCKED_UNSUPPORTED_DATASET_TYPE'}
 p=NS.nested_protocol(n,models)
 return {**p,'dataset_type':dataset_type,'leakage_policy':'MODEL_SELECTION_INNER_ONLY_FINAL_SCORE_OUTER_ONLY','predictive_claim':False}
