import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6904'/'ZIWEI'))
from aux_conflict_profiles import *
def test_01_branches(): assert len(BRANCHES)==12
def test_02_taifu_zi(): assert place('台輔',0,'QUANSHU_WIKISOURCE_TAIFU').branch=='午'
def test_03_taifu_chou(): assert place('台輔',1,'QUANSHU_WIKISOURCE_TAIFU').branch=='未'
def test_04_fenggao_qs(): assert place('封誥',1,'QUANSHU_WIKISOURCE_FENGGAO').branch=='卯'
def test_05_fenggao_modern(): assert place('封誥',1,'MODERN_IZTRO_FENGGAO').branch=='丑'
def test_06_conflict(): assert conflict('QUANSHU_WIKISOURCE_FENGGAO','MODERN_IZTRO_FENGGAO')
def test_07_no_conflict_same(): assert not conflict('QUANSHU_WIKISOURCE_TAIFU','QUANSHU_WIKISOURCE_TAIFU')
def test_08_predictive(): assert place('台輔',0,'QUANSHU_WIKISOURCE_TAIFU').predictive_claim is False
def test_09_profile(): assert place('台輔',0,'QUANSHU_WIKISOURCE_TAIFU').profile.startswith('QUANSHU')
def test_10_badprofile():
 try: place('x',0,'BAD')
 except ValueError: pass
 else: raise AssertionError
def test_11_badhour():
 try: place('x',12,'QUANSHU_WIKISOURCE_TAIFU')
 except ValueError: pass
 else: raise AssertionError
def test_12_wrap(): assert place('台輔',11,'QUANSHU_WIKISOURCE_TAIFU').branch=='巳'
