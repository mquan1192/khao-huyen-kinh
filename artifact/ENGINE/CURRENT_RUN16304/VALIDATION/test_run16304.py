from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'CALENDAR/authority_router_c32.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C32_TEMPORAL_AUTHORITY_ROUTER_V1.yaml').read_text())
def test_route_identifies_profile_not_conversion():
 r=m.route(year=1849,jurisdiction='NGUYEN',evidence_profiles=d()['profiles']); assert r['profile']=='NGUYEN_SHIXIAN_R2200' and not m.conversion_allowed(r,False)
def test_wrong_jurisdiction_none(): assert m.route(year=1700,jurisdiction='NGUYEN',evidence_profiles=d()['profiles'])['state']=='NO_AUTHORITY_PROFILE'
def test_parallel_conflict_preserved():
 ps=[{'id':'A','start':1800,'end':1810,'jurisdictions':['X']},{'id':'B','start':1800,'end':1810,'jurisdictions':['X']}]; assert m.route(year=1805,jurisdiction='X',evidence_profiles=ps)['state']=='PARALLEL_AUTHORITY_CONFLICT'
def test_table_ready_required():
 r={'state':'PROFILE_IDENTIFIED_EVIDENCE_REQUIRED'}; assert m.conversion_allowed(r,True) and not m.conversion_allowed(r,False)
def test_no_modern_fallback(): assert not m.silent_modern_fallback() and d()['fallback']=='NONE'
