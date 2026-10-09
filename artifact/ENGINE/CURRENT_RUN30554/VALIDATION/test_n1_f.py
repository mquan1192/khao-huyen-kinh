import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'multi_goal_router_n1.py';s=importlib.util.spec_from_file_location('r3',P);m=importlib.util.module_from_spec(s);sys.modules['r3']=m;s.loader.exec_module(m)
def test_unknown_ignored(): assert m.normalize(['X'])==[]
def test_q(): assert m.normalize(['question'])==['QUESTION_DIVINATION']
def test_nums(): assert m.normalize(['numbers'])==['SEQUENCE_INTELLIGENCE']
def test_natal(): assert m.normalize(['natal'])==['PERSONAL_DESTINY']
def test_multi_order(): assert m.normalize(['date','destiny'])==['AUSPICIOUS_DATE','PERSONAL_DESTINY']
