import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'DLR'))
from special_continuation import *
def test_01_fuyin(): assert continue_after_ke('寅','FUYIN','LIUREN_DAQUAN_V7_FUYIN_WITH_KE_V1')['three_transmissions']==['寅','巳','申']
def test_02_fuyin2(): assert continue_after_ke('子','FUYIN','LIUREN_DAQUAN_V7_FUYIN_WITH_KE_V1')['three_transmissions']==['子','卯','子']
def test_03_fanyin(): assert continue_after_ke('寅','FANYIN','LIUREN_CUIYAN_FANYIN_WITH_KE_V1')['three_transmissions']==['寅','申','寅']
def test_04_fanyin2(): assert continue_after_ke('子','FANYIN','LIUREN_CUIYAN_FANYIN_WITH_KE_V1')['three_transmissions']==['子','午','子']
def test_05_jpartial(): assert continue_after_ke('寅','FUYIN','JINGYOU_FUYIN_WITH_KE_PARTIAL_V1')['status'].startswith('PARTIAL')
def test_06_mismatch(): assert continue_after_ke('寅','NORMAL','LIUREN_DAQUAN_V7_FUYIN_WITH_KE_V1')['status']=='BLOCKED_PROFILE_MISMATCH'
def test_07_no_claim(): assert not may_claim_jingyou_full()
def test_08_punish(): assert PUNISH['丑']=='戌'
def test_09_opp(): assert OPP['巳']=='亥'
def test_10_cycle(): assert OPP[OPP['酉']]=='酉'
def test_11_profile_specific(): assert continue_after_ke('申','FUYIN','LIUREN_DAQUAN_V7_FUYIN_WITH_KE_V1')['status']=='EXECUTABLE_PROFILE_SPECIFIC'
def test_12_profile_specific2(): assert continue_after_ke('申','FANYIN','LIUREN_CUIYAN_FANYIN_WITH_KE_V1')['status']=='EXECUTABLE_PROFILE_SPECIFIC'
