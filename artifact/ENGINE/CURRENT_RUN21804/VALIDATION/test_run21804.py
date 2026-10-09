import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'TRACH_NHAT/date_decision_d2.py';s=importlib.util.spec_from_file_location('d',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return m.DateDecisionD2()
def test_mixed_unknown_failclosed():assert d().evaluate(raw_state='BOTH',matched_yi=['A'],matched_ji=['B'],active_factors=['A','B'])['fail_closed'] is True
def test_source_case_can_resolve():assert d().evaluate(raw_state='BOTH',matched_yi=['相日'],matched_ji=['月害'],active_factors=['相日','月害','天徳'],source_case_id='PING_SHEN_XIANG_YUEHAI')['adjudication']['publication']=='YI_ONLY'
def test_external_class_supported():assert d().evaluate(raw_state='BOTH',matched_yi=['A'],matched_ji=['B'],active_factors=['A'],validated_balance_class='UPPER')['adjudication']['balance_class']=='UPPER'
def test_unresolved_count_blocks_pick():assert d().evaluate(raw_state='YI',matched_yi=['A'],matched_ji=[],active_factors=['A'],unresolved_count=1)['ranking']['auto_pick_eligible'] is False
def test_formal_claim():assert d().evaluate(raw_state='YI',matched_yi=['A'],matched_ji=[],active_factors=['A'])['ranking']['claim_class']=='FORMAL_MODEL'
