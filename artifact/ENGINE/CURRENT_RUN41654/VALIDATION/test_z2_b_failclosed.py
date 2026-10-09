from pathlib import Path
import importlib.util,copy
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41654/MIGRATION/migration_rehearsal_z2.py';s=importlib.util.spec_from_file_location('z2b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def good(): return {'run':7,'active_line':'V0.26.x-DEV','release_action':'NONE','canonical_promotion':False,'empirical_state':M.EMPIRICAL,'horizon':'H','phase':'P','guardian_at_freeze':'HANDOFF_REQUIRED'}
def test_01_alias_supported():
 x=good();x['active_dev_line']=x.pop('active_line');assert M.normalize_mapping(x)['state']=='MIGRATION_REHEARSAL_READY'
def test_02_alias_conflict():
 x=good();x['active_dev_line']='V0.25.x-DEV';assert 'ACTIVE_LINE_ALIAS_CONFLICT' in M.normalize_mapping(x)['issues']
def test_03_bad_line():
 x=good();x['active_line']='V1.0';assert 'UNSUPPORTED_ACTIVE_LINE' in M.normalize_mapping(x)['issues']
def test_04_release_block():
 x=good();x['release_action']='RELEASE';assert 'RELEASE_AUTHORITY_VIOLATION' in M.normalize_mapping(x)['issues']
def test_05_canonical_block():
 x=good();x['canonical_promotion']=True;assert 'CANONICAL_AUTHORITY_VIOLATION' in M.normalize_mapping(x)['issues']
def test_06_empirical_block():
 x=good();x['empirical_state']='VALIDATED';assert 'EMPIRICAL_STATE_VIOLATION' in M.normalize_mapping(x)['issues']
def test_07_invalid_run():
 x=good();x['run']=0;assert 'INVALID_RUN' in M.normalize_mapping(x)['issues']
def test_08_input_not_mutated():
 x=good();y=copy.deepcopy(x);M.normalize_mapping(x);assert x==y
def test_09_blocked_never_release():
 x=good();x['release_action']='X';assert M.normalize_mapping(x)['release_action']=='NONE'
def test_10_blocked_never_canonical():
 x=good();x['canonical_promotion']=True;assert M.normalize_mapping(x)['canonical_promotion'] is False
