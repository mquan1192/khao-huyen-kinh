import sys;from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'PRODUCTION'))
from repro_bundle_v2 import *
def x():return dict(dataset_hash='d',job_fingerprint='j',method_profile_hashes={'z':'1'},code_manifest_hash='c',random_seed=7,split_spec={'train_end':'t1','holdout_start':'t2'},forecast_artifact_hash='f')
def test_01_fp():assert len(bundle_fingerprint(**x()))==64
def test_02_stable():assert bundle_fingerprint(**x())==bundle_fingerprint(**x())
def test_03_freeze():assert freeze_bundle(**x())['frozen']
def test_04_verify():
 b=freeze_bundle(**x());fp=b.pop('bundle_fp');b.pop('frozen');assert verify_bundle(b,fp)
def test_05_missing():
 y=x();y.pop('dataset_hash')
 try:bundle_fingerprint(**y);assert False
 except ValueError:pass
def test_06_profiles():
 y=x();y['method_profile_hashes']={}
 try:bundle_fingerprint(**y);assert False
 except ValueError:pass
def test_07_seed():
 y=x();y['random_seed']='7'
 try:bundle_fingerprint(**y);assert False
 except TypeError:pass
def test_08_split1():
 y=x();y['split_spec']={}
 try:bundle_fingerprint(**y);assert False
 except ValueError:pass
def test_09_change_seed():
 y=x();y['random_seed']=8;assert bundle_fingerprint(**y)!=bundle_fingerprint(**x())
def test_10_change_profile():
 y=x();y['method_profile_hashes']={'z':'2'};assert bundle_fingerprint(**y)!=bundle_fingerprint(**x())
def test_11_schema():assert freeze_bundle(**x())['schema_version']=='2.0'
def test_12_notverify():
 b=freeze_bundle(**x());fp=b['bundle_fp'];b['dataset_hash']='x';b.pop('bundle_fp');b.pop('frozen');assert not verify_bundle(b,fp)
