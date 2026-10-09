from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'BAZI/dayun_pillars_k2.py';s=importlib.util.spec_from_file_location('k2pill',P);m=importlib.util.module_from_spec(s);sys.modules['k2pill']=m;s.loader.exec_module(m)
def test_cycle60(): assert len(m.CYCLE)==60 and len(set(m.CYCLE))==60
def test_forward(): assert m.progress('甲子','FORWARD',2)['pillars']==['乙丑','丙寅']
def test_reverse(): assert m.progress('甲子','REVERSE',2)['pillars']==['癸亥','壬戌']
def test_invalid(): assert m.progress('BAD','FORWARD')['state']=='INVALID_MONTH_PILLAR'
def test_no_judgment(): assert 'favorable' not in m.progress('甲子','FORWARD')
