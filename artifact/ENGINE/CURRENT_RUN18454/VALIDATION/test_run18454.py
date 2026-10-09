from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/module_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_xieji_allowed(): assert m.feng_shui('XIEJI_24SHAN_V1')['status']=='RELEASE_PATH_ALLOWED'
def test_zhaijing_conflict(): assert m.feng_shui('ZHAIJING_LITERAL_24_ROUTE')['status']=='CONFLICT_PROFILE_NOT_EXECUTABLE'
def test_unknown_profile(): assert m.feng_shui('X')['status']=='PROFILE_NOT_AVAILABLE'
def test_double_vote_blocked():
 x={'method':'A','profile':'P','evidence_root':'E'};assert m.compose([x,x])['status']=='DEPENDENT_DOUBLE_VOTE_BLOCKED'
def test_distinct_composition(): assert m.compose([{'method':'A','profile':'P','evidence_root':'E1'},{'method':'B','profile':'Q','evidence_root':'E2'}])['status']=='COMPOSITION_ALLOWED'
