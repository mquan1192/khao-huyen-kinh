from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',R/'CURRENT_RUN13404/TAIYI/taiyi_relations_c22_v3.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def test_yan_qiu(): assert m.yan(1,1) and m.qiu({'a':1,'b':2},1)=={'a':True,'b':False}
def test_guan(): assert m.guan(4,4) and not m.guan(4,6)
def test_ge(): assert m.ge(9,1,{9:1,1:9})
def test_ji(): assert m.ji('A','T',adjacent_palace={('A','T')})['palace']
def test_not_full(): assert m.full_taiyi_engine_ready() is False
