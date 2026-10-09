import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN4954'/'ORCHESTRATION'))
from method_router import *
def test_01_materialized_count(): assert len(MATERIALIZED)==6
def test_02_not_count(): assert len(NOT_MATERIALIZED)==3
def test_03_ziwei(): assert route('ZIWEI')['status']=='AVAILABLE'
def test_04_cal(): assert route('CALENDAR_GANZHI')['status']=='AVAILABLE'
def test_05_meihua(): assert route('MEIHUA')['status']=='AVAILABLE'
def test_06_num(): assert route('NUMEROLOGY')['status']=='AVAILABLE'
def test_07_jiu(): assert route('JIUGONG')['status']=='AVAILABLE'
def test_08_dlr(): assert route('DALIUREN')['status']=='AVAILABLE'
def test_09_qimen(): assert route('QIMEN')['status']=='NOT_MATERIALIZED'
def test_10_taiyi(): assert route('TAIYI')['status']=='NOT_MATERIALIZED'
def test_11_fs(): assert route('FENG_SHUI')['status']=='NOT_MATERIALIZED'
def test_12_unknown(): assert route('X')['status']=='UNKNOWN_METHOD'
def test_13_partial(): assert route('ZIWEI',{'unresolved':['x']})['status']=='PARTIAL'
def test_14_matrix(): assert len(closure_matrix())==9
