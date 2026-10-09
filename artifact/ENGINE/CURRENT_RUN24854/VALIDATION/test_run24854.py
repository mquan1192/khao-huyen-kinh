import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'sequence_intelligence_v3.py';s=importlib.util.spec_from_file_location('o',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_unknown(): assert m.result('X',{})['state'].startswith('BLOCKED')
def test_complete(): assert m.result('UNORDERED_NUMBER_SET',{})['state']=='ANALYSIS_COMPLETE'
def test_default_no_signal(): assert m.result('UNORDERED_NUMBER_SET',{})['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_candidate_preserved(): assert m.result('ORDERED_NUMBER_SEQUENCE',{},[(1,2)])['candidates']==[(1,2)]
def test_rank_not_prob(): assert m.result('SCALAR_TIME_SERIES',{})['ranking_is_probability'] is False
