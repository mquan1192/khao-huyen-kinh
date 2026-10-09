from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'SOURCE_EVIDENCE/primary_access_v2.py'
s=importlib.util.spec_from_file_location('v2b',P); M=importlib.util.module_from_spec(s); s.loader.exec_module(M)
def test_01_three_calendar_targets(): assert M.calendar_targets()['distinct_targets']==['target_1850_boundary','A1237','R2200']
def test_02_no_conflation(): assert M.calendar_targets()['conflate'] is False
def test_03_calendar_bytes_not_all_recovered(): assert M.calendar_targets()['all_target_bytes_recovered'] is False
def test_04_jielan_direct_false(): assert M.jielan_gate()['direct_1581_repository_bytes'] is False
def test_05_derivative_not_direct(): assert M.jielan_gate()['derivative_is_direct'] is False
def test_06_community_not_authoritative(): assert M.jielan_gate()['community_report_authoritative'] is False
def test_07_imprint_conflict_preserved(): assert 'UNRESOLVED' in M.jielan_gate()['imprint_variant_state']
def test_08_no_imprint_canonicalization(): assert M.jielan_gate()['canonicalize_imprint'] is False
def test_09_no_operator_promotion(): assert M.jielan_gate()['operator_promotion'] is False
def test_10_no_debt_closure(): assert M.closure_summary()['resolved_debt_count']==0
