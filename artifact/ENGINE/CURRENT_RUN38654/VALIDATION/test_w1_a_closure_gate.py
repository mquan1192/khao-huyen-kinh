from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'OPERATORS/debt_closure_gate_w1.py';s=importlib.util.spec_from_file_location('w1a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_six_contracts(): assert len(M.REQUIRED)==6
def test_02_current_zero(): assert M.summary()['resolved_debt_count']==0
def test_03_current_six_unresolved(): assert M.summary()['unresolved_debt_count']==6
def test_04_trach_not_closed(): assert not M.evaluate('TRACH_NHAT_FULL_60_DAY_HOUR_TABLE',M.current_evidence()['TRACH_NHAT_FULL_60_DAY_HOUR_TABLE'])['full_closure']
def test_05_calendar_not_closed(): assert not M.evaluate('CALENDAR_TABLE_BYTES',M.current_evidence()['CALENDAR_TABLE_BYTES'])['full_closure']
def test_06_jielan_not_closed(): assert not M.evaluate('JIELAN_1581_DIRECT_PRIMARY',M.current_evidence()['JIELAN_1581_DIRECT_PRIMARY'])['full_closure']
def test_07_sanhe_not_closed(): assert not M.evaluate('SAN_HE_EXECUTABLE_PROFILE',M.current_evidence()['SAN_HE_EXECUTABLE_PROFILE'])['full_closure']
def test_08_xk_not_closed(): assert not M.evaluate('XUAN_KONG_EPOCH_FLYING_STAR',M.current_evidence()['XUAN_KONG_EPOCH_FLYING_STAR'])['full_closure']
def test_09_seq_not_closed(): assert not M.evaluate('REAL_IMMUTABLE_SEQUENCE_DATASET',M.current_evidence()['REAL_IMMUTABLE_SEQUENCE_DATASET'])['full_closure']
def test_10_all_true_can_close(): assert M.evaluate('CALENDAR_TABLE_BYTES',{k:True for k in M.REQUIRED['CALENDAR_TABLE_BYTES']})['full_closure']
