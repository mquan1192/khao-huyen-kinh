import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ORCHESTRATION'))
from provenance_v3 import *
def test_01_empty(): assert combine({})['status']=='UNVERIFIED'
def test_02_primary(): assert combine([{'source_tier':'PRIMARY_PHYSICAL'}])['grade']==4
def test_03_weak(): assert combine([{'source_tier':'PRIMARY_PHYSICAL'},{'source_tier':'SECONDARY'}])['grade']==1
def test_04_conf(): assert combine([{'source_tier':'SECONDARY','conflict':True}])['status']=='CONFLICT_PRESERVED'
def test_05_no_majority(): assert not majority_resolves_conflict()
def test_06_unv(): assert combine([{}])['grade']==0
def test_07_rank(): assert RANK['PRIMARY_DIGITAL_TRANSCRIPTION']==3
def test_08_later(): assert RANK['LATER_TRANSMITTED']==2
def test_09_secondary(): assert RANK['SECONDARY']==1
def test_10_status(): assert combine([{'source_tier':'SECONDARY'}])['status']=='SUPPORTED_AT_WEAKEST_LINK'
def test_11_min(): assert combine([{'source_tier':'LATER_TRANSMITTED'},{'source_tier':'PRIMARY_DIGITAL_TRANSCRIPTION'}])['grade']==2
def test_12_guard(): assert majority_resolves_conflict() is False
