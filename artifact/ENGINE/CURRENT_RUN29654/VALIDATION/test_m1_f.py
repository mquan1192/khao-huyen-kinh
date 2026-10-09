from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'SEQUENCE_V4_M1.yaml').read_text())
def test_nested(): assert d['capabilities']['nested_model_selection']=='READY'
def test_holdout(): assert d['capabilities']['outer_holdout_evaluation']=='READY'
def test_budget(): assert d['policy']['search_budget_baseline_required'] is True
def test_noclaim(): assert d['policy']['predictive_claim_default'] is False
def test_line(): assert d['active_line']=='V0.19.x-DEV'
