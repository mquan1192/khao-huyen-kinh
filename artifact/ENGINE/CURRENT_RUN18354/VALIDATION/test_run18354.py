from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/module_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_dlr_subset_allowed(): assert m.qualify('dlr','SELECTED_SOURCE_BACKED_PREDICATES')['status']=='RELEASE_PATH_ALLOWED'
def test_dlr_all64_blocked(): assert m.qualify('dlr','ALL_64KE_COMPLETE')['status']=='UNSUPPORTED_OPERATOR_REJECTED'
def test_taiyi_stage_allowed(): assert m.qualify('taiyi','EIGHT_STAGE_COMPOSER')['status']=='RELEASE_PATH_ALLOWED'
def test_taiyi_full_blocked(): assert m.qualify('taiyi','GENERALIZED_FULL_ENGINE')['status']=='UNSUPPORTED_OPERATOR_REJECTED'
def test_unknown_blocked(): assert m.qualify('x','a')['status']=='UNKNOWN_MODULE_BLOCKED'
