import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'site_action_compat_j2.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_construction_requires_site(): assert m.evaluate('修造動土',None,{'day':'甲子'})['state']=='MISSING_SITE_CONTEXT'
def test_site_trine_preferred(): assert m.site_relation('子','申')['relation']=='三合'
def test_site_clash(): assert m.site_relation('子','午')['relation']=='衝山'
def test_marriage_no_site_rule(): assert m.evaluate('嫁娶',{'sitting_branch':'子'},{'day':'甲子'})['state']=='NO_ACTION_SPECIFIC_SITE_RULE_IN_J2'
def test_opening_no_fake_person_site_rule(): assert m.evaluate('開市',None,{'day':'甲子'})['site_required'] is False
