import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'compatibility_envelope_j2.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
PERSON={'person_id':'P1','benming_ganzhi':'甲子','benming_provenance':'USER_SUPPLIED_EXPLICIT'}
def test_layers_preserved(): assert set(m.evaluate(action='嫁娶',generic_calendar_state={'state':'YI'},persons=[PERSON],selection_pillars={'day':'乙丑'}))>={'generic_calendar','person_time','site'}
def test_clash_blocks_personal_auto_pass(): assert m.evaluate(action='嫁娶',generic_calendar_state={'state':'YI'},persons=[PERSON],selection_pillars={'day':'甲午'})['personal_auto_pass'] is False
def test_no_partner_matching(): assert m.evaluate(action='嫁娶',generic_calendar_state={},persons=[PERSON],selection_pillars={'day':'乙丑'})['marriage_partner_matching_used'] is False
def test_site_missing_blocks_construction(): assert m.evaluate(action='修造動土',generic_calendar_state={},persons=[PERSON],selection_pillars={'day':'乙丑'})['blockers']
def test_site_ready_construction(): assert m.evaluate(action='修造動土',generic_calendar_state={},persons=[PERSON],site={'sitting_branch':'辰','facing_branch':'戌','orientation_provenance':'USER_MEASURED'},selection_pillars={'day':'甲子'})['site']['state']=='READY_BOUNDED_SITE_RELATIONS'
