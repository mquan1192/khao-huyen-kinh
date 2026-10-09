from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]
s=importlib.util.spec_from_file_location('b',R/'RELEASE/evidence_boundaries_v1.py');b=importlib.util.module_from_spec(s);s.loader.exec_module(b)

def test_01_calendar_r2200_no_bytes(): assert b.historical_calendar_gate(witness='R2200')['state']=='DISABLED_BLOCKED_BY_TABLE'
def test_02_calendar_a1237_no_bytes(): assert b.historical_calendar_gate(witness='A.1237')['state']=='DISABLED_BLOCKED_BY_TABLE'
def test_03_calendar_vhv_no_bytes(): assert b.historical_calendar_gate(witness='VHv.2814')['state']=='DISABLED_BLOCKED_BY_TABLE'
def test_04_calendar_unknown(): assert b.historical_calendar_gate(witness='X')['state']=='BLOCKED_UNKNOWN_WITNESS'
def test_05_calendar_rows_no_full_year(): assert b.historical_calendar_gate(witness='R2200',page_bytes_sha256='abc',table_rows=12)['state']=='EVIDENCE_PACKET_READY_NOT_FULL_YEAR'
def test_06_a1237_layer_guard(): assert b.historical_calendar_gate(witness='A.1237',page_bytes_sha256='abc',table_rows=12,full_year_ready=True)['state']=='BLOCKED_RAW_CORRECTED_LAYER_NOT_SEPARATED'
def test_07_a1237_ready_for_qa_not_enabled():
 r=b.historical_calendar_gate(witness='A.1237',page_bytes_sha256='abc',table_rows=12,full_year_ready=True,raw_corrected_separated=True);assert r['state']=='FULL_YEAR_EVIDENCE_PACKET_READY_FOR_QA' and not r['enabled'] and r['auto_promote'] is False
def test_08_quanshu_ready(): assert b.ziwei_gate('QUANSHU_WIKISOURCE')['enabled']
def test_09_iztro_ready(): assert b.ziwei_gate('IZTRO_MAIN_OBSERVED_2026_09_12')['enabled']
def test_10_reverse_doc_blocked(): assert b.ziwei_gate('PRIOR_DOC_REVERSE_FROM_YIN')['state']=='DOCUMENTATION_ONLY_UNBOUND'
def test_11_jielan_no_page(): assert b.ziwei_gate('JIELAN_1581')['state']=='PRIMARY_PAGE_REQUIRED'
def test_12_jielan_page_not_auto():
 r=b.ziwei_gate('JIELAN_1581',direct_jielan_page=True);assert r['state']=='PRIMARY_PAGE_PRESENT_REQUIRES_RULE_EXTRACTION_QA' and not r['enabled'] and not r['auto_promote']
def test_13_ziwei_unknown(): assert b.ziwei_gate('FAKE')['state']=='UNKNOWN_PROFILE_BLOCKED'
def test_14_qz_zhangguo_relative(): assert b.qizheng_gate('ZHANGGUO_29_DAY_PER_DEGREE')['enabled']
def test_15_qz_tushubian_relative(): assert b.qizheng_gate('TUSHUBIAN_MING')['enabled']
def test_16_qz_unknown(): assert b.qizheng_gate('FAKE')['state']=='UNKNOWN_PROFILE_BLOCKED'
def test_17_qz_bad_mode(): assert b.qizheng_gate('TUSHUBIAN_MING',mode='generic')['state']=='UNKNOWN_MODE_BLOCKED'
def test_18_qz_absolute_all_missing(): assert len(b.qizheng_gate('TUSHUBIAN_MING',mode='absolute')['missing'])==4
def test_19_qz_abs_epoch_only(): assert len(b.qizheng_gate('TUSHUBIAN_MING',mode='absolute',epoch='e')['missing'])==3
def test_20_qz_abs_calendar_only(): assert 'calendar_profile' not in b.qizheng_gate('TUSHUBIAN_MING',mode='absolute',calendar_profile='c')['missing']
def test_21_qz_abs_coord_only(): assert 'coordinate_frame' not in b.qizheng_gate('TUSHUBIAN_MING',mode='absolute',coordinate_frame='f')['missing']
def test_22_qz_abs_mansion_only(): assert 'mansion_degree_profile' not in b.qizheng_gate('TUSHUBIAN_MING',mode='absolute',mansion_degree_profile='m')['missing']
def test_23_qz_abs_inputs_no_auto():
 r=b.qizheng_gate('TUSHUBIAN_MING',mode='absolute',epoch='e',calendar_profile='c',coordinate_frame='f',mansion_degree_profile='m');assert r['state']=='ABSOLUTE_INPUTS_PRESENT_REQUIRES_SOURCE_QA' and not r['enabled'] and not r['auto_promote']
def test_24_summary_calendar(): assert b.release_boundary_summary()['historical_vietnam_calendar']=='DISABLED_BLOCKED_BY_TABLE'
def test_25_summary_ziwei(): assert b.release_boundary_summary()['ziwei']=='ENABLED_PARTIAL_PROFILE_SPECIFIC'
def test_26_summary_qizheng(): assert b.release_boundary_summary()['qizheng'].endswith('RELATIVE_ONLY')
def test_27_predictive_false(): assert b.release_boundary_summary()['predictive_claim_allowed'] is False
def test_28_registry_p1_zero(): assert yaml.safe_load((R/'REGISTRIES/LR_B_EVIDENCE_BOUNDARY_CLOSURE.yaml').read_text())['release_decision']['enabled_scope_P1']==0
def test_29_registry_calendar_external(): assert yaml.safe_load((R/'REGISTRIES/LR_B_EVIDENCE_BOUNDARY_CLOSURE.yaml').read_text())['historical_calendar']['blocker_type']=='EXTERNAL_SOURCE_BYTES'
def test_30_registry_empirical_honest(): assert yaml.safe_load((R/'REGISTRIES/LR_B_EVIDENCE_BOUNDARY_CLOSURE.yaml').read_text())['empirical']['predictive_claim_allowed'] is False
