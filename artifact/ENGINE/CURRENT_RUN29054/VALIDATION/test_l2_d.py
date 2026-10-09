import importlib.util,pathlib,sys,pytest
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'xuan_kong_semantic_l2.py';s=importlib.util.spec_from_file_location('xk2',P);m=importlib.util.module_from_spec(s);sys.modules['xk2']=m;s.loader.exec_module(m)
def test_no_epoch(): assert m.route_year(2026)['state']=='BLOCKED_BY_EPOCH_PROFILE'
def test_named_epoch_still_blocked(): assert m.route_year(2026,'MODERN_A')['state']=='BLOCKED_PROFILE_NOT_MATERIALIZED'
def test_no_flying_grid(): assert m.period_semantic(7)['flying_star_grid']=='NOT_IMPLEMENTED'
def test_bad_period():
 with pytest.raises(ValueError):m.period_semantic(0)
def test_nine_periods(): assert set(m.PERIOD)==set(range(1,10))
