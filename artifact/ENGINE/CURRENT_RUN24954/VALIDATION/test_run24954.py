import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'input_contract_h1.py';s=importlib.util.spec_from_file_location('i',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_destiny_missing(): assert 'birth_datetime' in m.validate('PERSONAL_DESTINY',{})['missing']
def test_question_ready(): assert m.validate('QUESTION_DIVINATION',{'question':'x'})['state']=='READY'
def test_feng_missing(): assert 'sitting_bearing' in m.validate('FENGSHUI',{})['missing']
def test_date_ready(): assert m.validate('AUSPICIOUS_DATE',{'action_type':'嫁娶','date_start':'a','date_end':'b','timezone':'Asia/Ho_Chi_Minh'})['state']=='READY'
def test_sequence(): assert m.validate('SEQUENCE_INTELLIGENCE',{'dataset_type':'X','rows':[],'provenance':'p'})['state']=='READY'
