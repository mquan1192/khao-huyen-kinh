from pathlib import Path
import importlib.util,sys
def _load(name,p):s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
BASE=Path(__file__).parents[1];Q=_load('qv4',BASE/'SEQUENCE'/'qualification_v4_m3.py')
def report(dataset_type,validation,candidates=None):
 q=Q.qualify(validation.get('outer_folds',0),validation.get('relative_skill',0),validation.get('corrected_significant',False),validation.get('stability',0),validation.get('prospective_scored',0),validation.get('real_dataset',False))
 return {'state':'ANALYSIS_COMPLETE','dataset_type':dataset_type,'candidates':candidates or [],'predictive_state':q['state'],'qualification':q,'ranking_is_probability':False,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET' if not validation.get('real_dataset') else 'DATASET_PRESENT_VALIDATION_GATED'}
