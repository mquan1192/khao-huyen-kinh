import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'TAIYI'))
from taiyi_pipeline import *
def test_01_len(): assert len(STAGES)==8
def test_02_first(): assert STAGES[0]=='TAISUI_LOCATION'
def test_03_last(): assert STAGES[-1]=='HOST_GUEST_PLACEMENT_COUNTING_RULES'
def test_04_missing(): assert pipeline({})['status'].startswith('BLOCKED')
def test_05_env(): assert pipeline({x:1 for x in STAGES})['status']=='DEPENDENCY_ENVELOPE_COMPLETE'
def test_06_not_engine(): assert not pipeline({x:1 for x in STAGES})['arithmetic_engine_ready']
def test_07_idx(): assert stage_index('JISHEN_FOR_HOST_GUEST_COUNT')==3
def test_08_order(): assert stage_index(STAGES[1])<stage_index(STAGES[2])
def test_09_stage5(): assert stage_index('SHIJI_WITH_HEDE_AND_WENCHANG')==4
def test_10_counts(): assert stage_index('TWO_EYES_HOST_GUEST_COUNTS')<stage_index('PLACEMENT_NUMBER_DETERMINES_HOST_GUEST_GENERALS')
def test_11_partial(): assert STAGES[-1] in pipeline({STAGES[0]:1})['missing']
def test_12_noinvent(): assert STAGES[0] not in pipeline({STAGES[0]:1})['missing']
