import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ORCHESTRATION'))
from longrun_closure import *
def test_01_state(): assert closure()['state'].startswith('LONG_RUN_RUN8655_10454_CLOSED')
def test_02_c7(): assert 'PRESERVED' in closure()['c7']
def test_03_c8(): assert 'EXTRACTION_GAPS' in closure()['c8']
def test_04_c9(): assert 'OPERATOR_GAPS' in closure()['c9']
def test_05_c10(): assert 'SOURCE_OPERATOR_GAPS' in closure()['c10']
def test_06_c11(): assert closure()['c11'].endswith('NO_REAL_DATASET')
def test_07_c12(): assert closure()['c12']=='CLOSED_CANDIDATE_PRODUCTION_HARDENED'
def test_08_emp(): assert closure()['empirical']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_09_hier(): assert not closure()['canonical_hierarchy_changed']
def test_10_next(): assert next_pointer(10454)==10455
def test_11_count(): assert len(closure())==9
def test_12_candidate(): assert 'CANDIDATE' in closure()['state']
