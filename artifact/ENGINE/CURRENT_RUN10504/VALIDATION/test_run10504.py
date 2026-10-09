import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from jielan_auxiliary import *
def test_01_tiancai_zi(): assert jielan_auxiliary(2,6,0,0)['tiancai']==2
def test_02_tiancai_chou(): assert jielan_auxiliary(2,6,0,1)['tiancai']==3
def test_03_tianshou_zi(): assert jielan_auxiliary(2,6,0,0)['tianshou']==6
def test_04_tianshou_chou(): assert jielan_auxiliary(2,6,0,1)['tianshou']==7
def test_05_taifu_example(): assert jielan_auxiliary(2,6,0,0)['taifu']==2
def test_06_fenggao_example(): assert jielan_auxiliary(2,6,0,0)['fenggao']==10
def test_07_wrap_taifu(): assert jielan_auxiliary(0,0,11,0)['taifu']==1
def test_08_wrap_fenggao(): assert jielan_auxiliary(0,0,1,0)['fenggao']==11
def test_09_class(): assert evidence_class()=='PASSAGE_TRANSCRIPTION_JIELAN_WORK'
def test_10_not_facsimile(): assert facsimile_verified() is False
def test_11_keys(): assert set(jielan_auxiliary(0,0,0,0))=={'tiancai','tianshou','taifu','fenggao'}
def test_12_non_hour_rule(): assert jielan_auxiliary(0,0,5,9)['taifu']==7
