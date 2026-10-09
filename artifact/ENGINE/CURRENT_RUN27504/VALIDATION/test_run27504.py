import importlib.util,pathlib,datetime
ROOT=pathlib.Path(__file__).parents[2]
def load(p,n):s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
pc=load(ROOT/'CURRENT_RUN27404/TRACH_NHAT/planner_core_j3.py','pc');ex=load(pathlib.Path(__file__).parents[1]/'TRACH_NHAT/planner_explain_j3.py','ex')
def out():return ex.explain(pc.TrachNhatPlannerJ3().evaluate(datetime.date(2027,2,10),action='祭祀'))
def test_five_layers(): assert len(out()['trace'])==5
def test_user_constraint_formal(): assert out()['trace'][-1]['class']=='FORMAL_MODEL'
def test_hour_claim_visible(): assert out()['trace'][3]['claim']
def test_no_empirical_warning(): assert any('empirical' in x for x in out()['warnings'])
def test_historical_separate_warning(): assert any('Historical calendar' in x for x in out()['warnings'])
