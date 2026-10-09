from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/claim_firewall_v3.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_profile_not_universal(): assert not m.evaluate({'claim_class':'TRADITIONAL_RULE','capability_state':'PROFILE_SPECIFIC','universal':True,'evidence':['x']})['allowed']
def test_traditional_not_astronomical(): assert m.evaluate({'claim_class':'ASTRONOMICAL_FACT','basis':'TRADITIONAL_RULE','evidence':['x']})['reason']=='TRADITIONAL_RULE_NE_ASTRONOMICAL_FACT'
def test_no_dataset_blocks_empirical(): assert m.evaluate({'claim_class':'EMPIRICAL_CLAIM','empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET','evidence':['x']})['reason']=='NO_REAL_DATASET'
def test_predictive_needs_prospective(): assert m.evaluate({'claim_class':'PREDICTIVE_CLAIM','empirical_state':'DATA_PRESENT','prospective_validated':False,'evidence':['x']})['reason']=='PROSPECTIVE_REQUIRED'
def test_supported_computational_claim(): assert m.evaluate({'claim_class':'COMPUTATIONAL_FACT','capability_state':'PROFILE_SPECIFIC','evidence':['fixture:test']})['allowed']
