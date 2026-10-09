import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'spatial_diagnosis_f2.py';s=importlib.util.spec_from_file_location('d',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_house_north(): assert m.diagnose(0,[])['house_trigram']=='坎'
def test_qian_house_dui_zone(): assert m.diagnose(315,[{'zone_type':'BED','bearing':270}])['zones'][0]['star']=='生氣'
def test_qian_house_li_bad(): assert m.diagnose(315,[{'zone_type':'BED','bearing':180}])['zones'][0]['class']=='BAD'
def test_self_neutral(): assert m.diagnose(0,[{'zone_type':'BED','bearing':0}])['zones'][0]['class']=='NEUTRAL'
def test_zone_preserved(): assert m.diagnose(0,[{'zone_type':'DESK','bearing':90}])['zones'][0]['zone_type']=='DESK'
