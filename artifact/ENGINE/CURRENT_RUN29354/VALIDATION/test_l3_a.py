import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'fengshui_v2_advisory_l3.py';s=importlib.util.spec_from_file_location('adv1',P);m=importlib.util.module_from_spec(s);sys.modules['adv1']=m;s.loader.exec_module(m)
def test_bt(): assert m.advise({'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'MAIN_DOOR','direction':'兌'}]})['state']=='BOUNDED_FENGSHUI_V2_L1'
def test_bt_action(): assert m.advise({'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'MAIN_DOOR','direction':'兌'}]})['actions'][0]['type']=='PREFER_USE'
def test_bad_action(): assert m.advise({'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'BED','direction':'離'}]})['actions'][0]['type'].startswith('REVIEW')
def test_no_guarantee(): assert m.advise({'family':'BAT_TRACH','house_trigram':'乾'})['guaranteed_outcome'] is False
def test_claim(): assert m.advise({'family':'BAT_TRACH','house_trigram':'乾'})['claim_class']=='TRADITIONAL_ADVISORY'
