from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'ZIWEI/annual_three_direction_k1.py';s=importlib.util.spec_from_file_location('k1tri',P);m=importlib.util.module_from_spec(s);sys.modules['k1tri']=m;s.loader.exec_module(m)
def test_missing(): assert m.evaluate('',[])['state']=='MISSING_YEAR_PALACE'
def test_fav(): assert m.evaluate('命',[{'state':'FAVORABLE'},{'state':'FAVORABLE'}],{})['state']=='FAVORABLE_THREE_DIRECTION_SIGNAL'
def test_adv(): assert m.evaluate('命',[{'state':'ADVERSE'},{'state':'ADVERSE'}],{})['state']=='ADVERSE_THREE_DIRECTION_SIGNAL'
def test_mix(): assert m.evaluate('命',[{'state':'ADVERSE'}],{'state':'FAVORABLE'})['state']=='MIXED_THREE_DIRECTION_SIGNAL'
def test_not_probability(): assert m.evaluate('命',[])['probability'] is None
