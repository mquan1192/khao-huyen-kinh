import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ORCHESTRATION'))
from fail_closed_v3 import *
def test_01_logic(): assert classify('LOGIC_IMPLEMENTATION_FAILURE')=='LOGIC_IMPLEMENTATION_FAILURE'
def test_02_fixture(): assert classify('TEST_EXPECTATION_FIXTURE_FAILURE')=='TEST_EXPECTATION_FIXTURE_FAILURE'
def test_03_runner(): assert classify('RUNNER_ENVIRONMENT_FAILURE')=='RUNNER_ENVIRONMENT_FAILURE'
def test_04_source(): assert classify('SOURCE_WITNESS_CONFLICT')=='SOURCE_WITNESS_CONFLICT'
def test_05_handoff(): assert classify('HANDOFF_INTEGRITY_FAILURE')=='HANDOFF_INTEGRITY_FAILURE'
def test_06_unknown(): assert classify('x')=='UNKNOWN_FAILURE'
def test_07_stop1(): assert action('LOGIC_IMPLEMENTATION_FAILURE')=='STOP_STRONG_OUTPUT'
def test_08_stop2(): assert action('HANDOFF_INTEGRITY_FAILURE')=='STOP_STRONG_OUTPUT'
def test_09_partial1(): assert action('SOURCE_WITNESS_CONFLICT')=='PRESERVE_PARTIAL'
def test_10_partial2(): assert action('RUNNER_ENVIRONMENT_FAILURE')=='PRESERVE_PARTIAL'
def test_11_inv(): assert action('x')=='INVESTIGATE'
def test_12_len(): assert len(FAIL)==5
