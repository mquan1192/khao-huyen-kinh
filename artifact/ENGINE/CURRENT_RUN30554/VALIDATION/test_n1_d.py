import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'consultation_dag_n1.py';s=importlib.util.spec_from_file_location('d2',P);m=importlib.util.module_from_spec(s);sys.modules['d2']=m;s.loader.exec_module(m)
def test_multi_edges(): assert len(m.build(['PERSONAL_DESTINY','AUSPICIOUS_DATE'])['edges'])>5
def test_date_step(): assert 'AUSPICIOUS_DATE:ADJUDICATION' in m.build(['AUSPICIOUS_DATE'])['nodes']
def test_seq_step(): assert 'SEQUENCE_INTELLIGENCE:NULLS' in m.build(['SEQUENCE_INTELLIGENCE'])['nodes']
def test_fs_step(): assert 'FENGSHUI:COUNTERMEASURE' in m.build(['FENGSHUI'])['nodes']
def test_timing_step(): assert 'TIMING_STRATEGY:STRATEGY' in m.build(['TIMING_STRATEGY'])['nodes']
