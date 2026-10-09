import sys;from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5454'/'FORECAST'));from budget_sensitivity import *
def test_01_same(): assert jaccard([(1,)],[(1,)])==1
def test_02_none(): assert jaccard([],[])==1
def test_03_disjoint(): assert jaccard([(1,)],[(2,)])==0
def test_04_half(): assert abs(jaccard([(1,),(2,)],[(2,),(3,)])-1/3)<1e-12
def test_05_stab_one(): assert stability([[(1,)]])['mean'] is None
def test_06_stab_two(): assert stability([[(1,)],[(1,)]])['mean']==1
def test_07_pairs(): assert len(stability([[],[],[]])['pairwise'])==3
def test_08_cov(): assert coverage([(1,),(2,)],4)==.5
def test_09_cov_zero(): assert coverage([],4)==0
def test_10_cov_none(): assert coverage([],0) is None
def test_11_dedupe(): assert coverage([(1,),(1,)],4)==.25
def test_12_float_fixture(): assert round(stability([[(1,)],[(1,),(2,)]])['mean'],6)==0.5
