import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'consultation_session_n3.py';s=importlib.util.spec_from_file_location('cs5',P);m=importlib.util.module_from_spec(s);sys.modules['cs5']=m;s.loader.exec_module(m)
def test_seq_missing(): assert m.build(['sequence'],{})['state']=='MISSING_INPUT'
def test_fs_missing(): assert m.build(['feng_shui'],{})['state']=='MISSING_INPUT'
def test_question_ready(): assert m.build(['question'],{'question':'Q'})['state']=='CONSULTATION_READY'
def test_timing_ready(): assert m.build(['timing'],{'goal':'G','date_start':'A','date_end':'B','timezone':'Z'})['state']=='CONSULTATION_READY'
def test_unknown(): assert m.build(['XXX'],{})['state']=='INTENT_REQUIRED'
