from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('s2b',R/'CURRENT_RUN35354/SOURCE_EVIDENCE/source_qa_s2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
E=load();L=yaml.safe_load((R/'CURRENT_RUN35354/SOURCE_EVIDENCE/S2_FACSIMILE_QA_LEDGER.yaml').read_text())
def test_01_late_routes_confirmed(): assert L['calendar_page_qa']['repository_page_image_routes_confirmed'] is True
def test_02_target_1850_not_recovered(): assert L['calendar_page_qa']['target_1850_page_table_recovered'] is False
def test_03_a1237_r2200_not_recovered(): assert L['calendar_page_qa']['A1237_R2200_target_bytes_recovered'] is False
def test_04_full_year_not_ready(): assert L['calendar_page_qa']['full_year_machine_table_ready'] is False
def test_05_calendar_gate_blocked(): assert E.historical_calendar_gate()['state']=='TARGET_BOUNDARY_BLOCKED'
def test_06_cross_period_forbidden(): assert E.historical_calendar_gate()['cross_period_substitution'] is False
def test_07_target_bytes_are_required(): assert E.historical_calendar_gate(target_boundary_table=True)['usable'] is True
def test_08_jielan_still_blocked(): assert L['jielan_page_qa']['direct_1581_page_bytes_recovered'] is False
def test_09_s2_zero_debts_resolved(): assert E.s2_result()['resolved_debt_count']==0
def test_10_no_release_promotion(): assert E.s2_result()['release'] is False and E.s2_result()['canonical_promotion'] is False
