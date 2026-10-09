from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'FENGSHUI/family_router_c35.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_profiles_exist(): assert m.profile('ZHAIJING_ROUTE_LITERAL') and m.profile('XIEJI_24SHAN_V1')
def test_families_distinct(): assert m.profile('ZHAIJING_ROUTE_LITERAL')['family']!=m.profile('XIEJI_24SHAN_V1')['family']
def test_no_cross_inheritance(): assert m.compatible('ZHAIJING_ROUTE_LITERAL','XIEJI_24SHAN_V1') is False
def test_unknown_profile(): assert m.profile('NONE') is None
def test_no_generic_engine(): assert m.generic_engine_allowed() is False
