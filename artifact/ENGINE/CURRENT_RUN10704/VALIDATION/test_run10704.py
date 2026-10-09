import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from iztro_drift import *
def test_01_zero_same(): assert docs_fenggao(0)==code_fenggao(0)
def test_02_six_same(): assert docs_fenggao(6)==code_fenggao(6)
def test_03_one_diff(): assert docs_fenggao(1)!=code_fenggao(1)
def test_04_ten(): assert len(divergence_hours())==10
def test_05_same_set(): assert set(range(12))-set(divergence_hours())=={0,6}
def test_06_docs1(): assert docs_fenggao(1)==1
def test_07_code1(): assert code_fenggao(1)==3
def test_08_docs11(): assert docs_fenggao(11)==3
def test_09_code11(): assert code_fenggao(11)==1
def test_10_state(): assert 'DRIFT' in drift_state()
def test_11_wrap(): assert code_fenggao(11) in range(12)
def test_12_wrap2(): assert docs_fenggao(11) in range(12)
