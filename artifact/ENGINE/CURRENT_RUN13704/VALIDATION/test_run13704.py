from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]
s=importlib.util.spec_from_file_location('g',R/'ORCHESTRATION/fengshui_profile_gate_c23.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/FENGSHUI_FAMILY_PROFILES_C23_V2.yaml').read_text(encoding='utf-8'))
def test_no_generic_engine(): assert m.generic_engine_allowed() is False
def test_literal_tension_26(): assert d()['profiles']['ZHAIJING_LITERAL_24_ROUTE_WITNESS']['literal_token_count']==26
def test_xieji_24(): assert d()['profiles']['XIEJI_24_MOUNTAIN_PROFILE']['count']==24
def test_wuji_excluded_only_in_named_profile(): assert d()['profiles']['XIEJI_24_MOUNTAIN_PROFILE']['excluded_stems']==['戊','己']
def test_profile_and_formula_required(): assert m.execute()['status']=='BLOCKED_PROFILE_REQUIRED' and m.execute('XIEJI_24_MOUNTAIN_PROFILE')['status']=='BLOCKED_FORMULA_REQUIRED'
