from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'FENGSHUI/profile_guard_c35.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_known_profile_ready(): assert m.select('XIEJI_24SHAN_V1')['status']=='READY'
def test_unknown_profile_blocked(): assert m.select('X')['status']=='PROFILE_REQUIRED'
def test_normalization_blocked(): assert m.normalize_zhaijing_to_xieji(True)['allowed'] is False
def test_xieji_wu_outside(): assert m.direction_input('戊','XIEJI_24SHAN_V1')['status']=='TOKEN_OUTSIDE_PROFILE'
def test_zhaijing_not_recast_directional(): assert m.direction_input('戊','ZHAIJING_ROUTE_LITERAL')['status']=='NON_DIRECTIONAL_LITERAL_PROFILE'
