from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/module_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ziwei_profile_required(): assert m.qualify('ziwei')['status']=='PROFILE_REQUIRED'
def test_ziwei_named_allowed(): assert m.qualify('ziwei','P')['status']=='RELEASE_PATH_ALLOWED'
def test_jielan_direct_blocked(): assert m.qualify('ziwei','P','JIELAN_DIRECT_CLAIMS_WITHOUT_FACSIMILE')['status']=='UNSUPPORTED_PATH_BLOCKED'
def test_qimen_profile_allowed(): assert m.qualify('qimen','Q')['release_state']=='ENABLED_PROFILE_SPECIFIC'
def test_unknown_blocked(): assert m.qualify('magic','P')['status']=='UNKNOWN_MODULE_BLOCKED'
