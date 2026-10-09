import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2]; sys.path[:0]=[str(R/'CURRENT_RUN4754'/'ADAPTERS'),str(R/'CURRENT_RUN4754'/'SEQUENCE')]
from dlr_adapter import *; from dependency_fusion import *
def st(**kw):
 d={'four_lessons':[1,2,3,4],'three_transmissions':[5,6,7],'profile':'DLR_V1'};d.update(kw);return d
def test_01_block(): assert dlr_features({})['status'].startswith('BLOCKED')
def test_02_resolved(): assert dlr_features(st())['status']=='RESOLVED'
def test_03_partial(): assert dlr_features(st(unresolved=['涉害']))['status']=='PARTIAL'
def test_04_dep(): assert 'calendar_state' in dlr_features(st())['dependencies']
def test_05_three(): assert len(dlr_features(st())['features']['three_transmissions'])==3
def test_06_empty_support(): assert dependency_adjusted_support([])['support'] is None
def test_07_one(): assert dependency_adjusted_support([{'status':'ELIGIBLE','score':.5,'dependencies':['x']}])['support']==.5
def test_08_ineligible_ignored(): assert dependency_adjusted_support([{'status':'BLOCKED','score':1,'dependencies':['x']}])['families']==0
def test_09_same_dep_one_family(): assert dependency_adjusted_support([{'status':'ELIGIBLE','score':.2,'dependencies':['x']},{'status':'ELIGIBLE','score':.8,'dependencies':['x']}])['families']==1
def test_10_same_dep_mean(): assert dependency_adjusted_support([{'status':'ELIGIBLE','score':.2,'dependencies':['x']},{'status':'ELIGIBLE','score':.8,'dependencies':['x']}])['support']==.5
def test_11_two_family(): assert dependency_adjusted_support([{'status':'ELIGIBLE','score':.2,'dependencies':['x']},{'status':'ELIGIBLE','score':.8,'dependencies':['y']}])['families']==2
def test_12_forbid_naive(): assert dependency_adjusted_support([])['naive_additive_forbidden']
