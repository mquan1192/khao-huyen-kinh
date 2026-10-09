from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
D=load('r3dc_a',R/'CURRENT_RUN34754/QUALIFICATION/final_debt_conflict_r3.py')
M=yaml.safe_load((R/'CURRENT_RUN34754/REGISTRIES/FINAL_DEBT_CONFLICT_MATRIX_RUN34754.yaml').read_text())
def test_01_matrix_ready(): assert D.matrix()['state']=='FINAL_DEBT_CONFLICT_MATRIX_READY'
def test_02_six_debts(): assert D.matrix()['debt_count']==6
def test_03_real_dataset_debt_present(): assert 'REAL_IMMUTABLE_SEQUENCE_DATASET' in D.matrix()['debt_ids']
def test_04_calendar_debt_present(): assert 'CALENDAR_TABLE_BYTES' in D.matrix()['debt_ids']
def test_05_five_conflicts(): assert D.matrix()['conflict_count']==5
def test_06_san_he_conflict_preserved(): assert D.matrix()['conflict_policies']['SAN_HE_QINGNANG_VS_RUDIYAN']=='PROFILE_SPLIT_REVIEW_REQUIRED'
def test_07_bazi_profiles_named_only(): assert D.matrix()['conflict_policies']['BAZI_SCHOOLS_YONGSHEN']=='NAMED_PROFILE_ONLY'
def test_08_no_majority_resolution(): assert D.matrix()['majority_resolution'] is False and M['majority_resolution'] is False
def test_09_contract_repair_not_domain_change(): assert D.matrix()['contract_repairs'][0]['domain_rule_changed'] is False
def test_10_external_debt_preserved(): assert D.matrix()['external_evidence_debt_preserved'] is True
