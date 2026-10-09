import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'countermeasure_f3.py';s=importlib.util.spec_from_file_location('c',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_bad_bed_relocate(): assert m.candidates({'zones':[{'zone_type':'BED','star':'絕命','class':'BAD'}]})['candidates'][0]['action'].startswith('RELOCATE')
def test_good_door_preserve(): assert m.candidates({'zones':[{'zone_type':'MAIN_DOOR','star':'生氣','class':'GOOD'}]})['candidates'][0]['action'].startswith('PRESERVE')
def test_desk_not_source_extended(): assert m.candidates({'zones':[{'zone_type':'DESK','star':'生氣','class':'GOOD'}]})['candidates']==[]
def test_no_guarantee(): assert m.candidates({'zones':[]})['guaranteed_effect'] is False
def test_profile(): assert 'BAT_TRACH' in m.candidates({'zones':[]})['profile']
