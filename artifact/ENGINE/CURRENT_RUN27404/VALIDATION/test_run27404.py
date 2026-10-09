import importlib.util,pathlib,datetime
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'planner_core_j3.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_evaluate_shape():
 x=m.TrachNhatPlannerJ3().evaluate(datetime.date(2027,2,10),action='祭祀'); assert {'generic','compatibility','hour_resolution','strict_date'}.issubset(x)
def test_claim_no_empirical(): assert 'NO_EMPIRICAL' in m.TrachNhatPlannerJ3().evaluate(datetime.date(2027,2,10),action='祭祀')['claim_boundary']
def test_user_forbidden_blocks(): assert not m.TrachNhatPlannerJ3().evaluate(datetime.date(2027,2,10),action='祭祀',user_constraints={'forbidden_dates':['2027-02-10']})['strict_date']
def test_missing_site_reviews_construction(): assert 'PERSON_SITE_REVIEW_OR_CONFLICT' in m.TrachNhatPlannerJ3().evaluate(datetime.date(2027,2,10),action='修造動土')['review_reasons']
def test_verified_hour_requirement_can_block():
 x=m.TrachNhatPlannerJ3().evaluate(datetime.date(2027,2,10),action='祭祀',user_constraints={'require_verified_hour_table':True}); assert x['strict_date_hour'] is False or x['hour_resolution']['selection_state']=='SOURCE_TABLE_READY'
