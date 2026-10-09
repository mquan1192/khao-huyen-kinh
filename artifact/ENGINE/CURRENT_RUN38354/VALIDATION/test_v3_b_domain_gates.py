from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'SOURCE_EVIDENCE/primary_witness_v3.py'
s=importlib.util.spec_from_file_location('v3b',P); M=importlib.util.module_from_spec(s); s.loader.exec_module(M)
def test_01_trach_two_cadal(): assert M.trach_nhat_gate()['direct_scan_objects']==['CADAL06067698','CADAL06056523']
def test_02_trach_three_routes(): assert M.trach_nhat_gate()['scan_object_count']==3
def test_03_trach_glyphs_pending(): assert M.trach_nhat_gate()['exact_anomaly_glyphs_verified'] is False
def test_04_no_sequence_imputation(): assert M.trach_nhat_gate()['sequence_imputation_allowed'] is False
def test_05_trach_no_promotion(): assert M.trach_nhat_gate()['operator_promotion'] is False
def test_06_calendar_three_targets(): assert M.calendar_gate()['targets']==['1850_BOUNDARY','A1237','R2200']
def test_07_calendar_no_conflate(): assert M.calendar_gate()['conflate_targets'] is False
def test_08_calendar_disabled(): assert M.calendar_gate()['historical_conversion_enabled'] is False
def test_09_jielan_direct_blocked(): assert M.jielan_gate()['direct_repository_bytes'] is False
def test_10_jielan_no_promotion(): assert M.jielan_gate()['operator_promotion'] is False
