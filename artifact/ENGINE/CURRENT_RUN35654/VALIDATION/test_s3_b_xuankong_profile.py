from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('s3b',R/'CURRENT_RUN35654/SOURCE_EVIDENCE/fengshui_profile_recovery_s3.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
E=load(); L=yaml.safe_load((R/'CURRENT_RUN35654/SOURCE_EVIDENCE/S3_FENGSHUI_WITNESS_PROFILE_LEDGER.yaml').read_text())
def test_01_temporal_profile_recovered(): assert L['xuan_kong']['result']['named_temporal_semantic_profile_recovered'] is True
def test_02_period1_claim_preserved(): assert E.xuan_kong_period_semantic(1)['duration_claim']==160
def test_03_period4_claim_preserved(): assert E.xuan_kong_period_semantic(4)['duration_claim']==50
def test_04_period5_split_preserved(): assert 'SPLIT' in E.xuan_kong_period_semantic(5)['duration_claim']
def test_05_period9_claim_preserved(): assert E.xuan_kong_period_semantic(9)['duration_claim']==60
def test_06_not_modern_equivalence(): assert E.xuan_kong_period_semantic(8)['generic_modern_period_equivalence'] is False
def test_07_invalid_period_blocked(): assert E.xuan_kong_period_semantic(10)['state']=='BLOCKED_INVALID_PERIOD'
def test_08_year_router_blocked(): assert E.xuan_kong_route_year(2026)['state']=='BLOCKED_EPOCH_ANCHOR_AND_OPERATOR_PROFILE'
def test_09_no_generic_fallback(): assert E.xuan_kong_route_year(2026)['generic_20_year_fallback'] is False
def test_10_flying_star_blocked(): assert E.xuan_kong_route_year(2026)['flying_star_grid_executable'] is False
