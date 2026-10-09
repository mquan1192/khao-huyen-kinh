from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'SEQUENCE_V4_M2.yaml').read_text())
def test_cal(): assert d['capabilities']['unordered_membership_calibration']=='READY'
def test_null(): assert d['capabilities']['budget_matched_null']=='READY'
def test_budget(): assert d['policy']['same_search_budget_for_null'] is True
def test_no_prob(): assert d['policy']['ranking_score_is_probability'] is False
def test_single(): assert d['policy']['single_event_success_not_predictive_evidence'] is True
