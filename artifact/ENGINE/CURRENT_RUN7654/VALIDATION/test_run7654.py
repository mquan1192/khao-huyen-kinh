import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7654'/'ADAPTERS'))
from method_readiness import *
def test_01_levels():assert len(LEVELS)==5
def test_02_lead():assert not gate('Q','SOURCE_LEADS')['feature_emission']
def test_03_partial():assert gate('Q','OPERATOR_PARTIAL')['feature_emission']
def test_04_exec():assert gate('Q','EXECUTABLE_PROFILE')['strong_execution']
def test_05_partial_notstrong():assert not gate('Q','OPERATOR_PARTIAL')['strong_execution']
def test_06_nopredict():assert gate('Q','EXECUTABLE_PROFILE')['predictive_claim'] is False
def test_07_bad():
 try:gate('Q','BAD')
 except ValueError:pass
 else:raise AssertionError
def test_08_route():assert len(route({'B':'SOURCE_LEADS','A':'EXECUTABLE_PROFILE'}))==2
def test_09_sorted():assert route({'B':'SOURCE_LEADS','A':'EXECUTABLE_PROFILE'})[0]['method']=='A'
def test_10_state():assert gate('X','NOT_RESEARCHED')['state']=='NOT_RESEARCHED'
def test_11_name():assert gate('X','SOURCE_LEADS')['method']=='X'
def test_12_witness():assert not gate('X','WITNESS_PROFILED')['feature_emission']
