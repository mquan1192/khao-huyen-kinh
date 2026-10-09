import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'dependency_audit_g1.py';s=importlib.util.spec_from_file_location('d',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_perfect(): assert round(m.pearson([1,2,3],[2,4,6]),6)==1
def test_negative(): assert round(m.pearson([1,2,3],[3,2,1]),6)==-1
def test_constant(): assert m.pearson([1,1],[2,3])==0
def test_audit_flags(): assert m.audit({'a':[1,2,3],'b':[2,4,6]})[0]['action']=='DEPENDENCY_REVIEW'
def test_audit_no_flag(): assert m.audit({'a':[1,2,3],'b':[1,0,1]},.99)==[]
