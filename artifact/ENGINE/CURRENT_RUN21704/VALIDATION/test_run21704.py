import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'TRACH_NHAT/adjudicator_d2.py';s=importlib.util.spec_from_file_location('a',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def a():return m.TraditionalAdjudicatorD2()
def test_unmixed_yi():assert a().adjudicate(raw_state='YI',matched_yi=['天德'],matched_ji=[],active_factors=['天徳'])['publication']=='YI_ONLY'
def test_mixed_without_class_fails_closed():assert a().adjudicate(raw_state='BOTH',matched_yi=['天徳'],matched_ji=['月破'],active_factors=['天徳','月破'])['publication']=='NO_AUTO_PICK'
def test_middle_with_de_yi():assert a().adjudicate(raw_state='BOTH',matched_yi=['相日'],matched_ji=['月害'],active_factors=['相日','月害','天徳'],balance_resolution={'balance_class':'MIDDLE'})['publication']=='YI_ONLY'
def test_middle_without_de_ji():assert a().adjudicate(raw_state='BOTH',matched_yi=['相日'],matched_ji=['月害'],active_factors=['相日','月害'],balance_resolution={'balance_class':'MIDDLE'})['publication']=='JI_ONLY'
def test_de_still_ji_retained():assert a().adjudicate(raw_state='BOTH',matched_yi=['相日'],matched_ji=['X'],active_factors=['天徳'],balance_resolution={'balance_class':'UPPER'},de_still_ji=True)['publication']=='YI_WITH_RETAINED_SPECIAL_JI'
