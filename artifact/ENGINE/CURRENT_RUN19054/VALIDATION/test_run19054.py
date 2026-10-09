from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2];s=importlib.util.spec_from_file_location('api',R/'RELEASE_RUNTIME/public_api.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);G=yaml.safe_load((R/'RELEASE/GOLDEN_FIXTURES.yaml').read_text())
def test_health_fixture():
 h=m.health();assert h['status']==G['health']['status'] and h['predictive_claim']==G['health']['predictive_claim']
def test_calendar_fixture(): assert m.route('historical_vietnam_calendar')['status']==G['calendar']['status']
def test_ziwei_missing_profile_fixture(): assert m.route('ziwei')['status']==G['ziwei_missing_profile']['status']
def test_xjbf_guard_fixture(): assert G['xjbf']['rule_body_inventory']=='129/129' and G['xjbf']['universal_operator_claim'] is False
def test_docs_parity(): assert 'DISABLED_BLOCKED_BY_TABLE' in (R/'RELEASE/EXAMPLES.md').read_text()
