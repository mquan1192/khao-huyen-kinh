from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]
s=importlib.util.spec_from_file_location('g',R/'QIZHENG/qizheng_profile_gate_c23.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d(): return yaml.safe_load((R/'REGISTRIES/QIZHENG_COORDINATE_MAPPING_C23_V1.yaml').read_text(encoding='utf-8'))
def test_architecture_order(): assert d()['architecture'][0]=='ASTRONOMICAL_COMPUTATION' and d()['architecture'][-1]=='RULE_INTERPRETATION_LAYER'
def test_missing_profile_blocks(): assert m.route(astronomy_ready=True)['status']=='BLOCKED_PROFILE_MAPPING'
def test_named_profiles_route(): assert m.route(astronomy_ready=True,zodiac_profile='Z1',mansion_profile='M1',epoch_profile='E1')['status']=='PROFILE_SPECIFIC_MAPPING_READY'
def test_identity_firewall(): assert m.modern_ephemeris_proves_historical_identity() is False
def test_provenance_present(): assert d()['provenance']['inherited'].startswith('CURRENT_RUN11604/')
