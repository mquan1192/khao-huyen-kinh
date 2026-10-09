import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'TRACH_NHAT/action_evaluator_d3.py';s=importlib.util.spec_from_file_location('a',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def a():return m.ActionEvaluatorD3()
def test_wedding_rule_exists():assert a().evaluate('嫁娶',[])['status']=='OK'
def test_missing_rule():assert a().evaluate('NOT_AN_ACTION',[])['status']=='MISSING_RULE'
def test_sacrifice_yi():assert '天徳' in a().evaluate('祭祀',['天徳'])['matched_yi']
def test_sacrifice_ji():assert '天狗' in a().evaluate('祭祀',['天狗'])['matched_ji']
def test_both_state():assert a().evaluate('祭祀',['天徳','天狗'])['raw_state']=='BOTH'
