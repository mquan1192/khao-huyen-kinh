import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'TRACH_NHAT/formal_ranker_d2.py';s=importlib.util.spec_from_file_location('r',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def r():return m.FormalDateRankerD2()
def test_formal_not_traditional():assert r().score(adjudication={'publication':'YI_ONLY'},matched_yi=['A'],matched_ji=[],active_factors=[])['traditional_identity'] is False
def test_not_predictive():assert r().score(adjudication={'publication':'YI_ONLY'},matched_yi=['A'],matched_ji=[],active_factors=[])['predictive_claim'] is False
def test_yi_eligible():assert r().score(adjudication={'publication':'YI_ONLY'},matched_yi=['A'],matched_ji=[],active_factors=[])['auto_pick_eligible'] is True
def test_unresolved_blocks():assert r().score(adjudication={'publication':'YI_ONLY'},matched_yi=['A'],matched_ji=[],active_factors=[],unresolved_count=1)['auto_pick_eligible'] is False
def test_no_auto_pick_low():assert r().score(adjudication={'publication':'NO_AUTO_PICK'},matched_yi=['A'],matched_ji=['B'],active_factors=[])['rank_key'][0]<0
