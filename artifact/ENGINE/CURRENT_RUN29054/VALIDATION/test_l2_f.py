from pathlib import Path
import yaml
P=Path(__file__).parents[1]/'REGISTRIES'/'FENGSHUI_L2_PROFILE_REGISTRY.yaml';d=yaml.safe_load(P.read_text())
def test_sanhe_state(): assert d['profiles']['SIKU_QINGNANG_INTERPRETIVE_L2']['state']=='PROFILE_SPECIFIC_INTERPRETIVE'
def test_xk_block(): assert d['profiles']['XUAN_KONG_SAN_YUAN_SEMANTIC_L2']['year_epoch_router']=='BLOCKED_BY_EPOCH_PROFILE'
def test_conflict(): assert d['conflicts'][0]['action']=='PROFILE_SPLIT_REVIEW_REQUIRED'
def test_policy(): assert d['policy']=='NEVER_SILENTLY_NORMALIZE_FENGSHUI_FAMILIES'
def test_no_full_claim(): assert not d['profiles']['SIKU_QINGNANG_INTERPRETIVE_L2']['full_water_method']
