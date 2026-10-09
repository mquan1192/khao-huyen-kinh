import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'QIMEN'))
from qimen_core import *
def test_01_stars(): assert STARS[1]=='天蓬'
def test_02_doors(): assert DOORS[6]=='開'
def test_03_yang1(): assert earth_plate('YANG',1)[1]=='戊'
def test_04_yang1qi(): assert earth_plate('YANG',1)[7]=='丁'
def test_05_yin9(): assert earth_plate('YIN',9)[9]=='戊'
def test_06_seq(): assert seq(1,1)==[1,2,3,4,5,6,7,8,9]
def test_07_seqrev(): assert seq(1,-1)==[1,9,8,7,6,5,4,3,2]
def test_08_bad():
 try: earth_plate('X',1);assert False
 except ValueError: pass
def test_09_count(): assert len(earth_plate('YANG',3))==9
def test_10_symbols(): assert set(earth_plate('YANG',1).values())==set(YI+QI)
def test_11_src(): assert source_ready()
def test_12_centerstar(): assert STARS[5]=='天禽'
