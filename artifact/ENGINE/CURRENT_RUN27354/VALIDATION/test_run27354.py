import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'user_constraints_j3.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_forbidden(): assert not m.evaluate_date('2027-02-10',{'forbidden_dates':['2027-02-10']})['eligible']
def test_weekday(): assert m.evaluate_date('2027-02-13',{'allowed_weekdays':[5,6]})['eligible']
def test_constraint_is_formal(): assert m.evaluate_date('2027-02-10')['epistemic_class']=='FORMAL_MODEL'
def test_hour_preference(): assert m.order_hours([{'hour_branch':'子'},{'hour_branch':'午'}],{'preferred_hour_branches':['午']})[0]['hour_branch']=='午'
def test_invalid_hour_pref_ignored(): assert len(m.order_hours([{'hour_branch':'子'}],{'preferred_hour_branches':['X']}))==1
