\
from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'TAIYI/stage_composer_c26.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_missing_count_blocks_first(): assert m.compose()['stage']=='accumulated_count_input'
def test_missing_profile_fails_closed(): assert m.compose(accumulated_count=1,arithmetic_trace={'x':1})['state']=='BLOCKED_BY_PROFILE'
def test_no_positions_no_relations(): assert m.compose(accumulated_count=1,arithmetic_trace={},palace_profile='P')['stage']=='upstream_positions'
def test_complete_partial_trace():
    x=m.compose(accumulated_count=1,arithmetic_trace={},palace_profile='P',positions={'a':1},relation_fn=lambda p:['掩']); assert x['relations']==['掩'] and len(x['trace'])==5
def test_not_full_engine(): assert m.full_engine_ready() is False
