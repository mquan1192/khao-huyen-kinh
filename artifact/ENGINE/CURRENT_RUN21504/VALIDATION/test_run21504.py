from pathlib import Path
import yaml, importlib.util
ROOT=Path(__file__).resolve().parents[2]
def p(): return yaml.safe_load((ROOT/'CURRENT_RUN21504/REGISTRIES/D1_PROVENANCE_CLOSURE.yaml').read_text(encoding='utf-8'))
def test_four_source_groups(): assert len(p()['sources'])==4
def test_bafeng_conflict_preserved(): assert p()['conflicts'][0]['status']=='PROFILE_SPLIT_REQUIRED'
def test_rule_empirical_separation(): assert any('TRADITIONAL_RULE' in x for x in p()['hard_separations'])
def test_no_promotion(): assert p()['canonical_promotion'] is False
def test_profile_trace_in_output():
    q=ROOT/'CURRENT_RUN21354/XJBF/unified_factor_engine_d1.py';s=importlib.util.spec_from_file_location('u',q);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);r=m.UnifiedXJBFFactorEngineD1().generate(month_index=1,day_stem='丁',day_branch='丑',bafeng_profile='XJBF_SIKU_BAFENG_EDITORIAL_V1'); assert r['component_profiles']['八風']=='XJBF_SIKU_BAFENG_EDITORIAL_V1'
