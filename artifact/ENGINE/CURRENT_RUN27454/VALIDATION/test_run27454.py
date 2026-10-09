import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'planner_search_j3.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_count(): assert m.PlannerSearchJ3().search(start_date='2027-02-10',end_date='2027-02-12',action='祭祀')['evaluated_count']==3
def test_formal_rank_not_probability(): assert m.PlannerSearchJ3().search(start_date='2027-02-10',end_date='2027-02-10',action='祭祀')['ranking_claim']=='FORMAL_MODEL_NOT_PROBABILITY'
def test_historical_calendar_false(): assert m.PlannerSearchJ3().search(start_date='2027-02-10',end_date='2027-02-10',action='祭祀')['historical_calendar_used'] is False
def test_range_guard():
 try:m.PlannerSearchJ3().search(start_date='2027-01-01',end_date='2028-06-01',action='祭祀')
 except ValueError:return
 assert False
def test_weekend_constraint_changes_partition():
 x=m.PlannerSearchJ3().search(start_date='2027-02-10',end_date='2027-02-14',action='祭祀',user_constraints={'allowed_weekdays':[5,6]}); assert all(__import__('datetime').date.fromisoformat(r['date']).weekday() in [5,6] for r in x['strict_candidates'])
