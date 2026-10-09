import sys;from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'PRODUCTION'))
from readiness_matrix import *
def base():return {'api_stable':True,'repro_bundle':True,'lineage':True,'benchmark':True,'full_regression':True,'guardian_embedded':True,'handoff_verified':True,'source_provenance_grade':'B','empirical_status':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
def test_01_research():assert readiness(base())['status']=='RESEARCH_PLATFORM_RELEASE_CANDIDATE'
def test_02_noclaim():assert not readiness(base())['predictive_claim']
def test_03_emp():
 x=base();x['empirical_status']='QUALIFIED_PROSPECTIVE_CANDIDATE';assert readiness(x)['predictive_claim']
def test_04_empstatus():
 x=base();x['empirical_status']='QUALIFIED_EXPERIMENTAL_CANDIDATE';assert readiness(x)['status']=='EMPIRICALLY_QUALIFIED_RELEASE_CANDIDATE'
def test_05_techfail():
 x=base();x['api_stable']=False;assert readiness(x)['status']=='NOT_RELEASE_READY'
def test_06_guardfail():
 x=base();x['handoff_verified']=False;assert readiness(x)['status']=='NOT_RELEASE_READY'
def test_07_sourcec():
 x=base();x['source_provenance_grade']='C';assert not readiness(x)['dimensions']['source_provenance']
def test_08_source_not_block_platform():
 x=base();x['source_provenance_grade']='C';assert readiness(x)['status']=='RESEARCH_PLATFORM_RELEASE_CANDIDATE'
def test_09_blockemp():assert 'empirical' in blockers(base())
def test_10_blocknoneemp():
 x=base();x['empirical_status']='QUALIFIED_PROSPECTIVE_CANDIDATE';assert 'empirical' not in blockers(x)
def test_11_dims():assert set(readiness(base())['dimensions'])==set(DIMENSIONS)
def test_12_false_emp_unknown():
 x=base();x['empirical_status']='X';assert not readiness(x)['dimensions']['empirical']
