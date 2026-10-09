from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/reproducibility.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def meta():return {'artifact_version':'0.8.0-alpha','through_run':18154,'contract_version':'1.0','capability_manifest_hash':'abc'}
def test_digest_deterministic(): assert m.digest({'b':2,'a':1})==m.digest({'a':1,'b':2})
def test_resume_ready(): assert m.resume(m.checkpoint(meta(),{'x':1}))['status']=='RESUME_READY'
def test_corrupt_blocked():
 b=m.checkpoint(meta(),{'x':1});b['state']={'x':2};assert m.resume(b)['status']=='CHECKPOINT_CORRUPT'
def test_metadata_present(): assert set(m.checkpoint(meta(),{})['meta'])==set(m.IMMUTABLE_KEYS)
def test_reproducible(): assert m.reproducible({'x':[1,2]},{'x':[1,2]})
