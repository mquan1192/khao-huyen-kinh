import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6154'/'PRODUCTION'));from audit_report import *
def test_01_cov(): assert provenance_coverage([{'provenance':'x'}])['coverage']==1
def test_02_covhalf(): assert provenance_coverage([{'provenance':'x'},{'provenance':''}])['coverage']==.5
def test_03_empty(): assert provenance_coverage([])['coverage'] is None
def test_04_gaps(): assert material_gaps([{'id':'a','status':'MISSING'}])==('a',)
def test_05_no_gap(): assert material_gaps([{'id':'a','status':'RESOLVED'}])==()
def test_06_report(): assert build_audit(job_id='j',dataset_fp='d',model_fp='m',items=[],evidence_status='X')['status']=='AUDIT_REPORT'
def test_07_safe(): assert build_audit(job_id='j',dataset_fp='d',model_fp='m',items=[{'status':'RESOLVED','provenance':'p'}],evidence_status='X')['decision_safe']
def test_08_unsafe_gap(): assert not build_audit(job_id='j',dataset_fp='d',model_fp='m',items=[{'id':'x','status':'PARTIAL','provenance':'p'}],evidence_status='X')['decision_safe']
def test_09_unsafe_cov(): assert not build_audit(job_id='j',dataset_fp='d',model_fp='m',items=[{'status':'RESOLVED','provenance':''}],evidence_status='X')['decision_safe']
def test_10_job(): assert build_audit(job_id='j',dataset_fp='d',model_fp='m',items=[],evidence_status='X')['job_id']=='j'
def test_11_evidence(): assert build_audit(job_id='j',dataset_fp='d',model_fp='m',items=[],evidence_status='NO_RELIABLE_BASIS')['evidence_status']=='NO_RELIABLE_BASIS'
def test_12_order(): assert material_gaps([{'id':'b','status':'MISSING'},{'id':'a','status':'BLOCKED'}])==('b','a')
