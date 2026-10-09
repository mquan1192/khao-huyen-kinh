from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/blocker_triage.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_p0_blocks(): assert m.blocks_release('CHECKSUM_FAILURE')
def test_p1_enabled_blocks(): assert m.blocks_release('OPERATOR_INCOMPLETE',enabled=True)
def test_p1_disabled_nonblock(): assert not m.blocks_release('OPERATOR_INCOMPLETE',enabled=False)
def test_dataset_nonpredictive_p2(): assert m.classify('IMMUTABLE_REAL_DATASET_RESEARCH_RELEASE')=='P2' and not m.blocks_release('IMMUTABLE_REAL_DATASET_RESEARCH_RELEASE')
def test_unknown_fail_closed(): assert m.classify('MYSTERY').startswith('P0') and m.blocks_release('MYSTERY')
