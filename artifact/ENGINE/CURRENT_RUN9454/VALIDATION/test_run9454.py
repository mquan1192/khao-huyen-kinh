import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'DLR'))
from bazhuan_bieze import *
def test_01_days(): assert len(BAZHUAN_DAYS)==5
def test_02_yang(): assert bazhuan_no_ke('甲','寅','亥','卯')['three_transmissions']==['丑','亥','亥']
def test_03_yin(): assert bazhuan_no_ke('丁','未','巳','卯')['three_transmissions']==['丑','巳','巳']
def test_04_not(): assert bazhuan_no_ke('乙','卯','子','亥')['status'].startswith('BLOCKED')
def test_05_gui(): assert bazhuan_no_ke('癸','丑','子','亥')['status'].startswith('BLOCKED')
def test_06_guard(): assert bieze('戊','辰',lambda x:x,'午',profile='LIUREN_DAQUAN_CUIYAN_BIEZE_V1')['status'].startswith('BLOCKED')
def test_07_yang_bieze(): assert bieze('戊','辰',lambda x:'H'+x,'午',profile='LIUREN_DAQUAN_CUIYAN_BIEZE_V1',eligibility_confirmed=True)['initial']=='H丑'
def test_08_yin_you(): assert bieze('丁','酉',lambda x:x,'巳',profile='LIUREN_DAQUAN_CUIYAN_BIEZE_V1',eligibility_confirmed=True)['initial']=='丑'
def test_09_yin_chou(): assert bieze('辛','丑',lambda x:x,'丑',profile='LIUREN_DAQUAN_CUIYAN_BIEZE_V1',eligibility_confirmed=True)['initial']=='巳'
def test_10_yin_wei(): assert bieze('辛','未',lambda x:x,'丑',profile='LIUREN_DAQUAN_CUIYAN_BIEZE_V1',eligibility_confirmed=True)['initial']=='亥'
def test_11_split(): assert bieze('辛','未',lambda x:x,'丑',profile='JINGYOU_BIEZE_WORDING_V1',eligibility_confirmed=True)['status'].startswith('PARTIAL')
def test_12_jyang(): assert bieze('丙','辰',lambda x:'H'+x,'午',profile='JINGYOU_BIEZE_WORDING_V1',eligibility_confirmed=True)['initial']=='H戌'
