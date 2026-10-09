import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6004'/'PRODUCTION'));from job_spec import *
def j(**kw):
 d=dict(schema_version='1.0',job_id='J1',dataset_ref='D1',method_profiles=('NUMERICAL',),objective='TOPK',top_k=10,issued_at='2026-01-01T00:00:00Z');d.update(kw);return ResearchJobSpec(**d)
def test_01_valid(): assert j().validate()
def test_02_schema():
 try:j(schema_version='2').validate()
 except ValueError:pass
 else:assert False
def test_03_id():
 try:j(job_id='').validate()
 except ValueError:pass
 else:assert False
def test_04_topk():
 try:j(top_k=0).validate()
 except ValueError:pass
 else:assert False
def test_05_methods():
 try:j(method_profiles=()).validate()
 except ValueError:pass
 else:assert False
def test_06_canonical_stable(): assert j().canonical()==j().canonical()
def test_07_fp(): assert len(j().fingerprint())==64
def test_08_fp_stable(): assert j().fingerprint()==j().fingerprint()
def test_09_fp_diff(): assert j(top_k=9).fingerprint()!=j(top_k=10).fingerprint()
def test_10_upgrade_same(): assert upgrade_job({'schema_version':'1.0','x':1})['x']==1
def test_11_upgrade_bad():
 try:upgrade_job({'schema_version':'0.9'})
 except ValueError:pass
 else:assert False
def test_12_profiles_tuple(): assert isinstance(j().method_profiles,tuple)
def test_13_objective(): assert j().objective=='TOPK'
def test_14_schema_supported(): assert '1.0' in SUPPORTED_JOB_SCHEMA
