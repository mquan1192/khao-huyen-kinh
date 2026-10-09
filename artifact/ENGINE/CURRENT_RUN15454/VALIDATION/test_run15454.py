from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'EMPIRICAL/split_protocol_c29.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_splits(): assert m.rolling_origin(10,4,2,step=2,gap=1)[0]==((0,1,2,3),(5,6))
def test_no_leak(): assert m.no_future_leak(m.rolling_origin(10,4,2,gap=1))
def test_prospective_required(): assert m.claim_gate(holdout_locked=True,walk_forward_done=True,prospective_done=False)=='NOT_ELIGIBLE'
def test_all_gate(): assert m.claim_gate(holdout_locked=True,walk_forward_done=True,prospective_done=True)=='PREDICTIVE_CLAIM_ELIGIBLE_FOR_REVIEW'
def test_empty_safe(): assert m.no_future_leak([])
