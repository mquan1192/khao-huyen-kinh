import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'ORCHESTRATION'/'personal_divination_router_e3.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_natal(): assert m.route('life',True)['methods']==['ZIWEI','BAZI']
def test_natal_missing(): assert 'birth_data' in m.route('life')['missing']
def test_question(): assert m.route('question',False,True)['methods']==['LIUYAO','MEIHUA']
def test_timing(): assert 'QIMEN' in m.route('timing')['methods']
def test_unknown(): assert m.route('other')['lane']=='UNRESOLVED'
