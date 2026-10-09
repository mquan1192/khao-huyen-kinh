from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def audit(): return yaml.safe_load((ROOT/'CURRENT_RUN21304/REGISTRIES/D1_FACTOR_EXECUTION_AUDIT.yaml').read_text(encoding='utf-8'))
def test_inventory_129(): assert audit()['inventory_labels']==129
def test_rule_bodies_129(): assert int(str(audit()['rule_body_inventory']).split('/')[0])==129
def test_legacy_gap_recorded(): assert int(str(audit()['legacy_end_to_end_engine_declared_coverage']).split('/')[0])==75
def test_gap_not_promoted(): assert 'RULE_BODY_MATERIALIZED_DOES_NOT_EQUAL_UNIFIED_EXECUTABLE_FACTOR_PIPELINE' in audit()['finding']
def test_active_dev_line():
    line=yaml.safe_load((ROOT/'DEVELOPMENT/CURRENT_DEV_POINTER.yaml').read_text())['active_line']
    assert line.startswith('V0.') and line.endswith('.x-DEV')
