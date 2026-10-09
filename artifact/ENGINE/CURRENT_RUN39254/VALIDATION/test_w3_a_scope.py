from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'OPERATORS/release_scope_w3.py';s=importlib.util.spec_from_file_location('w3a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_supported_nonempty(): assert len(M.SUPPORTED)>=8
def test_02_excluded_six(): assert len(M.EXCLUDED)==6
def test_03_supported_allowed(): assert M.scope_check(['trach_nhat_bounded_subset'])['allowed']
def test_04_full_trach_blocked(): assert not M.scope_check(['trach_nhat_full_60_day_table'])['allowed']
def test_05_calendar_blocked(): assert not M.scope_check(['calendar_historical_conversion'])['allowed']
def test_06_unknown_blocked(): assert not M.scope_check(['made_up'])['allowed']
def test_07_zero_debt_not_required(): assert M.debt_state()['release_scope_requires_zero_debt'] is False
def test_08_bounded_true(): assert M.release_scope()['bounded']
def test_09_no_predictive_claims(): assert M.release_scope()['full_predictive_claims'] is False
def test_10_disjoint(): assert not (M.SUPPORTED & M.EXCLUDED)
