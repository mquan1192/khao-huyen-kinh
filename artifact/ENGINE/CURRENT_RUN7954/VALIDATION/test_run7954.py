import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7954'/'SEQUENCE'))
from symbolic_fusion_v2 import *
def test_01_empty():assert fuse({})['status']=='RESOLVED'
def test_02_feat():assert fuse({'Z':{'status':'RESOLVED','features':{'a':1}}})['features']['Z.a']==1
def test_03_block():assert fuse({'Z':{'status':'BLOCKED_X'}})['blocked']==('Z',)
def test_04_partial():assert fuse({'Z':{'status':'PARTIAL','features':{}}})['partial']==('Z',)
def test_05_statuspartial():assert fuse({'Z':{'status':'PARTIAL','features':{}}})['status']=='PARTIAL'
def test_06_missing():assert fuse({'Z':{}})['blocked']==('Z',)
def test_07_dep():assert fuse({'Z':{'status':'RESOLVED','dependencies':['calendar']}})['dependencies']==('calendar',)
def test_08_depdup():assert fuse({'A':{'status':'RESOLVED','dependencies':['x']},'B':{'status':'RESOLVED','dependencies':['x']}})['dependencies']==('x',)
def test_09_noind():assert fuse({})['independence_claim'] is False
def test_10_nopredict():assert fuse({})['predictive_claim'] is False
def test_11_ns():assert set(fuse({'A':{'status':'RESOLVED','features':{'x':1}},'B':{'status':'RESOLVED','features':{'x':2}}})['features'])=={'A.x','B.x'}
def test_12_sort():assert fuse({'B':{'status':'BLOCKED'},'A':{'status':'BLOCKED'}})['blocked']==('A','B')
