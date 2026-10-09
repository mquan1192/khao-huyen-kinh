import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'XJBF/unified_factor_engine_d1.py'; S=importlib.util.spec_from_file_location('u',P); M=importlib.util.module_from_spec(S);S.loader.exec_module(M)
def eng(): return M.UnifiedXJBFFactorEngineD1()
def test_unresolved_bafeng_without_profile(): assert any(x['factor']=='八風' for x in eng().generate(month_index=1,day_stem='甲',day_branch='子')['unresolved'])
def test_bad_bafeng_profile_rejected():
    try: eng().generate(month_index=1,day_stem='甲',day_branch='子',bafeng_profile='X')
    except ValueError: return
    assert False
def test_bujiang_named_correction_profile():
    r=eng().generate(month_index=8,day_stem='癸',day_branch='巳'); assert '不將' in r['factors']; assert r['component_profiles']['不將'].startswith('XJBF_BUJIANG')
def test_alias_requires_base():
    r=eng().generate(month_index=1,day_stem='甲',day_branch='子'); assert ('天喜' in r['factors']) == ('成' in r['factors'] or '成日' in r['factors'])
def test_no_empirical_claim(): assert eng().generate(month_index=1,day_stem='甲',day_branch='子')['empirical_claim'] is False
