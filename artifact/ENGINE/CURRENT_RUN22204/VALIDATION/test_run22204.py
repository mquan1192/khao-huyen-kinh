from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
d=yaml.safe_load((R/'CURRENT_RUN22204/REGISTRIES/ZIWEI_INTERPRETATION_ORDER_E1_V1.yaml').read_text())
def test_profile(): assert d['profile_id'].startswith('ZIWEI_QUANSHU')
def test_order(): assert [x['target'] for x in d['ordered_review']][:4]==['命宮','身主','三方','福德']
def test_upper(): assert 'UPPER_UPPER' in d['bounded_grade_rules']
def test_no_empirical(): assert d['empirical_claim'] is False
def test_no_promote(): assert d['canonical_promotion'] is False
