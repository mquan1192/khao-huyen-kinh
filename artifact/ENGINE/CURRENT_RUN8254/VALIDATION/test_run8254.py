import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8254'/'SEQUENCE'))
from synthetic_benchmark_v2 import *
def test_01_len():assert len(null_series(10))==10
def test_02_determ():assert null_series(10)==null_series(10)
def test_03_inject():assert injected_cycle(6,5,10)[0]==null_series(6)[0]+10
def test_04_second():assert injected_cycle(6,5,10)[1]==null_series(6)[1]
def test_05_contrast():assert isinstance(cycle_contrast(null_series(10),5),float)
def test_06_detect():assert benchmark()['injection_detected']
def test_07_no_predict():assert benchmark()['predictive_claim'] is False
def test_08_boost():assert benchmark(boost=20)['injected_contrast']>benchmark(boost=5)['injected_contrast']
def test_09_zero():assert cycle_contrast([],5)==0
def test_10_period():assert injected_cycle(11,5,10)[10]==null_series(11)[10]+10
def test_11_fields():assert 'null_contrast' in benchmark()
def test_12_numeric():assert isinstance(benchmark()['injected_contrast'],float)
