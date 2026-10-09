import importlib.util,sys
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'ZIWEI/interpretation_engine_e1.py';s=importlib.util.spec_from_file_location('z',P);m=importlib.util.module_from_spec(s);sys.modules[s.name]=m;s.loader.exec_module(m)
def test_order(): assert m.interpret_structural({}).value['analysis_order'][0]=='命宮'
def test_missing_unresolved(): assert m.interpret_structural({}).value['sections'][0]['status']=='UNRESOLVED_INTERPRETATION'
def test_upper_upper(): assert m.bounded_grade({'ming_has_main_auspicious':1,'ming_dignified':1,'ming_transformed_auspicious':1,'three_directions_auspicious':1})['grade']=='UPPER_UPPER'
def test_missing_does_not_match(): assert m.bounded_grade({'ming_has_main_auspicious':1})['grade'] is None
def test_no_predictive(): assert m.interpret_structural({}).value['predictive_claim'] is False
