from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'GRAND_QUALIFICATION_VI_O1.yaml').read_text())
def test_date_gate(): assert d['adversarial_cases']['missing_date_timezone']=='FAIL_CLOSED'
def test_xk_gate(): assert d['adversarial_cases']['xuan_kong_missing_epoch']=='FAIL_CLOSED'
def test_seq_gate(): assert d['adversarial_cases']['sequence_no_real_dataset']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_overclaim(): assert d['policy']['overclaim_on_attack'] is False
def test_vote(): assert d['policy']['majority_vote'] is False
