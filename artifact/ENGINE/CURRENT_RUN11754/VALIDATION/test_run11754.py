import pathlib,sys,yaml
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'XJBF'))
import factor_engine_v3_c17 as m
e=m.XJBFC17FactorEngine(); f=yaml.safe_load((D/'XJBF'/'FACTOR_FORMULAS_XJBF_V4_C17.yaml').read_text(encoding='utf-8'))
r=yaml.safe_load((D/'REGISTRIES'/'FACTOR_REGISTRY_XJBF_V4_C17.yaml').read_text(encoding='utf-8'))
def test_30(): assert len(f['factors'])==30
def test_coverage(): assert r['materialized_factor_count']==105
def test_remaining(): assert r['remaining_unmaterialized_count']==24
def test_yima_m1(): assert '驛馬' in e.generate(month_index=1,day_stem='甲',day_branch='申')['factors']
def test_yima_m2_no(): assert '驛馬' not in e.generate(month_index=2,day_stem='甲',day_branch='申')['factors']
def test_bingji(): assert '兵吉' in e.generate(month_index=1,day_stem='甲',day_branch='子')['factors']
def test_tianma(): assert '天馬' in e.generate(month_index=1,day_stem='甲',day_branch='午')['factors']
def test_bingjin(): assert '兵禁' in e.generate(month_index=1,day_stem='甲',day_branch='寅')['factors']
def test_mingfei(): assert '鳴吠' in e.generate(month_index=1,day_stem='甲',day_branch='午')['factors']
def test_chushen(): assert '除神' in e.generate(month_index=1,day_stem='甲',day_branch='申')['factors']
def test_no_claim(): assert e.generate(month_index=1,day_stem='甲',day_branch='子')['empirical_claim'] is False
def test_bad_month():
 import pytest
 with pytest.raises(ValueError): e.generate(month_index=13,day_stem='甲',day_branch='子')
