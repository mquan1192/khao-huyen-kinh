from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'FENGSHUI/directional_profiles_c35.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_zhaijing_literal_26(): assert m.zhaijing_literal_count()==26
def test_xieji_exact_24(): assert len(m.xieji_24shan())==24 and len(set(m.xieji_24shan()))==24
def test_center_stems_excluded(): assert m.xieji_excludes_center_stems()
def test_xieji_qian_group(): assert m.xieji_group_of('乾')['members']==('戌','乾','亥')
def test_unknown_token(): assert m.xieji_group_of('戊') is None
