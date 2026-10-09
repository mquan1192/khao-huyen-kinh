from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'BAZI/xingyun_profile_k2.py';s=importlib.util.spec_from_file_location('k2xy',P);m=importlib.util.module_from_spec(s);sys.modules['k2xy']=m;s.loader.exec_module(m)
def prof(): return {'profile_id':'P','favorable_tokens':['印','木'],'unfavorable_tokens':['傷','金']}
def test_missing(): assert m.evaluate([], {})['state']=='MISSING_NATAL_PROFILE'
def test_good(): assert m.evaluate(['木'],prof())['state']=='SUPPORTS_NATAL_FAVORABLE'
def test_bad(): assert m.evaluate(['金'],prof())['state']=='ACTIVATES_NATAL_UNFAVORABLE'
def test_mixed(): assert m.evaluate(['木','金'],prof())['state']=='MIXED_XIJI_INTERACTION'
def test_no_probability(): assert m.evaluate(['木'],prof())['probability'] is None
