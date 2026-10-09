from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'LIUYAO/shi_ying_dynamic_k3.py';s=importlib.util.spec_from_file_location('k3dyn',P);m=importlib.util.module_from_spec(s);sys.modules['k3dyn']=m;s.loader.exec_module(m)
def test_pure_world6(): assert m.shi_ying(0)=={'state':'READY','world_line':6,'responding_line':3,'profile':m.PROFILE}
def test_stage1(): assert m.shi_ying(1)['world_line']==1
def test_returning(): assert m.shi_ying(7)['world_line']==3
def test_change(): assert m.change_lines([1,1,1,1,1,1],[1,6])['changed']==[0,1,1,1,1,0]
def test_scope(): assert 'ORIGINAL_POSITION_ONLY' in m.changed_line_relation(2,'克')['scope']
