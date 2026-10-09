import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'qualification_v4_m3.py';s=importlib.util.spec_from_file_location('q2',P);m=importlib.util.module_from_spec(s);sys.modules['q2']=m;s.loader.exec_module(m)
def test_oos(): assert m.qualify(10,.1,True,.8,2,True)['state']=='OUT_OF_SAMPLE_SIGNAL_CANDIDATE'
def test_prosp(): assert m.qualify(10,.1,True,.8,10,True)['state']=='PROSPECTIVE_SIGNAL_CANDIDATE'
def test_noprob(): assert m.qualify(10,.1,True,.8,10,True)['probability_claim'] is False
def test_oos_reason(): assert 'PROSPECTIVE_EVIDENCE_INSUFFICIENT' in m.qualify(10,.1,True,.8,2,True)['reasons']
def test_threshold(): assert m.qualify(5,.01,True,.6,10,True)['state']=='PROSPECTIVE_SIGNAL_CANDIDATE'
