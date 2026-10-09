import importlib.util,pathlib,yaml
R=pathlib.Path(__file__).parents[1];P=R/'ORCHESTRATION'/'context_validator_j2.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_person_ready(): assert m.validate_person({'benming_ganzhi':'甲子','benming_provenance':'USER_SUPPLIED_EXPLICIT'})['state']=='READY'
def test_no_age_shortcut(): assert m.validate_person({'benming_ganzhi':'甲子'})['state']=='INVALID_OR_UNVERIFIED_PERSON_CONTEXT'
def test_site_missing_ok_as_state(): assert m.validate_site(None)['state']=='NO_SITE_CONTEXT'
def test_site_branch_subset(): assert m.validate_site({'sitting_branch':'子','facing_branch':'午','orientation_provenance':'USER_MEASURED'})['state']=='READY'
def test_site_no_address_infer(): assert m.validate_site({'sitting_branch':'NW','orientation_provenance':'ADDRESS_GUESS'})['state']=='UNSUPPORTED_SITE_ORIENTATION'
