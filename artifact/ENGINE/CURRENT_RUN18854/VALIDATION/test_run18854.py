from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/rc1_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ready(): assert m.qualify()['status']=='V0.9.0-RC1_READY'
def test_p0_block(): assert m.qualify(p0=1)['status']=='RC_BLOCKED'
def test_p1_block(): assert m.qualify(enabled_p1=1)['status']=='RC_BLOCKED'
def test_freeze_block(): assert 'freeze' in m.qualify(freeze=False)['failed']
def test_authority_boundary(): assert m.authority()=={'standalone_rc':True,'canonical_promotion':False,'predictive_claim':False}
