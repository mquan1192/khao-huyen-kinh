from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'OPERATORS/debt_closure_gate_w1.py';s=importlib.util.spec_from_file_location('w1b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def R(k): return M.evaluate(k,M.current_evidence()[k])
def test_01_trach_missing_page(): assert 'exact_operator_bearing_page' in R('TRACH_NHAT_FULL_60_DAY_HOUR_TABLE')['missing']
def test_02_trach_missing_conflict_clearance(): assert 'no_unresolved_glyph_conflict' in R('TRACH_NHAT_FULL_60_DAY_HOUR_TABLE')['missing']
def test_03_calendar_missing_bytes(): assert 'direct_period_table_bytes' in R('CALENDAR_TABLE_BYTES')['missing']
def test_04_calendar_missing_parser(): assert 'reproducible_parser' in R('CALENDAR_TABLE_BYTES')['missing']
def test_05_jielan_missing_direct(): assert 'direct_repository_bytes' in R('JIELAN_1581_DIRECT_PRIMARY')['missing']
def test_06_jielan_missing_imprint(): assert 'imprint_identity' in R('JIELAN_1581_DIRECT_PRIMARY')['missing']
def test_07_sanhe_missing_scope(): assert 'site_advisory_scope' in R('SAN_HE_EXECUTABLE_PROFILE')['missing']
def test_08_xk_missing_epoch(): assert 'epoch_anchor' in R('XUAN_KONG_EPOCH_FLYING_STAR')['missing']
def test_09_seq_missing_dataset(): assert 'immutable_dataset' in R('REAL_IMMUTABLE_SEQUENCE_DATASET')['missing']
def test_10_states_blocked(): assert all(v['state']=='BLOCKED_OR_PARTIAL' for v in M.summary()['results'].values())
