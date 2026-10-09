import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5104'/'SEQUENCE'));from pattern_miner import *
def d():return [(1,2),(1,2),(1,3),(2,3)]
def test_01_find(): assert discover_item_lift(d())[0]['status']=='DISCOVERY_ONLY'
def test_02_support(): assert any(x['support']>=2 for x in discover_item_lift(d()))
def test_03_min(): assert discover_item_lift(d(),3)==()
def test_04_empty(): assert discover_item_lift([])==()
def test_05_trials(): assert trial_count([1,2,3])==3
def test_06_pair(): assert all(len(x['pair'])==2 for x in discover_item_lift(d()))
def test_07_lift(): assert all(x['lift'] is not None for x in discover_item_lift(d()))
def test_08_tuple(): assert isinstance(discover_item_lift(d()),tuple)
def test_09_unique(): assert len({x['pair'] for x in discover_item_lift(d())})==len(discover_item_lift(d()))
def test_10_sorted():
 x=discover_item_lift(d());assert [y['lift'] for y in x]==sorted([y['lift'] for y in x],reverse=True)
def test_11_support2(): assert {x['pair'] for x in discover_item_lift(d())}=={(1,2)}
def test_12_no_claim(): assert all(x['status']!='VALIDATED' for x in discover_item_lift(d()))
