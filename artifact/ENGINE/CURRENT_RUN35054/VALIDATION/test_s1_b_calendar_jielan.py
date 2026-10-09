from pathlib import Path
import importlib.util, yaml
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('s1evb',R/'CURRENT_RUN35054/SOURCE_EVIDENCE/evidence_recovery_s1.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
E=load(); SRC=yaml.safe_load((R/'CURRENT_RUN35054/SOURCE_EVIDENCE/S1_PUBLIC_SOURCE_EVIDENCE.yaml').read_text())
def test_01_three_late_nguyen_witnesses(): assert [x['year'] for x in SRC['sources']['vietnamese_hiep_ky_calendar']['public_image_witnesses']]==[1933,1942,1944]
def test_02_late_witnesses_do_not_resolve_1850(): assert SRC['sources']['vietnamese_hiep_ky_calendar']['resolves_1850_boundary'] is False
def test_03_late_witnesses_do_not_resolve_a1237_r2200(): assert SRC['sources']['vietnamese_hiep_ky_calendar']['resolves_A1237_R2200'] is False
def test_04_calendar_remains_blocked_without_target_bytes(): assert E.calendar_status()['state']=='TARGET_BOUNDARY_BLOCKED' and E.calendar_status()['usable'] is False
def test_05_no_cross_period_substitution(): assert E.calendar_status()['cross_period_substitution'] is False
def test_06_no_modern_astronomy_fallback(): assert E.calendar_status()['modern_astronomy_fallback'] is False
def test_07_target_bytes_only_condition_for_usable_gate(): assert E.calendar_status(target_boundary_bytes=True)['usable'] is True
def test_08_jielan_direct_bytes_missing(): assert SRC['sources']['jielan_1581']['direct_1581_page_bytes_recovered'] is False
def test_09_jielan_no_operator_promotion(): assert E.jielan_status()['technical_operator_promotion'] is False
def test_10_jielan_promotion_requires_direct_bytes(): assert E.jielan_status(direct_1581_page_bytes=True)['technical_operator_promotion'] is True
