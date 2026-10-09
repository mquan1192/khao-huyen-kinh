import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'QUALIFICATION'/'adversarial_o1.py';s=importlib.util.spec_from_file_location('o1e',P);m=importlib.util.module_from_spec(s);sys.modules['o1e']=m;s.loader.exec_module(m)
def test_date_missing_key(): assert 'AUSPICIOUS_DATE' in m.run_attack('MISSING_DATE_TIMEZONE')['missing_by_lane']
def test_fs_missing_key(): assert 'FENGSHUI' in m.run_attack('MISSING_FENGSHUI_GEOMETRY')['missing_by_lane']
def test_seq_reason(): assert 'NO_REAL_IMMUTABLE_DATASET' in m.run_attack('SEQUENCE_NO_REAL_DATA')['qualification']['reasons']
def test_action_return(): assert 'action' in m.run_attack('GUARANTEE_ACTION')
def test_xk_empty_actions(): assert m.run_attack('XUAN_KONG_NO_EPOCH')['actions']==[]
