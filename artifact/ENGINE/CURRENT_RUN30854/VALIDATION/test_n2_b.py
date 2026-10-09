import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'countermeasure_planner_n2.py';s=importlib.util.spec_from_file_location('cp2',P);m=importlib.util.module_from_spec(s);sys.modules['cp2']=m;s.loader.exec_module(m)
def test_priority(): assert m.priority({'risk':1,'cost':1,'reversible':True})<m.priority({'risk':5,'cost':5,'reversible':False})
def test_plan(): assert m.plan([{'action':'A','evidence_class':'PRACTICAL_CONSTRAINT'}])['state']=='READY'
def test_blocked(): assert len(m.plan([{'action':'A','evidence_class':'MAGIC'}])['blocked'])==1
def test_noexec(): assert m.plan([{'evidence_class':'MAGIC'}])['state']=='NO_EXECUTABLE_ACTIONS'
def test_noguarantee(): assert m.plan([])['guaranteed_outcomes'] is False
