from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'ZIWEI/north_south_half_period_k1.py';s=importlib.util.spec_from_file_location('k1half',P);m=importlib.util.module_from_spec(s);sys.modules['k1half']=m;s.loader.exec_module(m)
def test_yang_male(): assert m.classify('YANG','MALE')['governing']=='SOUTH_DOU'
def test_yin_female(): assert m.classify('YIN','FEMALE')['governing']=='SOUTH_DOU'
def test_yang_female(): assert m.classify('YANG','FEMALE')['governing']=='NORTH_DOU'
def test_major_half(): assert m.classify('YANG','MALE')['favored_half']=='LATER_FIVE_YEARS'
def test_bad(): assert m.classify('X','MALE')['state']=='INVALID_INPUT'
