from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'ZIWEI/timing_composer_k1.py';s=importlib.util.spec_from_file_location('k1comp',P);m=importlib.util.module_from_spec(s);sys.modules['k1comp']=m;s.loader.exec_module(m)
def test_layers(): assert len(m.compose()['layers'])==3
def test_double_adverse(): assert m.compose({'state':'ADVERSE'},{'state':'ADVERSE'},{})['interaction']=='TRADITIONAL_COMPOUND_ADVERSE_SIGNAL'
def test_double_good(): assert m.compose({'state':'FAVORABLE'},{'state':'FAVORABLE'},{})['interaction']=='TRADITIONAL_COMPOUND_FAVORABLE_SIGNAL'
def test_mixed(): assert m.compose({'state':'FAVORABLE'},{'state':'ADVERSE'},{})['interaction']=='MIXED_REQUIRES_CONTEXT'
def test_no_determinism(): assert m.compose()['deterministic_forecast'] is False
