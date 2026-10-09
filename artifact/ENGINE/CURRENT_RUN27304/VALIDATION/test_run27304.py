import pathlib,yaml
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'SCHEMAS'/'TRACH_NHAT_PLANNER_J3_REQUEST_V1.yaml').read_text())
def test_required(): assert {'start_date','end_date','action','timezone_name'}.issubset(D['required'])
def test_user_constraints_formal(): assert D['user_constraints']['epistemic_class']=='FORMAL_MODEL'
def test_people_profile_contract(): assert 'J2_PERSON_SITE' in D['people_contract']
def test_no_raw_birth_required(): assert any('benming_ganzhi' in x for x in D['privacy'])
def test_verified_hour_option(): assert 'require_verified_hour_table' in D['user_constraints']['fields']
