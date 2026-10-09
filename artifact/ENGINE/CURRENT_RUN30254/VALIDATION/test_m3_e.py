import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'sequence_intelligence_v4_m3.py';s=importlib.util.spec_from_file_location('o3',P);m=importlib.util.module_from_spec(s);sys.modules['o3']=m;s.loader.exec_module(m)
def test_default(): assert m.report('UNORDERED_NUMBER_SET',{})['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_empirical(): assert m.report('UNORDERED_NUMBER_SET',{})['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_candidates(): assert m.report('UNORDERED_NUMBER_SET',{},[(1,2)])['candidates']==[(1,2)]
def test_noprob(): assert m.report('UNORDERED_NUMBER_SET',{})['ranking_is_probability'] is False
def test_candidate(): assert m.report('SCALAR_TIME_SERIES',{'outer_folds':10,'relative_skill':.1,'corrected_significant':True,'stability':.8,'prospective_scored':2,'real_dataset':True})['predictive_state']=='OUT_OF_SAMPLE_SIGNAL_CANDIDATE'
