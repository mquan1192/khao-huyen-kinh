from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'TAIYI/stage_composer_v2_c33.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C33_TAIYI_8_STAGE_COMPOSER_V2.yaml').read_text())
def full():return {'taisui':1,'taiyi':1,'tianmu':1,'jishen':1,'shiji':1,'host_guest_counts':1,'generals':1,'final_counts':1}
def test_source_stage_count(): assert len(m.STAGES)==8 and len(d()['stage_order'])==8
def test_first_missing_stage_reported(): assert m.plan({'taisui':1,'taiyi':1})['stage']=='天目/文昌'
def test_full_fixture_composes_profile(): assert m.partial_run(full())['state']=='PROFILE_SPECIFIC_COMPOSED'
def test_trace_preserves_order(): assert m.plan(full())['trace']==list(m.STAGES)
def test_no_full_cross_tradition_claim(): assert not m.full_cross_tradition_engine() and d()['full_engine'] is False
