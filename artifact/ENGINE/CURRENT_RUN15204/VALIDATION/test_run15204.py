from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'HISTORICAL/no_fallback_router_c28.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_no_profile_no_fallback(): assert m.route({'jurisdiction':'VN','year':1800},[])=={'state':'BLOCKED_BY_AUTHORITY','fallback':None}
def test_neighbor_not_used(): assert m.route({'jurisdiction':'VN','year':1800},[{'id':'CN','jurisdiction':'CN','start':1700,'end':1900}])['state']=='BLOCKED_BY_AUTHORITY'
def test_conflict_preserved(): assert m.route({'jurisdiction':'VN','year':1800},[{'id':'A','jurisdiction':'VN','start':1700,'end':1900},{'id':'B','jurisdiction':'VN','start':1750,'end':1850}])['state']=='AUTHORITY_CONFLICT'
def test_table_blocked(): assert m.route({'jurisdiction':'VN','year':1800},[{'id':'A','jurisdiction':'VN','start':1700,'end':1900,'requires_table':True,'table_ready':False}])['state']=='BLOCKED_BY_TABLE'
def test_ready_routes(): assert m.route({'jurisdiction':'VN','year':1800},[{'id':'A','jurisdiction':'VN','start':1700,'end':1900}])['state']=='ROUTED'
