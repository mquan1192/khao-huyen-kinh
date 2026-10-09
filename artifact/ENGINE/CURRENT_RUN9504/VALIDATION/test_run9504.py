import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'DLR'))
from maoxing_64ke import *
def test_01_yang(): assert maoxing('甲',lambda x:'H'+x,lambda x:'E'+x,'D','C')['three_transmissions']==['H酉','C','D']
def test_02_yin(): assert maoxing('丁',lambda x:'H'+x,lambda x:'E'+x,'D','C')['three_transmissions']==['E酉','D','C']
def test_03_v7(): assert source_span_for_64ke(7)['section']=='課經集一'
def test_04_v8(): assert source_span_for_64ke(8)['section']=='課經集二'
def test_05_v9(): assert source_span_for_64ke(9)['section']=='課經集三'
def test_06_v10(): assert source_span_for_64ke(10)['section']=='課經集四'
def test_07_bad(): assert source_span_for_64ke(11) is None
def test_08_gate(): assert not sixtyfour_gate(range(64))['full_operator_ready']
def test_09_count(): assert sixtyfour_gate(range(64))['count']==64
def test_10_profile(): assert maoxing('庚',lambda x:x,lambda x:x,'申','辰')['profile']=='JINGYOU_MAOXING_V1'
def test_11_vols(): assert set(SOURCE_VOLUMES)=={7,8,9,10}
def test_12_status(): assert sixtyfour_gate(range(64))['status'].startswith('SOURCE_SPAN_READY')
