from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'BAZI/dayun_start_k2.py';s=importlib.util.spec_from_file_location('k2start',P);m=importlib.util.module_from_spec(s);sys.modules['k2start']=m;s.loader.exec_module(m)
def test_yang_male_forward(): assert m.direction('YANG','MALE')['direction']=='FORWARD'
def test_yin_female_forward(): assert m.direction('YIN','FEMALE')['direction']=='FORWARD'
def test_yang_female_reverse(): assert m.direction('YANG','FEMALE')['direction']=='REVERSE'
def test_three_days_one_year(): assert m.start_age(30,'YANG','MALE')['start_age_years']==10.0
def test_no_rounding(): assert m.start_age(10,'YANG','MALE')['rounding_policy']=='NONE_PRESERVE_FRACTION'
