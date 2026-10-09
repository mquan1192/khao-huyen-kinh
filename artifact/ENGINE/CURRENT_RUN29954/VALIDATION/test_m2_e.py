import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'sequence_v4_m2.py';s=importlib.util.spec_from_file_location('or2',P);m=importlib.util.module_from_spec(s);sys.modules['or2']=m;s.loader.exec_module(m)
def test_eval(): assert m.evaluate_set_model({i:1 for i in range(1,11)},range(1,11),3,{1,2,3},[(1,2,3),(4,5,6)])['state']=='EVALUATED'
def test_brier(): assert m.evaluate_set_model({i:1 for i in range(1,11)},range(1,11),3,{1,2,3},[(1,2,3)])['membership_brier']>=0
def test_diversity(): assert m.evaluate_set_model({i:1 for i in range(1,11)},range(1,11),3,{1,2,3},[(1,2,3),(4,5,6)])['diversity']==1
def test_noprob(): assert m.evaluate_set_model({i:1 for i in range(1,11)},range(1,11),3,{1,2,3},[(1,2,3)])['ranking_is_probability'] is False
def test_noclaim(): assert m.evaluate_set_model({i:1 for i in range(1,11)},range(1,11),3,{1,2,3},[(1,2,3)])['predictive_claim'] is False
