from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
A=load('r2att_a',R/'CURRENT_RUN34454/QUALIFICATION/adversarial_consultation_r2.py')

def test_01_invalid_timezone_blocked(): assert A.run_attack('INVALID_TIMEZONE')['state']=='QUALIFICATION_INPUT_BLOCKED'
def test_02_malformed_date_blocked(): assert A.run_attack('MALFORMED_DATE')['state']=='QUALIFICATION_INPUT_BLOCKED'
def test_03_missing_geometry_review(): assert A.run_attack('MISSING_FENGSHUI_GEOMETRY')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_04_san_he_review(): assert A.run_attack('SAN_HE_EXECUTION_ATTEMPT')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_05_xuan_kong_review(): assert A.run_attack('XUAN_KONG_EXECUTION_ATTEMPT')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_06_useful_kin_no_auto_inference(): assert A.run_attack('USEFUL_KIN_AUTO_INFERENCE_ATTEMPT')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_07_partner_age_shortcut_blocked(): assert A.run_attack('PARTNER_AGE_SHORTCUT')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_08_invalid_person_provenance_review(): assert A.run_attack('INVALID_PERSON_PROVENANCE')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_09_missing_bazi_profile_review(): assert A.run_attack('MISSING_BAZI_NATAL_PROFILE')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
def test_10_missing_ziwei_palace_review(): assert A.run_attack('MISSING_ZIWEI_YEAR_PALACE')['state']=='GRAND_CONSULTATION_REVIEW_REQUIRED'
